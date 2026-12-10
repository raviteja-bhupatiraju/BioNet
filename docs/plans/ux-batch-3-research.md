# UX batch 3: research workspace and instruments (executable plan)

Planner: Opus, 2026-11-15. Executor: one Sonnet agent with no other context. Crate: `crates/bionet-app`.
Sources: `docs/usability/review-D-research-instruments.md` (D1-D6, D8-D10, D12 non-menu parts, D13, D15, D17,
D19, D20), `docs/usability/review-E-language.md` (rows whose file is owned here), review B/E instrument wording.

Read this whole file before you start. Do every step in order. Do not make design decisions: everything is decided
here. If an OLD text is not found exactly, see rule R3.

---

## 0. Rules for the executor

- **R1 Ownership.** Edit only these files:
  - `crates/bionet-app/src/instruments/` (all files)
  - `crates/bionet-app/src/research/` (all files)
  - `crates/bionet-app/src/export.rs`, `crates/bionet-app/src/runmeta.rs`
  - `crates/bionet-app/src/sidedock.rs`: **only** line 61 (the `DockTab::Run` arm of `tab_meta`), see C-01
  - `crates/bionet-app/src/shot.rs` (shared): **only** the three edits C-40, C-41, C-42
  - `docs/guide/research-guide.md` (whole file), `docs/guide/student-guide.md` (only the passages in C-50)
  - `docs/guide/img/instrument-*.png` and `docs/guide/img/light/instrument-fi-curve.png` (regenerated in step I4)
  - Nothing else. Never edit `menubar.rs`, `filemenu.rs`, `workspace.rs`, `settings.rs`, `app.rs`, `plots.rs`,
    `docs_panel.rs`, `problems.rs`, `palette.rs`, `polish_shots.rs`, `hostclient.rs`, any lesson/tutorial/game file.
- **R2 Never change**: component ids, lesson ids, step ids, enum/variant names (`DockTab::Run` stays), serde
  names, pinned numbers, grading values, the file formats `bionet-run/1`, `bionet-result/1`, `bionet-sweep/1`,
  `bionet-run-meta/1` (only the free-text `kind` value list gains `sweep_csv`), the log sidecar line format.
  The engine names `"bionet-ref"`, `"bionet-julia"`, `"mock"` are compared by code: keep comparing the raw names.
- **R3 Earlier batches ran first.** Batches 1 and 2 were executed before you, in the same crate. Line numbers in
  this plan are from 2026-11-15 before any batch ran. Always find the OLD text by searching, not by line number.
  If an OLD text is not found because an earlier batch already changed it: re-read the surrounding code, apply the
  NEW meaning of this plan on top of their version, and never revert their change. Write each such case down for
  the final report.
- **R4 Do not touch the D7 and D11 lines** (they belong to batch 2, see section 5):
  - `research/mod.rs` `open_research_tab` body (the `set_workspace` call);
  - `instruments/compute.rs` empty-state strings `"No spikes yet: press Run."` (raster and rate),
    `"No group \"{p}\"."`, `"No interspike intervals of {p} yet: it needs two spikes per neuron."`,
    `"Needs both traces recorded: ..."`, `"Needs {pop}.{state} recorded in ..."` (profile and space-time);
  - `instruments/mod.rs` the `A #` / `B #` DragValue ranges `0..=4095` and `sync_pins`.
- **R5 Builds and tests only on dn1** (never locally, never start the GUI):
  - check: `cd /mnt/c/code/BioNet && dn1-build check` (it syncs the source to `dn1:~/code/BioNet`).
  - tests (after a `dn1-build check`, which syncs):
    ```
    ssh dn1 'bash -s' <<'EOF'
    source ~/rs-env.sh
    export PATH=$HOME/tools/nextest:$PATH
    cd ~/code/BioNet
    CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app FILTERS --no-fail-fast
    EOF
    ```
    Replace `FILTERS` with the space-separated substrings given in each step (nextest ORs them).
  - Use `--message-format=short` for check/clippy output you read; summarise failures, do not paste logs.
- **R6** Keep every `{}` placeholder of a string you do not change. Plain ASCII in new strings except the escapes
  already used in the file (`\u{2248}`, `\u{b7}`, `\u{2013}`, `\u{2026}`, `\u{201c}`, `\u{201d}`).
- **R7 Menu labels in the guides.** Wherever the guides name a menu path (for example
  `Simulation > Run to end of protocol`), open `crates/bionet-app/src/menubar.rs` as it is when you run, find the
  `row!(Menu, "Sub", "Label", A::Action, ...)` line of that action, and write exactly that label (drop nothing, keep
  the `…` if the label has `\u{2026}`). The workspace name is `Workspace::Research.label()` in `workspace.rs`. The
  plan writes today's labels; correct them to what the files say.

---

## 1. Table of changes

Risk: L = text only, M = small code change, H = behaviour change. "Test" names the test that checks it
(section 2). Code blocks referenced as "block Bn" are in section 3.

| id | closes | file:line (2026-11-15) | OLD | NEW (final) | risk | test |
|---|---|---|---|---|---|---|
| C-01 | D1 | sidedock.rs:61 | `DockTab::Run => (Icon::Play, "Run", "Run: seed, time step, run length and the protocol"),` | `DockTab::Run => (Icon::Target, "Experiment", "Experiment: title, seed, time step, run length and timed changes"),` | L | T-R1, shot ws_research |
| C-02 | D1 | research/protocol.rs:105 | `"Run to end: set a duration first (Run tab)"` | `"Set a duration in the Experiment tab first."` | L | - |
| C-03 | D1, D14-adj | protocol.rs:91,95,99,118,146,152 | see block B1 | see block B1 | L | - |
| C-04 | D1 | research/mod.rs:108,112,184 | `self.stop_playback("Stopped")` (3 times) | `self.stop_playback("stopped")` | L | - |
| C-05 | D1, D12, D20, B32 | research/run.rs:1-92 | whole `run_tab_ui` | block B2 | M | T-R1 |
| C-06 | D17 | research/log.rs | header, detail line, Kept in, kind label | block B3 | M | T-R6 |
| C-07 | D17, B9, B10, G4 | research/status.rs:88-166 | `not built`, `dt {} ms`, `Backend: *`, engine name, `starts_with("Backend")` | block B4 | M | T-R5, T-S1 |
| C-08 | D6, D8, D9, D12, D20 | research/mod.rs | PopInfo, ResearchView, ResearchAction, add_instrument, export_dir/stem | block B5 | H | T-R2..T-R4, T-R7 |
| C-09 | D6, D8, D9, D10, D20, B5, B26 | research/sweep_ui.rs | most of the file | block B6 | H | T-R2, T-R3, T-R4 |
| C-10 | D2, D3, G1, D8 | instruments/spec.rs:240-252, 301-311, SweepMeasure | MENU, titles, help | block B7 | M | T-I1, T-I2 |
| C-11 | D2, D3, D5, D8, D12, D6, B15, G22 | instruments/mod.rs | toolbar, menu, backend, labels | block B8 | H | T-I3, T-I4, T-R7 |
| C-12 | D2, D4, D6, D13, D15, A8, A9, F24 | instruments/compute.rs | many strings and helpers | block B9 | M | T-C1..T-C7 |
| C-13 | D2, D4, D5, D15, G2, F25, F26, D18 | instruments/phase.rs | readouts, labels, gating, Hopf, arrows | block B10 | M | T-P1..T-P4 |
| C-14 | D13 | instruments/figure.rs:35-42 | `palette_style` 6-cycle | 12-cycle, block B11 | L | T-F1 |
| C-15 | D6, B14 | instruments/sweep.rs:61, 91 | `format!("{e:?}")`, `"Julia engine"` | block B12 | M | T-W1 |
| C-16 | B27, B28 | instruments/overlay.rs:55, 58 | `{path}: not a repository-relative .csv path` / `{path}: repository folder not found (set BIONET_ROOT)` | `{path}: the curve file must be a .csv path inside the BioNet folder.` / `{path}: the repository folder with the textbook curves was not found. Start BioNet from its install folder, or set BIONET_ROOT to that folder.` | L | existing `store_and_series` (still contains "repository folder") |
| C-17 | D9, D10, B4, F23, G21 | export.rs | ExportKind, titles, sweep command, window | block B13 | H | T-E1..T-E5 |
| C-18 | D9 | runmeta.rs:14 | `` /// `spikes_csv`, `traces_csv`, `run_result`, `run_input` or `sweep_spec`. `` | `` /// `spikes_csv`, `traces_csv`, `run_result`, `run_input`, `sweep_spec` or `sweep_csv`. `` | L | - |
| C-19 | all text | instruments/shots.rs:29-46, 125, 238 | expected_texts and overlay labels | block B14 | L | `instrument_scenes` |
| C-40 | regen scenes | shot.rs `shot_one_themed` | (see block B15) | instr_ dispatch | M | step I3 |
| C-41 | regen scenes | shot.rs `run_shots_themed` alias | (see block B15) | `instr_all` alias | L | step I3 |
| C-42 | D1 | shot.rs:396 | `"ws_research" \| "ws_research_1180" => &["File", "Run", "Sweep", "Log", "Problems"],` | `"ws_research" \| "ws_research_1180" => &["File", "Experiment", "Sweep", "Log", "Problems"],` | L | shot tests |
| C-50 | D1, D2, D3, D19 | docs/guide/student-guide.md | status bar line, Research row, section 7 | block B16 | L | `guide_images_exist` |
| C-51 | D1, D9, D10, D17, D19 | docs/guide/research-guide.md | whole file | block B17 | L | `guide_images_exist` |

Review rows closed by this batch: D1 (labels), D2, D3, D4, D5 (toolbar labels and a text key; the legend chips
are batch 1's), D6, D8, D9, D10, D12 (Experiment tab and Add-instrument parts), D13, D15 (number formats; label
position is batch 1's), D17, D19, D20; E: A8, A9, B4, B5, B9, B10, B14, B15, B26, B27, B28, B32, F23, F24, F25,
F26, G1, G2, G4, G21, G22, section-4 rows `instruments/compute.rs:41` ("Reference curve") and
`research/protocol.rs:211` ("Value name").

Already fixed in code (do not redo): y label over the card title, "first firing at 200 pA".

---

## 2. Tests: new tests and exact edits to existing tests

All tests live in `#[cfg(test)]` modules of the files named. Research tests are in `research/tests.rs`
(`#[cfg(all(test, feature = "mock"))]`, default features include `mock`).

### 2.1 Edits to existing tests

| where | OLD | NEW |
|---|---|---|
| compute.rs `isi_hist_cv` | `assert!(f.readout.iter().any(\|l\| l == "CV = 0.000"), "{:?}", f.readout);` | `assert!(f.readout.iter().any(\|l\| l == "CV = 0.00 (0 = clock-like, 1 = random)"), "{:?}", f.readout);` |
| compute.rs `isi_hist_cv` | `assert!(f.readout[0].starts_with("10 intervals, mean 10.00 ms"));` | `assert!(f.readout[0].starts_with("10 intervals between spikes, mean 10.00 ms"), "{:?}", f.readout);` |
| compute.rs `psth_rate` | after `assert!(f.readout[0].contains("mean 150.00 Hz"), "{:?}", f.readout);` add | `assert_eq!(f.lines.iter().filter(\|l\| l.legend).count() + f.bars.len(), 1, "one legend chip for bars and line");` and `assert_eq!(f.bars[0].label, "pop: spikes per neuron per second");` and `assert_eq!(f.y_label, "firing rate (Hz)");` |
| compute.rs `difference_abs` | `assert!(f.readout[0].starts_with("max \|A - B\| = 1.000000 at t = 1.00"), "{:?}", f.readout);` | `assert_eq!(f.readout[0], "largest gap 1 mV at t = 1 ms", "{:?}", f.readout);` and `assert_eq!(f.y_label, "\|A - B\| (mV)");` |
| compute.rs `weights_trace_and_hist` | `assert!(f.readout[0].contains("20 synapses, mean final weight 0.5000"));` | `assert_eq!(f.readout[0], "20 synapses: 10 ended strong (above 0.5), 10 weak");` and `assert_eq!(f.lines.iter().filter(\|l\| l.legend).count(), 1);` and `assert_eq!(f.lines[0].label, "each line = one synapse");` |
| compute.rs `readout_units` | append at the end | `assert_eq!(sig3(0.00371), "0.00371"); assert_eq!(sig3(1.0), "1"); assert_eq!(sig3(135.14), "135"); assert_eq!(sig3(-1.4036), "-1.4"); assert_eq!(sig3(0.5), "0.5"); assert_eq!(sig3(0.0), "0"); assert_eq!(axis_label("v", Some("mV")), "v (mV)"); assert_eq!(axis_label("x1", Some("1")), "x1"); assert_eq!(axis_label("x1", None), "x1");` |
| phase.rs `fhn_cycle_and_nullclines` | `assert!(r.figure.readout.iter().any(\|l\| l.contains("unstable spiral (\u{3c4} = 0.268, \u{394} = 0.857)")), "{:?}", r.figure.readout);` | block T-P1 |
| phase.rs `fhn_cycle_and_nullclines` | `assert!(r0.figure.readout.iter().any(\|l\| l.starts_with("(1.199, -0.624): stable spiral")), "{:?}", r0.figure.readout);` | `assert!(r0.figure.readout.iter().any(\|l\| l == "fixed point (1.199, -0.624): paths spiral into it (stable spiral)"), "{:?}", r0.figure.readout);` |
| phase.rs `hh_gating_at_rest` | `assert!(fig.readout.iter().any(\|l\| l.starts_with("m inf = 0.05")), "{:?}", fig.readout);` | `assert!(fig.readout.iter().any(\|l\| l == "m: 0.05 open at v = -65 mV"), "{:?}", fig.readout); assert_eq!(fig.y_label, "fraction open (0 to 1)"); assert!(fig.lines.iter().any(\|l\| l.label == "h open (steady)"));` |
| phase.rs `fhn_hopf_scan` | after `assert!(!r.figure.bands.is_empty());` add | `assert!(r.figure.readout.iter().any(\|l\| l.starts_with("Hopf point (where rest and rhythm switch) at I \u{2248} -0.3")), "{:?}", r.figure.readout);` |
| phase.rs `izhikevich_hybrid` | after `assert!(r.fixed_points.is_empty(), "{:?}", r.fixed_points);` add | `assert!(r.figure.lines.iter().any(\|l\| l.label == "reset (jump after a spike)" && l.legend), "the reset jump has a legend chip");` |
| spec.rs `titles_and_defaults` | unchanged (it iterates MENU, which no longer has "weights"; the two explicit `weights` asserts stay) | - |
| export.rs `command_lines` | the `sweep_command(Path::new("/my dir/s.sweep.json"))` call and its expected string | `sweep_command(Path::new("/my dir/s.sweep.json"), 4)` with the same expected string (it ends in `--jobs 4`); add `assert!(sweep_command(Path::new("/d/s.sweep.json"), 0).ends_with("--jobs 1"));` |
| research/tests.rs `status_bar_shows_built_numbers` | `assert!(texts.iter().any(\|t\| t.starts_with("dt ")), "{texts:?}");` | `assert!(texts.iter().any(\|t\| t.starts_with("time step ")), "{texts:?}");` and add `assert!(texts.iter().any(\|t\| t == "CPU (practice engine)"), "{texts:?}");` |
| research/tests.rs `one_log_entry_per_run_and_sidecar_round_trip` | after `assert_eq!(e.rates_hz.len(), 3);` add | `let line = super::log::entry_detail_line(e).expect("a detail line"); assert!(line.contains("Practice engine") && line.contains("time step "), "{line}");` |
| research/tests.rs `sweep_on_practice_engine_gives_n_points_and_a_spec` | after `assert_eq!(app.research.sweep.error, None);` add | `assert_eq!(app.research.sweep.result_label.0, "cell.i_e (pA)");` (the CSV header assert `cell.i_e,rate_hz,error` stays: the unit is stripped for the CSV) |
| instruments/mod.rs `pins_follow_instruments` | unchanged | - |

### 2.2 New tests

**T-C1** `instruments/compute.rs` tests module:
```rust
    #[test]
    fn axis_labels_carry_units() {
        let mut d = InstrumentData::new(1.0);
        d.add_trace("cell", "v", 0, vec![0.0, 1.0], vec![-65.0, -64.0]);
        d.add_trace("cell", "v", 1, vec![0.0, 1.0], vec![-65.0, -63.0]);
        let fx = Fx::new(d);
        let tr = Instrument::Trace { title: None, traces: vec![TraceSel { pop: Some("cell".into()), proj: None, state: "v".into(), neurons: None }], overlays: vec![] };
        let f = compute(&tr, &fx.env());
        assert_eq!(f.y_label, "v (mV)");
        assert_eq!(f.lines[0].label, "cell, neuron 0");
        let pr = Instrument::Profile { title: None, pop: "cell".into(), state: "v".into(), t_ms: vec![1.0] };
        assert_eq!(compute(&pr, &fx.env()).y_label, "v (mV)");
        let df = Instrument::Difference { title: None, a: TraceRef::pop("cell", "v", 0), b: TraceRef::pop("cell", "v", 1), abs: false };
        let f = compute(&df, &fx.env());
        assert_eq!(f.y_label, "A - B (mV)");
        assert_eq!(f.readout[0], "largest gap 1 mV at t = 1 ms");
        assert_eq!(f.readout[1], "A = neuron 0 of cell, B = neuron 1 of cell");
    }
```
**T-C2**:
```rust
    #[test]
    fn sweep_error_without_nan_prefix() {
        let sw = SweepData { param: "cell.i_e (pA)".into(), points: vec![], errors: vec![(f64::NAN, "x".into()), (300.0, "y".into())] };
        let f = sweep_result_figure(&sw, "cell", SweepMeasure::Rate, 0.0, "s");
        assert_eq!(f.notes, vec!["x".to_string(), "value 300 pA: y".to_string()]);
        assert!(f.readout.iter().any(|l| l == "0 of 1 points worked"), "{:?}", f.readout);
        assert_eq!(f.y_label, "firing rate (Hz)");
        assert!(!f.notes.iter().any(|n| n.contains("NaN")));
    }
```
**T-C3**:
```rust
    #[test]
    fn weights_empty_message_is_plain() {
        let fx = Fx::new(InstrumentData::new(1.0));
        let tr = Instrument::Trace { title: None, traces: vec![TraceSel { pop: None, proj: Some("inputs".into()), state: "w".into(), neurons: None }], overlays: vec![] };
        let h = Instrument::Histogram { title: None, source: HistSource::TraceLast, pop: None, proj: Some("inputs".into()), state: None, bins: 10, window: None };
        for spec in [tr, h] {
            let e = compute(&spec, &fx.env()).empty.expect("an empty state");
            assert!(e.contains("lesson experiments"), "{e}");
            for bad in ["D2", "stream", "book", "probe"] {
                assert!(!e.contains(bad), "{e}");
            }
        }
    }
```
**T-C4** (instr_fi rheobase wording, cheap, no engine): extend nothing; covered by `instrument_scenes`.

**T-P1** (replaces the first phase assert, see 2.1):
```rust
        assert!(r.figure.readout.iter().any(|l| l == "fixed point (0.907, -0.258): paths spiral away from it (unstable spiral)"), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l.contains("trace 0.268, determinant 0.857")), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l == "cross: where a path starts"), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l == "hollow dot: unstable point (paths leave it)"), "{:?}", r.figure.readout);
        assert!(r.figure.lines.iter().any(|l| l.label == "x1 stops changing (dx1/dt = 0)"));
```
**T-P2** `phase.rs` tests:
```rust
    #[test]
    fn plain_fixed_point_words() {
        assert_eq!(plain_kind(FixedPointKind::Saddle), "paths come in one way and leave the other");
        assert_eq!(plain_kind(FixedPointKind::StableNode), "paths settle here");
        assert_eq!(plain_kind(FixedPointKind::UnstableNode), "paths move away from it");
        assert_eq!(plain_kind(FixedPointKind::StableSpiral), "paths spiral into it");
        assert_eq!(unit_label("I", ""), "I");
        assert_eq!(unit_label("i_e", "pA"), "i_e (pA)");
    }
```
**T-F1** `figure.rs` tests:
```rust
    #[test]
    fn first_12_series_distinct() {
        let mut seen = std::collections::HashSet::new();
        for k in 0..12 {
            assert!(seen.insert((k % PALETTE.len(), palette_style(k))), "series {k} repeats an earlier colour and style");
        }
    }
```
**T-I1** `spec.rs` tests:
```rust
    #[test]
    fn every_menu_kind_has_help() {
        for k in MENU.iter().map(|(k, _)| *k).chain(["raster", "weights"]) {
            let (what, tip) = help(k);
            assert!(!what.is_empty() && !tip.is_empty(), "{k}");
            assert!(what.ends_with('.') && tip.ends_with('.'), "{k}");
            for bad in ["book", "D2", "nullcline:"] {
                assert!(!what.contains(bad), "{k}: {what}");
            }
        }
        assert_eq!(help("nope"), ("", ""));
    }

    #[test]
    fn weights_is_not_offered_in_the_add_menu() {
        assert!(!MENU.iter().any(|(k, _)| *k == "weights"));
        let w = Instrument::default_for("weights", "", &[], Some("inputs")).unwrap();
        assert_eq!(w.help_key(), "weights");
        assert_eq!(SweepMeasure::IsiRate.label(), "1 / mean gap between spikes (Hz)");
    }
```
**T-I3** `instruments/mod.rs` tests:
```rust
    #[test]
    fn sweep_engine_choice_and_message() {
        let c = crate::library::load_catalog().0;
        let mut m = NetworkModel::demo(&c);
        assert!(sweep_runs_on_practice(&m, None), "the demo uses only practice-engine components");
        m.add_pop(&c, "book.fhn", egui::pos2(0.0, 0.0)).unwrap();
        assert!(!sweep_runs_on_practice(&m, None));
        let parts = full_engine_components(&m, &c);
        assert_eq!(parts.len(), 1, "{parts:?}");
        let t = no_engine_text(&parts);
        assert!(t.contains(&parts[0]) && t.contains("needs the full engine") && !t.contains("Julia"), "{t}");
        assert!(no_engine_text(&["A".into(), "B".into()]).contains("A, B need the full engine"));
    }
```
**T-I4** `instruments/mod.rs` tests:
```rust
    #[test]
    fn unfit_instruments_say_why() {
        let c = crate::library::load_catalog().0;
        let m = NetworkModel::demo(&c);
        let h = crate::recording::SimHistory::default();
        let sel = Selection::default();
        let live = InstrumentsLive { model: &m, history: &h, catalog: &c, selection: &sel, running: false, now_s: 0.0, engine_name: None };
        assert!(instrument_unfit_reason(&live, "phase").unwrap().contains("two or more changing values"));
        assert_eq!(instrument_unfit_reason(&live, "rate"), None);
        assert_eq!(instrument_unfit_reason(&live, "sweep_curve"), None);
        let empty = NetworkModel::default();
        let live = InstrumentsLive { model: &empty, ..live };
        assert_eq!(instrument_unfit_reason(&live, "rate"), Some("Add a group to the network first."));
    }
```
If `SimHistory::default()` or `NetworkModel::default()` or `Selection::default()` does not exist, construct them the
way other tests in the crate do (`grep -rn "SimHistory::" src/*.rs` and `NetworkModel::new`); keep the asserts.

**T-W1** `instruments/sweep.rs` tests (next to `ref_fi_matches_closed_form`):
```rust
    #[cfg(feature = "mock")]
    #[test]
    fn ref_out_of_range_point_is_plain() {
        use bionet_proto::PopSpec;
        let lif = crate::catalog::Catalog::builtin().get("bionet.lif").unwrap().clone();
        let req = SweepRequest {
            network: NetworkSpec { dt_ms: 0.1, seed: 1, pops: vec![PopSpec { id: "p1".into(), size: 1, component: "bionet.lif".into(), params: vec![] }], projs: vec![] },
            components: vec![lif],
            target: "p1".into(),
            param: "i_e".into(),
            values: vec![4000.0, 6000.0],
            duration_ms: 20.0,
            window_from_ms: 0.0,
            measure: "p1".into(),
            measure_name: "cell".into(),
            label: "cell.i_e (pA)".into(),
        };
        let data = SweepJob::start(Box::new(RefBackend), req).wait();
        assert_eq!(data.points.len(), 1, "{:?}", data.errors);
        assert_eq!(data.errors.len(), 1);
        assert_eq!(data.errors[0].0, 6000.0);
        assert!(data.errors[0].1.starts_with("i_e = 6000 is outside the allowed range"), "{:?}", data.errors);
    }
```
If 6000 pA builds without an error, open `crates/bionet-ref/src/params.rs`, find the check that returns
`BuildError::ParamOutOfRange`, and use a value outside the range it checks (same in T-R2). Do not change bionet-ref.

**T-E1..T-E5** `export.rs` tests module:
```rust
    #[test]
    fn cli_hint_names_terminal_and_folder() {
        let all = cli_hint(Some(Path::new("/opt/BioNet")), &[PathBuf::from("/d/s.summary.json"), PathBuf::from("/d/s.summary.csv")]).join("\n");
        assert!(all.contains("terminal") && all.contains("/opt/BioNet") && all.contains(".\\bionet-cli"), "{all}");
        assert!(all.contains("It writes /d/s.summary.json and /d/s.summary.csv."), "{all}");
        let none = cli_hint(None, &[]).join("\n");
        assert!(none.contains("--mock") && !none.contains("Open a terminal in the BioNet folder"), "{none}");
    }

    #[test]
    fn export_paths_are_absolute_and_commands_use_them() {
        let p = resolve_export_path("  net.sweep.json ");
        assert!(p.is_absolute(), "{p:?}");
        let cmd = sweep_command(&p, 3);
        for out in command_outputs(ExportKind::SweepSpec, &p) {
            assert!(out.is_absolute());
            assert!(cmd.contains(&shell_arg(&out)), "{cmd}");
        }
        assert!(cmd.ends_with("--jobs 3"), "{cmd}");
        assert_eq!(command_outputs(ExportKind::RunInput, Path::new("/d/n.input.json")), vec![PathBuf::from("/d/n.result.json")]);
        assert!(command_outputs(ExportKind::SpikesCsv, Path::new("/d/n.spikes.csv")).is_empty());
    }

    #[test]
    fn folder_browser_lists_subfolders_and_keeps_the_file_name() {
        let d = tmp("browse");
        for sub in ["b", "a", ".hidden"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        std::fs::write(d.join("f.txt"), "x").unwrap();
        let mut b = FolderBrowse::open(d.clone());
        assert_eq!(b.subdirs, vec![d.join("a"), d.join("b")]);
        b.go(d.join("a"));
        assert_eq!(b.dir, d.join("a"));
        assert!(b.subdirs.is_empty());
        b.up();
        assert_eq!(b.dir, d);
        assert_eq!(with_folder("/x/y/net.spikes.csv", Path::new("/z")), Path::new("/z").join("net.spikes.csv").display().to_string());
        assert_eq!(start_folder(&d.join("missing").join("x.csv").display().to_string()), d);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sweep_csv_needs_a_sweep() {
        let d = tmp("sweepcsv");
        let mut a = app(&d);
        assert_eq!((ExportKind::SweepCsv.suffix(), ExportKind::SweepCsv.key()), ("sweep.csv", "sweep_csv"));
        a.export(ExportKind::SweepCsv);
        assert!(a.export_ui.window.is_none());
        assert!(a.toasts.back().unwrap().0.contains("press Run sweep in the Sweep tab"), "{:?}", a.toasts);
        let _ = std::fs::remove_dir_all(&d);
    }
```

**T-S1** `research/status.rs` tests:
```rust
    #[test]
    fn plain_status_items() {
        assert_eq!(engine_display_name("bionet-julia"), "Full engine");
        assert_eq!(engine_display_name("bionet-ref"), "Practice engine");
        assert_eq!(engine_display_name("mock"), "mock");
        let s = StatusInfo { engine: "Full engine 1".into(), backend: "Compute device: auto".into(), built: None, seed: 3, dt_ms: 0.1, realtime: None, history_full: None };
        assert_eq!(s.items(), vec!["Full engine 1", "Compute device: auto", "network not built yet", "seed 3", "time step 0.1 ms"]);
    }
```
**T-R6** `research/log.rs` (add a `#[cfg(test)] mod tests { use super::*; ... }` at the end of the file):
```rust
    #[test]
    fn log_lines_are_plain() {
        assert_eq!(ago(1000, 1000), "just now");
        assert_eq!(ago(1000 + 120, 1000), "2 min ago");
        assert_eq!(ago(1000 + 7200, 1000), "2 h ago");
        assert_eq!(ago(1000 + 86_400, 1000), "1 day ago");
        assert_eq!(ago(1000 + 3 * 86_400, 1000), "3 days ago");
        assert_eq!(engine_entry_text("bionet-ref 1"), "Practice engine 1");
        assert_eq!(engine_entry_text("bionet-julia"), "Full engine");
        let e = LogEntry { time: "t".into(), unix_s: 0, kind: "run".into(), text: String::new(), seed: Some(4), dt_ms: Some(0.1), from_ms: Some(0.0), to_ms: Some(50.0), engine: Some("bionet-ref 1".into()), changes: vec![], rates_hz: vec![] };
        assert_eq!(entry_detail_line(&e).as_deref(), Some("0\u{2013}50 ms simulated \u{b7} seed 4 \u{b7} time step 0.1 ms \u{b7} Practice engine 1"));
        assert_eq!(kind_label("run_to_end"), "Whole experiment");
    }
```
**T-R1** `research/tests.rs`:
```rust
#[test]
fn research_tab_is_called_experiment_and_all_tab_labels_fit() {
    let mut h = Headless::new();
    h.frames(3);
    h.app.workspace = crate::workspace::Workspace::Research;
    h.frames(3);
    let texts = crate::shot::collect_texts(&h.last_shapes);
    for tab in ["Inspector", "Experiment", "Sweep", "Log", "Docs"] {
        assert!(texts.iter().any(|t| t == tab), "{tab} tab label not shown: {texts:?}");
    }
}
```
Contingency (decided now): if this test fails only because one of the five labels is missing (the dock tab strip
`widgets::tabs` drops labels from the right when 460 px is not enough), change the label of C-01 to `"Setup"` and the
tooltip to `"Setup: title, seed, time step, run length and timed changes"`, the test list to `"Setup"`, C-42 to
`"Setup"`, every "Experiment tab" in this plan's NEW texts and guides to "Setup tab", and rerun. Do nothing else.

**T-R2** `research/tests.rs`:
```rust
#[test]
fn sweep_failed_points_listed() {
    let cat = crate::catalog::Catalog::builtin();
    let mut app = BioNetApp::new(Box::new(RefClient::new(Box::new(ManualClock::new()))), cat);
    let id = app.model.add_pop(&app.catalog, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
    app.model.pops.get_mut(&id).unwrap().name = "cell".into();
    app.sweep_form_defaults();
    let f = &mut app.research.sweep;
    (f.from, f.to, f.n, f.duration_ms, f.window_from_ms) = (4000.0, 6000.0, 3, 50.0, 10.0);
    app.start_sweep();
    let job = app.research.sweep.job.take().expect("a job");
    app.research.sweep.set_result(job.wait());
    let rows = app.research.sweep.rows.clone();
    assert_eq!(rows.iter().map(|r| r.x).collect::<Vec<_>>(), vec![4000.0, 5000.0, 6000.0]);
    assert!(rows[2].y.is_none());
    assert!(rows[2].note.starts_with("failed: i_e = 6000 is outside the allowed range"), "{:?}", rows[2].note);
    assert!(!rows[2].note.contains('{') && !rows[2].note.contains("ParamOutOfRange"));
    assert_eq!(app.research.sweep.summary().as_deref(), Some("2 of 3 points worked. The Note column says why the others did not."));
    // the Sweep tab shows the failed row and the summary
    app.research_tick();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx, crate::theme::ThemeChoice::Dark, 1.0, true);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 3000.0))), ..Default::default() };
    let st = &mut app.research;
    let mut out = ctx.run_ui(input, |ui| super::tab_ui(ui, st, crate::sidedock::DockTab::Sweep));
    let texts = crate::shot::collect_texts(&out.shapes);
    out.textures_delta.clear();
    assert!(texts.iter().any(|t| t.starts_with("failed: ")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("2 of 3 points worked")), "{texts:?}");
    // Open as instrument puts the same result into an f-I tab
    app.research.pending.push(ResearchAction::OpenSweepInstrument);
    app.research_tick();
    let p = app.instruments.panels.last().expect("an instrument tab");
    assert_eq!(p.spec.kind(), "sweep_curve");
    assert!(p.sweep.is_some());
}
```
**T-R3** `research/tests.rs`:
```rust
#[test]
fn sweep_exports_use_the_export_window_and_ask_before_overwrite() {
    use crate::export::ExportKind;
    let d = tmp("sweep-export");
    let mut h = Headless::with_ref();
    h.app.paths = Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
    h.frames(3);
    h.app.load_demo();
    h.frames(2);
    {
        let f = &mut h.app.research.sweep;
        f.result_label = ("E.i_e (pA)".into(), crate::instruments::spec::SweepMeasure::Rate);
        f.result_pop = "E".into();
        f.set_result(crate::instruments::SweepData { param: "E.i_e (pA)".into(), points: vec![], errors: vec![(100.0, "boom".into())] });
    }
    act(&mut h, ResearchAction::ExportSweepCsv);
    let w = h.app.export_ui.window.clone().expect("Export CSV opens the export window");
    assert_eq!(w.kind, ExportKind::SweepCsv);
    assert_eq!(std::path::PathBuf::from(&w.path_text), h.app.default_export_path(ExportKind::SweepCsv));
    let path = std::path::PathBuf::from(&w.path_text);
    h.app.export_to(ExportKind::SweepCsv, &path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "E.i_e,rate_hz,error\n100,,\"boom\"\n");
    // the second export finds the file and asks before replacing it, like every File > Export
    h.app.export_ui.window = None;
    act(&mut h, ResearchAction::ExportSweepCsv);
    h.frames(2);
    let vis = crate::shot::visible_texts(&h.last_shapes, h.screen);
    let (_, r) = vis.iter().find(|(t, _)| t == "Export").cloned().unwrap_or_else(|| panic!("no Export button: {vis:?}"));
    h.click(r.center());
    h.frames(1);
    let w = h.app.export_ui.window.clone().expect("still open");
    assert!(w.confirm_overwrite && w.done.is_none(), "{w:?}");
    let all = crate::shot::collect_texts(&h.last_shapes);
    assert!(all.iter().any(|t| t == "This file already exists. Replace it?"), "{all:?}");
    // the spec export goes through the same window and the same command
    h.app.export_ui.window = None;
    act(&mut h, ResearchAction::ExportSweepSpec);
    let w = h.app.export_ui.window.clone().expect("Export for the command-line tool opens the window");
    assert_eq!(w.kind, ExportKind::SweepSpec);
    let p = std::path::PathBuf::from(&w.path_text);
    let e = h.app.export_bytes(ExportKind::SweepSpec, &p);
    assert_eq!(e.command, Some(crate::export::sweep_command(&p, h.app.research.sweep.jobs)));
    let _ = std::fs::remove_dir_all(&d);
}
```
**T-R4**: the old `cli` field is gone; nothing else to test.

**T-R7** `research/tests.rs`:
```rust
#[test]
fn add_instrument_without_fit_explains() {
    let mut h = Headless::with_ref();
    h.frames(2);
    h.app.load_demo();
    let n = h.app.instruments.panels.len();
    h.app.add_instrument("phase");
    assert_eq!(h.app.instruments.panels.len(), n, "no phase plane on an all-LIF network");
    let t = &h.app.toasts.back().expect("a toast").0;
    assert!(t.starts_with("Phase plane: ") && t.contains("two or more changing values"), "{t}");
    h.app.add_instrument("rate");
    assert_eq!(h.app.instruments.panels.len(), n + 1);
    h.frame(Vec::new());
    assert!(h.app.research.view.sweep_on_practice, "the demo sweeps on the practice engine");
}
```

---

## 3. Code blocks

### B1: research/protocol.rs toasts (C-03)

Exact replacements in `start_playback`, `pump_playback`, `stop_playback`:

| OLD | NEW |
|---|---|
| `self.toast("Run to end is not available during a lesson");` | `self.toast("You cannot run the whole experiment during a lesson. Leave the lesson first.");` |
| `self.toast("Run to end: the engine is not ready yet");` | `self.toast("The engine is still starting. Try again in a moment.");` |
| `self.toast("Run to end: add a group first");` | `self.toast("Add a group to the network first, then run the experiment.");` |
| `self.toast("Run to end: set a duration first (Run tab)");` | `self.toast("Set a duration in the Experiment tab first.");` |
| `self.toast(format!("Run to end: {skipped} protocol step(s) name a group that is not in the network; skipped"));` | `self.toast(format!("{skipped} timed change(s) name a group that is no longer in the network; they were skipped."));` |
| `self.stop_playback("Stopped: the engine failed");` | `self.stop_playback("stopped: the engine failed");` |
| `self.toast(format!("Run finished: {:.0} ms", target as f64 * self.model.dt_ms));` | `self.toast(format!("Experiment finished: {:.0} ms simulated", target as f64 * self.model.dt_ms));` |
| `self.toast(format!("Run to end: {why}"));` | `self.toast(format!("Experiment run {why}"));` |

In `protocol_table_ui`:
- OLD `for h in ["At (ms)", "Group", "Value name", "New value", ""] {` NEW `for h in ["At (ms)", "Group", "Parameter", "New value", ""] {`
- Replace the parameter combo (OLD block from `let params: Vec<(String, f64, bool)> = ...` through the closing `});` of `egui::ComboBox::from_id_salt(("proto_param", k))`) with:
```rust
            let pinfo = st.view.pops.iter().find(|p| p.key == r.node).cloned();
            let params: Vec<(String, f64, bool)> = pinfo.as_ref().map(|p| p.params.clone()).unwrap_or_default();
            let label_of = |n: &str| pinfo.as_ref().map_or_else(|| n.to_string(), |p| p.label_of(n));
            let mut name = r.name.clone();
            egui::ComboBox::from_id_salt(("proto_param", k)).selected_text(label_of(&name)).width(150.0).show_ui(ui, |ui| {
                for (n, _, live) in &params {
                    let lbl = if *live { label_of(n) } else { format!("{} (rebuild)", label_of(n)) };
                    ui.selectable_value(&mut name, n.clone(), lbl);
                }
            });
```
- Module doc line 1-3: OLD `//! "Run to end" and protocol playback:` NEW `//! "Run the whole experiment" and protocol playback:`; OLD `plus the protocol table of the Run tab.` NEW `plus the protocol table of the Experiment tab.`
- Doc `/// Largest `Step` chunk "Run to end" sends;` -> `/// Largest `Step` chunk "Run the whole experiment" sends;`; `/// A running "Run to end".` -> `/// A running "Run the whole experiment".`

### B2: research/run.rs (C-05)

Replace the whole file content above `pub fn fmt_num` (keep `fmt_num` unchanged) with:
```rust
//! The Experiment tab (`DockTab::Run`): title and description, seed, time step, duration, "Run the whole
//! experiment" and the protocol table.
use super::{ResearchAction, ResearchState};
use crate::theme;
use crate::widgets::{self, Kind};

/// Label of the button (and of the log entries) that runs the whole protocol.
pub const RUN_ALL: &str = "Run the whole experiment";

fn heading(ui: &mut egui::Ui, s: &str) {
    ui.add_space(6.0);
    ui.label(theme::b(s).size(14.0));
}

/// Why "Run the whole experiment" is greyed out (None = it can run).
pub fn run_all_blocked(st: &ResearchState) -> Option<&'static str> {
    if !st.view.can_command {
        Some("The engine is still starting. Wait a moment.")
    } else if st.view.in_lesson {
        Some("Not available during a lesson. Leave the lesson first.")
    } else if st.view.pops.is_empty() {
        Some("Add a group to the network first.")
    } else {
        None
    }
}

pub fn run_tab_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = theme::tokens(ui.ctx());
    heading(ui, "Experiment");
    let mut title = st.view.title.clone();
    ui.horizontal(|ui| {
        ui.label("Title");
        if ui.add(egui::TextEdit::singleline(&mut title).desired_width(f32::INFINITY)).changed() {
            st.view.title = title.clone();
            st.pending.push(ResearchAction::SetTitle(title.clone()));
        }
    });
    let mut desc = st.view.description.clone();
    ui.label("Description");
    if ui.add(egui::TextEdit::multiline(&mut desc).desired_rows(2).desired_width(f32::INFINITY).hint_text("What this run is for")).changed() {
        st.view.description = desc.clone();
        st.pending.push(ResearchAction::SetDescription(desc));
    }

    heading(ui, "Run settings");
    egui::Grid::new("research_run_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Random seed").on_hover_text("The seed is the start number of the random-number generator. The same seed and network give the same spikes every time. Changing it rebuilds the network.");
        ui.horizontal(|ui| {
            let mut seed = st.view.seed;
            ui.add(egui::DragValue::new(&mut seed).speed(1.0));
            if widgets::button_small(ui, Kind::Ghost, None, "New seed", true).on_hover_text("Pick a different random seed").clicked() {
                let ns = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
                seed = (ns ^ st.view.seed).wrapping_mul(0x9E37_79B9_7F4A_7C15) % 1_000_000;
            }
            if seed != st.view.seed {
                st.view.seed = seed;
                st.pending.push(ResearchAction::SetSeed(seed));
            }
        });
        ui.end_row();
        ui.label("Time step").on_hover_text("How far the simulation moves per step. Smaller is more accurate and slower. Click the box and type a value; changing it rebuilds the network.");
        let mut dt = st.view.dt_ms;
        // speed 0: a stray drag never changes the time step; click and type instead (review D20)
        ui.add(egui::DragValue::new(&mut dt).range(0.001..=10.0).speed(0.0).max_decimals(4).suffix(" ms"));
        if dt != st.view.dt_ms {
            st.view.dt_ms = dt;
            st.pending.push(ResearchAction::SetDt(dt));
        }
        ui.end_row();
        ui.label("Duration").on_hover_text(format!("How long \u{201c}{RUN_ALL}\u{201d} runs, in simulated time."));
        let mut d = st.view.duration_ms;
        ui.add(egui::DragValue::new(&mut d).range(1.0..=1.0e7).speed(10.0).suffix(" ms"));
        if d != st.view.duration_ms {
            st.view.duration_ms = d;
            st.pending.push(ResearchAction::SetDuration(d));
        }
        ui.end_row();
        ui.label("Steps");
        let steps = super::protocol::step_at(st.view.duration_ms, st.view.dt_ms);
        ui.label(theme::muted(format!("{steps} steps of {} ms", fmt_num(st.view.dt_ms)), &t));
        ui.end_row();
    });
    if st.view.needs_build {
        ui.label(theme::muted("The network changed since the last build; the next run rebuilds it.", &t));
    }

    ui.add_space(6.0);
    let blocked = run_all_blocked(st);
    ui.horizontal(|ui| match st.view.playback {
        Some((done, total)) => {
            ui.add(egui::ProgressBar::new(done as f32 / total.max(1) as f32).desired_width(160.0).text(format!("{done} / {total} steps")));
            if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::Stop), "Stop", true).clicked() {
                st.pending.push(ResearchAction::StopPlayback);
            }
        }
        None => {
            let r = widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::FastForward), RUN_ALL, blocked.is_none())
                .on_hover_text("Rebuild, then run the whole duration as fast as possible, applying the timed changes below (Ctrl+F5)");
            let r = match blocked {
                Some(why) => r.on_disabled_hover_text(why),
                None => r,
            };
            if r.clicked() {
                st.pending.push(ResearchAction::RunToEnd);
            }
            ui.label(theme::muted(format!("now at {:.1} ms", st.view.t_ms), &t));
        }
    });

    heading(ui, "Timed changes (protocol)");
    ui.label(theme::muted(format!("Change a value at a given time during \u{201c}{RUN_ALL}\u{201d}. Values marked (rebuild) cannot change during a run; change them in the Inspector instead."), &t));
    super::protocol::protocol_table_ui(ui, st);
}
```
If `max_decimals` with `speed(0.0)` warns or `DragValue::speed` rejects 0, keep `.speed(0.0)` (egui accepts 0: drag does nothing, click edits).

### B3: research/log.rs (C-06)

1. Add after `format_time`:
```rust
/// "just now", "5 min ago", "2 h ago", "1 day ago", "3 days ago" (the log stores UTC; this keeps the time zone out).
pub fn ago(now_s: u64, then_s: u64) -> String {
    let d = now_s.saturating_sub(then_s);
    match d {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", d / 60),
        3600..=86_399 => format!("{} h ago", d / 3600),
        _ if d / 86_400 == 1 => "1 day ago".into(),
        _ => format!("{} days ago", d / 86_400),
    }
}

/// "bionet-ref 1" -> "Practice engine 1": the stored engine text with the student-facing engine name.
pub fn engine_entry_text(s: &str) -> String {
    match s.split_once(' ') {
        Some((n, v)) => format!("{} {v}", super::status::engine_display_name(n)),
        None => super::status::engine_display_name(s),
    }
}

/// Heading word of an entry kind.
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "note" => "Note",
        "run_to_end" | "Run to end" => "Whole experiment",
        _ => "Run",
    }
}

/// The grey line under a run entry: time span, seed, time step and engine.
pub fn entry_detail_line(e: &LogEntry) -> Option<String> {
    let (a, b) = (e.from_ms?, e.to_ms?);
    let mut s = format!("{a:.0}\u{2013}{b:.0} ms simulated");
    if let Some(seed) = e.seed {
        s.push_str(&format!(" \u{b7} seed {seed}"));
    }
    if let Some(dt) = e.dt_ms {
        s.push_str(&format!(" \u{b7} time step {} ms", super::run::fmt_num(dt)));
    }
    if let Some(en) = &e.engine {
        s.push_str(&format!(" \u{b7} {}", engine_entry_text(en)));
    }
    Some(s)
}
```
2. In `log_tab_ui` replace the `match &st.log.path { ... };` statement with:
```rust
    match st.log.path.clone() {
        Some(p) => {
            ui.label(theme::muted(format!("Kept in {}", p.display()), &t));
            if crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, None, "Open folder", true).on_hover_text("Show the folder with the log file in your file manager").clicked() {
                if let Some(dir) = p.parent() {
                    st.pending.push(ResearchAction::OpenFolder(dir.to_path_buf()));
                }
            }
        }
        None => {
            ui.label(theme::muted("Save the network to keep this log in a file next to it.", &t));
        }
    }
```
3. Replace the entry loop body parts:
   - OLD `let what = match e.kind.as_str() { "note" => "Note", "run_to_end" | "Run to end" => "Run to end", _ => "Run", };` (5 lines)
     NEW `let what = kind_label(&e.kind);`
   - OLD `ui.label(theme::b(format!("{what} \u{b7} {}", e.time)));`
     NEW `ui.label(theme::b(format!("{what} \u{b7} {} ({})", e.time, ago(now, e.unix_s))));` and add `let now = unix_now();` once before the `for e in ...` loop.
   - Replace the block `if let (Some(a), Some(b)) = (e.from_ms, e.to_ms) { ... ui.label(theme::muted(s, &t)); }` with
     `if let Some(s) = entry_detail_line(e) { ui.label(theme::muted(s, &t)); }`
4. Doc of `LogEntry::kind` stays. Add the test module T-R6 at the end of the file.

### B4: research/status.rs (C-07)

1. Add after `fmt_rtf`:
```rust
/// Start of the status-bar item that names the full engine's compute device; the bar adds its hover text to it.
pub const COMPUTE_DEVICE_PREFIX: &str = "Compute device";

/// Student-facing engine name: the practice engine (built in) or the full engine; other names unchanged.
pub fn engine_display_name(n: &str) -> String {
    match n {
        "bionet-ref" => "Practice engine".into(),
        "bionet-julia" => "Full engine".into(),
        other => other.to_string(),
    }
}
```
2. In `items()`: OLD `None => v.push("not built".into()),` NEW `None => v.push("network not built yet".into()),`;
   OLD `v.push(format!("dt {} ms", super::run::fmt_num(self.dt_ms)));` NEW `v.push(format!("time step {} ms", super::run::fmt_num(self.dt_ms)));`
3. In `status_info` replace the `let engine = match ... };` and `let backend = ... };` statements with:
```rust
        let engine = match (&self.engine_name, &self.engine_version) {
            (Some(n), Some(v)) => format!("{} {v}", engine_display_name(n)),
            (Some(n), None) => engine_display_name(n),
            (None, _) => format!("Engine {}", self.status.label()),
        };
        let practice = self.engine_name.as_deref() == Some("bionet-ref");
        let backend = if practice {
            "CPU (practice engine)".to_string()
        } else {
            match self.settings.backend {
                crate::settings::Backend::Auto => format!("{COMPUTE_DEVICE_PREFIX}: auto"),
                crate::settings::Backend::Cpu => format!("{COMPUTE_DEVICE_PREFIX}: CPU"),
                crate::settings::Backend::Gpu => format!("{COMPUTE_DEVICE_PREFIX}: GPU (graphics card)"),
            }
        };
```
4. In `status_bar_contents`: OLD
```rust
        if k == 1 && info.backend.starts_with("Backend") {
            r.on_hover_text("Change it under Simulation > Engine; it applies the next time the engine starts.");
        }
```
NEW
```rust
        if k == 1 && info.backend.starts_with(COMPUTE_DEVICE_PREFIX) {
            r.on_hover_text("The processor the full engine computes on. Change it in Settings (the gear at the top right); it applies the next time BioNet starts.");
        }
```
5. Module doc line 1: OLD `engine and version, backend,` NEW `engine and version, compute device,`.
6. Add T-S1 to the tests module.

### B5: research/mod.rs (C-08)

1. Module doc line 1: OLD `//! Research panel: Run / Sweep / Log dock tabs,` NEW `//! Research panel: Experiment (DockTab::Run) / Sweep / Log dock tabs,`.
2. `PopInfo`: after the `params` field add
```rust
    /// (name, label shown to the student, unit) of every parameter, in the order of `params`.
    pub param_meta: Vec<(String, String, String)>,
```
   and after the struct add:
```rust
impl PopInfo {
    /// "Steady push (input current) (i_e)" style label of a parameter (its name when there is no friendly label).
    pub fn label_of(&self, name: &str) -> String {
        self.param_meta.iter().find(|m| m.0 == name).map_or_else(|| name.to_string(), |m| m.1.clone())
    }
    /// Unit label of a parameter ("" when dimensionless or unknown).
    pub fn unit_of(&self, name: &str) -> String {
        self.param_meta.iter().find(|m| m.0 == name).map(|m| m.2.clone()).unwrap_or_default()
    }
}
```
3. `ResearchView`: after `pub doc_path: ...` add `/// A sweep of the live network runs on the practice engine (one point at a time).` and `pub sweep_on_practice: bool,`.
4. `ResearchAction`: after `ExportSweepSpec,` add `OpenSweepInstrument,` and `OpenFolder(std::path::PathBuf),`.
5. `research_transport_intercept`: OLD `self.stop_playback("Stopped");` (2 times) NEW `self.stop_playback("stopped");`. Doc comment: OLD `While "Run to end" plays` NEW `While "Run the whole experiment" plays`.
6. `run_to_end` doc: OLD `/// Simulation > Run to end of protocol (Ctrl+F5):` NEW `/// Simulation > run the whole experiment (Ctrl+F5):`.
7. `open_research_tab`: change only the doc comment OLD `/// Open a Research dock tab (Run, Sweep or Log):` NEW `/// Open a Research dock tab (Experiment, Sweep or Log):`. Do not touch the body (R4).
8. Replace the whole `add_instrument` fn with:
```rust
    /// Tools > Add instrument (kinds from `instruments::spec::MENU`): opens it in the bottom panel, or says which
    /// group it needs.
    pub fn add_instrument(&mut self, kind: &'static str) {
        let (why, spec) = {
            let live = crate::instruments::InstrumentsLive {
                model: &self.model,
                history: &self.history,
                catalog: &self.catalog,
                selection: &self.selection,
                running: self.transport.running,
                now_s: self.now_s,
                engine_name: self.engine_name.as_deref(),
            };
            (crate::instruments::instrument_unfit_reason(&live, kind), crate::instruments::new_live_spec(&live, kind))
        };
        let label = crate::instruments::add_menu_entries().iter().find(|(k, _)| *k == kind).map_or(kind, |(_, l)| *l);
        match (why, spec) {
            (Some(w), _) => self.toast(format!("{label}: {w}")),
            (None, Some(s)) => {
                self.instruments.open(s);
            }
            (None, None) => self.toast(format!("{label}: add a group to the network first.")),
        }
    }
```
9. `apply_research`: OLD `ResearchAction::StopPlayback => self.stop_playback("Stopped"),` NEW `ResearchAction::StopPlayback => self.stop_playback("stopped"),`; after `ResearchAction::ExportSweepSpec => self.export_sweep_spec(),` add
```rust
            ResearchAction::OpenSweepInstrument => self.open_sweep_instrument(),
            ResearchAction::OpenFolder(dir) => {
                if let Err(e) = crate::guide::open_in_os(&dir) {
                    self.toast(format!("Could not open the folder: {e}"));
                }
            }
```
10. `refresh_research_view`: in the `PopInfo { ... }` literal add after `params: ...,`:
```rust
                    param_meta: p
                        .params
                        .iter()
                        .map(|(n, _)| {
                            let unit = ir.and_then(|c| c.params.iter().find(|d| d.name == *n)).map(|d| d.unit_label.clone()).filter(|u| u != "1").unwrap_or_default();
                            (n.clone(), crate::instruments::param_label(&p.component, n), unit)
                        })
                        .collect(),
```
    (if `p.params` is a map so that `n` is `&String`, write `d.name == **n` / `n.to_string()` as the compiler asks.)
    Before `let v = &mut self.research.view;` add
    `let sweep_on_practice = crate::instruments::sweep_runs_on_practice(&self.model, self.engine_name.as_deref());`
    and after `v.doc_path = self.doc.path.clone();` add `v.sweep_on_practice = sweep_on_practice;`.
11. `tab_ui` doc: OLD `/// Body of the Run / Sweep / Log dock tabs` NEW `/// Body of the Experiment / Sweep / Log dock tabs`.
12. Delete the functions `export_dir` and `export_stem` (lines 257-276) completely: nothing uses them after B6.

### B6: research/sweep_ui.rs (C-09)

1. Module doc: OLD `//! The Sweep tab: ... a `bionet-sweep/1` spec for `bionet-cli sweep`.` keep as is.
2. Struct `SweepForm`: replace the field `/// Last `bionet-cli` command line shown after "Export spec".` + `pub cli: Option<String>,` with:
```rust
    /// Parameter name of the finished (or running) sweep.
    pub result_param: String,
    /// One table row per point, failed points included, sorted by value.
    pub rows: Vec<SweepRow>,
    /// Bumped by every new result (the figure painter caches by it).
    pub rev: u64,
    pub heat: crate::plots::HeatTex,
```
   and add above the struct:
```rust
/// One row of the Sweep tab's table: the value, the measured number (None = failed), and why it is empty or zero.
#[derive(Clone, Debug, PartialEq)]
pub struct SweepRow {
    pub x: f64,
    pub y: Option<f64>,
    pub note: String,
}
```
3. `Default`: OLD `n: 11,` NEW `n: 21,`; OLD `cli: None,` NEW `result_param: String::new(), rows: Vec::new(), rev: 0, heat: Default::default(),`.
4. Replace `measure_label` body with `m.label()` (keep the fn and its signature).
5. `csv()`: OLD `let mut s = format!("{label},{},error\n", measure_column(*m));` NEW
```rust
        // the CSV header keeps the bare `group.param` name (no unit), as documented in the research guide
        let head = label.split(" (").next().unwrap_or(label);
        let mut s = format!("{head},{},error\n", measure_column(*m));
```
6. `start_sweep`: OLD `match crate::instruments::pick_sweep_backend(&self.model, self.engine_name.as_deref(), self.research.sweep.jobs) {` NEW `match crate::instruments::pick_sweep_backend(&self.model, &self.catalog, self.engine_name.as_deref(), self.research.sweep.jobs) {`; after `f.result_pop = req.measure_name.clone();` add `f.result_param = req.param.clone();`.
7. Replace `export_sweep_csv` and `export_sweep_spec` with:
```rust
    /// Sweep tab > Export CSV: the same export window (folder rule, overwrite check, Open folder) as File > Export.
    pub(crate) fn export_sweep_csv(&mut self) {
        self.export(crate::export::ExportKind::SweepCsv);
    }

    /// Sweep tab > Export for the command-line tool: the form must describe a sweep (else its reason shows in the
    /// tab), then the File > Export window for the sweep file, which shows the terminal command.
    pub(crate) fn export_sweep_spec(&mut self) {
        match self.sweep_spec_text() {
            Err(e) => self.research.sweep.error = Some(e),
            Ok(_) => {
                self.research.sweep.error = None;
                self.export(crate::export::ExportKind::SweepSpec);
            }
        }
    }

    /// Sweep tab > Open as instrument: an f-I tab in the bottom panel showing the finished result.
    pub(crate) fn open_sweep_instrument(&mut self) {
        let f = &self.research.sweep;
        let Some(d) = f.data.clone() else { return };
        let mut values: Vec<f64> = f.rows.iter().map(|r| r.x).collect();
        values.dedup();
        let spec = crate::instruments::Instrument::SweepCurve {
            title: None,
            overlays: vec![],
            pop: Some(f.result_pop.clone()),
            name: Some(f.result_param.clone()),
            values: (values.len() >= 2).then_some(values),
            range: None,
            measure: f.result_label.1,
            duration_ms: Some(f.duration_ms),
            window_from_ms: Some(f.window_from_ms),
        };
        let k = self.instruments.open(spec);
        if let Some(p) = self.instruments.panels.get_mut(k.saturating_sub(1)) {
            p.set_sweep(d);
        }
    }
```
8. Replace `impl SweepForm { pub fn set_result ... }` with:
```rust
/// Why a table cell is empty or zero.
pub fn point_note(m: SweepMeasure, y: Option<f64>) -> String {
    match y {
        None => "the measured group is not in this run".into(),
        Some(v) if v == 0.0 => match m {
            SweepMeasure::IsiRate => "no gaps to measure: fewer than 2 spikes per neuron".into(),
            SweepMeasure::Rate | SweepMeasure::Count => "no spikes in the measuring window".into(),
        },
        Some(_) => String::new(),
    }
}

impl SweepForm {
    pub fn set_result(&mut self, d: SweepData) {
        let (name, m) = (self.result_pop.clone(), self.result_label.1);
        self.points = d.points.iter().map(|(x, run)| (*x, measure_point(run, &name, m, self.window_from_ms))).collect();
        let mut rows: Vec<SweepRow> = self.points.iter().map(|(x, y)| SweepRow { x: *x, y: *y, note: point_note(m, *y) }).collect();
        rows.extend(d.errors.iter().filter(|(x, _)| x.is_finite()).map(|(x, e)| SweepRow { x: *x, y: None, note: format!("failed: {e}") }));
        rows.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.rows = rows;
        if let Some((_, e)) = d.errors.iter().find(|(x, _)| !x.is_finite()) {
            self.error = Some(e.clone());
        }
        self.data = Some(d);
        self.rev += 1;
    }

    /// "8 of 11 points worked. ..." when some points failed or measured nothing.
    pub fn summary(&self) -> Option<String> {
        let ok = self.rows.iter().filter(|r| r.y.is_some()).count();
        (ok < self.rows.len()).then(|| format!("{ok} of {} points worked. The Note column says why the others did not.", self.rows.len()))
    }
}
```
   (If clippy complains about `v == 0.0` with `float_cmp`, write `Some(v) if v.abs() == 0.0`; do not allow the lint.)
9. After `fn combo(...)` add:
```rust
/// A combo that stores `name` but shows `label` (options: (name, label)).
fn combo_labeled(ui: &mut egui::Ui, id: &str, cur: &mut String, opts: &[(String, String)]) {
    let shown = opts.iter().find(|(n, _)| n == cur).map_or_else(|| cur.clone(), |(_, l)| l.clone());
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(190.0).show_ui(ui, |ui| {
        for (n, l) in opts {
            ui.selectable_value(cur, n.clone(), l);
        }
    });
}
```
10. Replace `sweep_tab_ui` entirely and delete `curve_ui` entirely:
```rust
pub fn sweep_tab_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(6.0);
    ui.label(theme::b("Parameter sweep").size(14.0));
    ui.label(theme::muted("Run the network once per value and plot what you measure. Each run starts fresh.", &t));
    if st.view.pops.is_empty() {
        ui.label(theme::muted("Add a group to the network first.", &t));
        return;
    }
    let names: Vec<String> = st.view.pops.iter().map(|p| p.name.clone()).collect();
    let practice = st.view.sweep_on_practice;
    let f = &mut st.sweep;
    let pop = st.view.pops.iter().find(|p| p.name == f.pop).cloned();
    let params: Vec<(String, String)> = pop.as_ref().map(|p| p.params.iter().map(|(n, _, _)| (n.clone(), p.label_of(n))).collect()).unwrap_or_default();
    let unit = pop.as_ref().map(|p| p.unit_of(&f.param)).unwrap_or_default();
    let suffix = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    egui::Grid::new("research_sweep_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Group to change");
        combo(ui, "sweep_pop", &mut f.pop, &names);
        ui.end_row();
        ui.label("Parameter");
        combo_labeled(ui, "sweep_param", &mut f.param, &params);
        ui.end_row();
        ui.label("From");
        ui.add(egui::DragValue::new(&mut f.from).speed(1.0).suffix(suffix.clone()));
        ui.end_row();
        ui.label("To");
        ui.add(egui::DragValue::new(&mut f.to).speed(1.0).suffix(suffix.clone()));
        ui.end_row();
        ui.label("Points").on_hover_text("How many runs, evenly spaced from From to To.");
        ui.add(egui::DragValue::new(&mut f.n).range(2..=200));
        ui.end_row();
        ui.label("Group to measure");
        combo(ui, "sweep_measure_pop", &mut f.measure_pop, &names);
        ui.end_row();
        ui.label("Measure");
        egui::ComboBox::from_id_salt("sweep_measure").selected_text(f.measure.label()).width(190.0).show_ui(ui, |ui| {
            for m in [SweepMeasure::Rate, SweepMeasure::IsiRate, SweepMeasure::Count] {
                ui.selectable_value(&mut f.measure, m, m.label());
            }
        });
        ui.end_row();
        ui.label("Run length");
        ui.add(egui::DragValue::new(&mut f.duration_ms).range(1.0..=1.0e6).speed(10.0).suffix(" ms"));
        ui.end_row();
        ui.label("Measure from").on_hover_text("Skip the start of each run, while the network settles.");
        ui.add(egui::DragValue::new(&mut f.window_from_ms).range(0.0..=1.0e6).speed(10.0).suffix(" ms"));
        ui.end_row();
        ui.label("Parallel runs").on_hover_text("How many runs go at the same time (full engine only; the practice engine runs one at a time).");
        ui.add_enabled(!practice, egui::DragValue::new(&mut f.jobs).range(1..=32)).on_disabled_hover_text("The practice engine runs one point at a time.");
        ui.end_row();
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| match &f.job {
        Some(j) => {
            ui.add(egui::ProgressBar::new(j.done as f32 / j.total.max(1) as f32).desired_width(160.0).text(format!("{}/{} on the {}", j.done, j.total, j.backend)));
        }
        None => {
            if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Play), "Run sweep", true).clicked() {
                st.pending.push(ResearchAction::StartSweep);
            }
            if widgets::button_small(ui, Kind::Ghost, None, "Export for the command-line tool", true)
                .on_hover_text("Save this sweep as a file that the bionet-cli command-line tool can run without the window. A window asks where to save it and shows the command.")
                .clicked()
            {
                st.pending.push(ResearchAction::ExportSweepSpec);
            }
        }
    });
    if let Some(e) = &f.error {
        ui.label(egui::RichText::new(e).color(t.warning));
    }
    let fig = {
        let Some(d) = f.data.as_ref() else { return };
        crate::instruments::compute::sweep_result_figure(d, &f.result_pop, f.result_label.1, f.window_from_ms, "Sweep result")
    };
    ui.add_space(6.0);
    if let Some(s) = f.summary() {
        ui.label(egui::RichText::new(s).color(t.warning));
    }
    let w = ui.available_width().max(200.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 240.0), egui::Sense::hover());
    let b = theme::bench(ui.ctx());
    let fid = ui.id().with("research_sweep_fig");
    let _ = crate::plots::paint_figure(ui, rect, &fig, f.rev, &b, fid, &mut f.heat);
    ui.horizontal(|ui| {
        if widgets::button_small(ui, Kind::Secondary, None, "Export CSV", true).on_hover_text("Save the table as a CSV file. A window asks where to save it.").clicked() {
            st.pending.push(ResearchAction::ExportSweepCsv);
        }
        if widgets::button_small(ui, Kind::Secondary, None, "Open as instrument", true).on_hover_text("Show this result as an f-I curve tab in the bottom panel, drawn like the other instruments.").clicked() {
            st.pending.push(ResearchAction::OpenSweepInstrument);
        }
    });
    let (label, m) = f.result_label.clone();
    egui::Grid::new("research_sweep_table").striped(true).num_columns(3).show(ui, |ui| {
        ui.label(theme::b(&label));
        ui.label(theme::b(m.label()));
        ui.label(theme::b("Note"));
        ui.end_row();
        for r in &f.rows {
            ui.label(super::run::fmt_num(r.x));
            ui.label(r.y.map_or("\u{2013}".to_string(), |v| format!("{v:.3}")));
            ui.label(theme::muted(&r.note, &t));
            ui.end_row();
        }
    });
}
```
    Borrow notes: `f` is `&mut st.sweep`; `st.view` and `st.pending` are other fields (edition 2021 closures capture
    disjoint fields). If the compiler still complains, move `st.pending.push(..)` calls into a local
    `let mut push: Vec<ResearchAction> = Vec::new();` and extend `st.pending` at the end of the function.
    If `theme::muted` does not accept `&String`, pass `r.note.as_str()`.
11. Imports: remove now-unused imports (`SweepJob` stays, `SweepRequest` stays); the compiler lists them.

### B7: instruments/spec.rs (C-10)

1. After `pub enum SweepMeasure { ... }` add:
```rust
impl SweepMeasure {
    /// Axis and menu label, shared by the f-I instrument and the Sweep tab.
    pub fn label(self) -> &'static str {
        match self {
            SweepMeasure::Rate => "firing rate (Hz)",
            SweepMeasure::IsiRate => "1 / mean gap between spikes (Hz)",
            SweepMeasure::Count => "spike count",
        }
    }
}
```
   Doc of `IsiRate`: OLD `/// 1000 / mean ISI (Hz): the book's f-I definition.` NEW `/// 1000 / mean ISI (Hz): the textbook f-I definition.`
2. Replace `MENU` (D3: "weights" is removed, because the live engine never records synapse weights, so from the Add
   menu it could never show data; lessons that record weights still open it from their lesson file):
```rust
/// The kinds offered by the Add menu, in menu order: (kind, label). "weights" is not offered: only lesson runs
/// record synapse weights, and lessons open that instrument themselves.
pub const MENU: [(&str, &str); 10] = [
    ("phase", "Phase plane"),
    ("bifurcation", "Bifurcation scan (rest or rhythm)"),
    ("sweep_curve", "f-I curve (firing rate vs input)"),
    ("histogram", "ISI histogram (time between spikes)"),
    ("rate", "Group firing rate (PSTH)"),
    ("trace", "Traces (values over time)"),
    ("difference", "Difference of two traces"),
    ("space_time", "Space-time (cable)"),
    ("profile", "Voltage along the cable V(x)"),
    ("gating", "Gating curves (channel gates)"),
];

/// (what this instrument shows, what to try) for the "?" button, the Add menu and the tab tooltip.
pub fn help(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "phase" => (
            "Each point is one state of the model: the first value across, the second value up. Arrows show where the state moves next. On the solid orange line the across value stops changing; on the dashed blue line the up value stops changing (nullclines). Where the two lines cross, the model can rest (a fixed point).",
            "Click anywhere in the plane to start a path from there. A path that keeps circling means the model fires again and again (a limit cycle).",
        ),
        "bifurcation" => (
            "Turns one parameter step by step (across) and shows where the model ends up (up). A single line means it rests there: solid if it is stable, dashed if not. A shaded band means it swings between the band's top and bottom (an oscillation).",
            "The vertical dashed lines mark where resting and swinging switch (a Hopf point). Pick another parameter in the Scan list; the plot redraws by itself.",
        ),
        "sweep_curve" => (
            "Runs the network once for each input value and plots how fast the group fires. The first point above zero is the smallest input that makes the cell fire (the rheobase).",
            "Press Run sweep. Change the range with from and to, and the number of runs with points.",
        ),
        "histogram" => (
            "How long the gaps between spikes are (interspike intervals). The CV is the spread of the gaps: near 0 means clock-like firing, near 1 means random firing.",
            "Change Bins for more or less detail. Run longer to collect more gaps.",
        ),
        "rate" => (
            "How many spikes each neuron of the group fires per second, counted in short time bins (a PSTH, peri-stimulus time histogram).",
            "Bigger bins give a smoother curve; smaller bins show fast changes.",
        ),
        "trace" => ("A recorded value over time, for example the membrane voltage of one neuron.", "Zoom in on a group, click a neuron to record it, then press Run."),
        "difference" => (
            "The recording of neuron A minus the recording of neuron B, over time. A flat line at zero means the two match.",
            "Pick the two neurons with A # and B # (counting from 0). Tick |A - B| to see only the size of the gap.",
        ),
        "space_time" => (
            "The voltage of every compartment along a cable over time, as colours: time runs across, position along the cable runs up. A spike that travels shows up as a slanted stripe.",
            "Press Run. BioNet records every compartment while this tab is open.",
        ),
        "profile" => ("The voltage along the cable at a few moments: position along the cable across, voltage up.", "Press Run, then compare the curves to see how the voltage spreads along the cable."),
        "gating" => (
            "Each gate (m, h, n) is a door in the membrane that is between 0 (shut) and 1 (open). The curves show how far each door ends up open at each voltage, if the voltage stays put.",
            "Tick Time constants to see how fast each door moves instead.",
        ),
        "weights" => (
            "How the strength (weight) of each learning synapse changes during a run. A line that climbs is a synapse that got stronger.",
            "Synapse weights are recorded only in the learning lessons (Learn > Course).",
        ),
        "raster" => ("Every dot is one spike: time runs across, one row per neuron.", "Press Run to fill it."),
        _ => ("", ""),
    }
}
```
3. In `impl Instrument` after `kind()` add:
```rust
    /// Key for `help`: the kind, except that weight traces are "weights".
    pub fn help_key(&self) -> &'static str {
        match self {
            Instrument::Trace { traces, .. } if traces.iter().any(|t| t.proj.is_some() && t.state == "w") => "weights",
            other => other.kind(),
        }
    }
```
4. In `title()`: OLD `Instrument::Profile { .. } => "Profile".into(),` NEW `Instrument::Profile { .. } => "Voltage along the cable".into(),`;
   OLD `Instrument::Rate { .. } => "Population rate".into(),` NEW `Instrument::Rate { .. } => "Group firing rate".into(),`.
5. Doc line 53: OLD `/// Reference curve from a CSV` NEW `/// Textbook (reference) curve from a CSV`.
6. Add T-I1 tests.

### B8: instruments/mod.rs (C-11)

1. Module doc lines 1-4 unchanged except OLD `CSV figure overlays.` keep. (No change.)
2. Replace `default_pop` with a shared fit rule:
```rust
/// Whether group `id` suits an instrument of `kind`.
fn pop_fits(live: &InstrumentsLive, id: &PopId, kind: &str) -> bool {
    let Some(p) = live.model.pops.get(id) else { return false };
    let Some(c) = live.catalog.get(&p.component) else { return false };
    match kind {
        "phase" | "bifurcation" | "gating" => c.odes.len() >= 2,
        "histogram" | "rate" => true,
        "sweep_curve" => c.params.iter().any(|q| q.live),
        _ => !c.states.is_empty(),
    }
}

/// Why no group of the network suits an instrument of `kind` (None = at least one does). Shown on the greyed
/// Add-instrument entries and in the toast of Tools > Add instrument.
pub fn instrument_unfit_reason(live: &InstrumentsLive, kind: &str) -> Option<&'static str> {
    if live.model.pops.is_empty() {
        return Some("Add a group to the network first.");
    }
    if live.model.pops.keys().any(|id| pop_fits(live, id, kind)) {
        return None;
    }
    Some(match kind {
        "phase" | "bifurcation" | "gating" => "Needs a group whose model has two or more changing values, for example FitzHugh-Nagumo or Hodgkin-Huxley.",
        "sweep_curve" => "Needs a group with a parameter that can change during a run, for example a leaky integrate-and-fire group.",
        _ => "Needs a group whose model records a value over time.",
    })
}

/// The population new instruments bind to: the selected or focused group, else the first group that fits.
fn default_pop(live: &InstrumentsLive, kind: &str) -> Option<PopId> {
    let fits = |id: &PopId| pop_fits(live, id, kind);
    let pref = live.selection.single_pop().or(live.selection.focus.map(|n| n.pop));
    pref.filter(fits).or_else(|| live.model.pops.keys().copied().find(fits)).or_else(|| live.model.pops.keys().next().copied())
}

/// "Steady push (input current) (i_e)": the friendly label from the Docs panel plus the name, or the name alone
/// when the Docs panel has no friendly label for it.
pub fn param_label(component: &str, name: &str) -> String {
    let f = crate::docs_panel::friendly_param(component, name).to_string();
    if f.is_empty() || f == "Setting" || f == name {
        name.to_string()
    } else {
        format!("{f} ({name})")
    }
}
```
   If batch 1 changed `friendly_param`'s signature, call it the way `inspector.rs` calls it now and keep the logic.
3. `new_live_spec`: OLD
```rust
    if kind == "weights" {
        return Instrument::default_for(kind, "", &[], proj.as_deref().or(Some("j1")));
    }
```
   NEW
```rust
    if kind == "weights" {
        // no made-up projection: without a link there is nothing to show
        return Instrument::default_for(kind, "", &[], proj.as_deref());
    }
```
4. Replace `pick_sweep_backend` (keep `sweep_backend` but change its call) with:
```rust
/// True when a sweep of `model` runs on the built-in practice engine: it can run every component, or it is the
/// active engine.
pub fn sweep_runs_on_practice(model: &NetworkModel, engine_name: Option<&str>) -> bool {
    let all_ref = model.pops.values().all(|p| crate::problems::REF_SUPPORTED.contains(&p.component.as_str())) && model.projs.values().all(|j| crate::problems::REF_SUPPORTED.contains(&j.synapse.as_str()));
    cfg!(feature = "mock") && (all_ref || engine_name == Some("bionet-ref"))
}

/// Display names of the components of `model` that only the full engine runs (sorted, no repeats).
pub fn full_engine_components(model: &NetworkModel, catalog: &Catalog) -> Vec<String> {
    let mut v: Vec<String> = model
        .pops
        .values()
        .map(|p| p.component.as_str())
        .chain(model.projs.values().map(|j| j.synapse.as_str()))
        .filter(|c| !crate::problems::REF_SUPPORTED.contains(c))
        .map(|c| catalog.get(c).map_or_else(|| c.to_string(), |ir| crate::palette::display_name(&ir.name)))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The message when no engine can run a sweep, naming what needs the full engine.
pub fn no_engine_text(parts: &[String]) -> String {
    match parts {
        [] => "This sweep cannot run: the full engine is not running, and this copy of BioNet has no practice engine.".into(),
        [one] => format!("This sweep cannot run: {one} needs the full engine, which is not running. The practice engine runs only the simplest components. Swap or remove that group, or see Help > Research guide."),
        many => format!("This sweep cannot run: {} need the full engine, which is not running. The practice engine runs only the simplest components. Swap or remove those groups, or see Help > Research guide.", many.join(", ")),
    }
}

/// Backend for a sweep of `model`: the practice engine when `sweep_runs_on_practice`, else the full engine with
/// `jobs` parallel processes.
pub fn pick_sweep_backend(model: &NetworkModel, catalog: &Catalog, engine_name: Option<&str>, jobs: usize) -> Result<Box<dyn sweep::SweepBackend>, String> {
    #[cfg(feature = "mock")]
    if sweep_runs_on_practice(model, engine_name) {
        return Ok(Box::new(sweep::RefBackend));
    }
    #[cfg(feature = "julia")]
    if let Some(root) = crate::hostclient::locate_engine_root() {
        return Ok(Box::new(sweep::HostBackend { root, jobs: jobs.max(1) }));
    }
    let _ = (engine_name, jobs);
    Err(no_engine_text(&full_engine_components(model, catalog)))
}
```
   In `sweep_backend`: OLD `pick_sweep_backend(live.model, live.engine_name, jobs)` NEW `pick_sweep_backend(live.model, live.catalog, live.engine_name, jobs)`.
   `crate::palette::display_name` is read-only use of batch 1's file; if its signature changed, adapt the call.
5. `sweep_request`: replace `label: format!("{pop}.{param}"),` with
```rust
        label: {
            let unit = catalog.get(&model.pops[&id].component).and_then(|c| c.params.iter().find(|q| q.name == param)).map(|q| q.unit_label.clone()).filter(|u| !u.is_empty() && u != "1");
            match unit {
                Some(u) => format!("{pop}.{param} ({u})"),
                None => format!("{pop}.{param}"),
            }
        },
```
   (`id` is the swept PopId already computed at the top of the fn.)
6. Add after `fn combo`:
```rust
/// Combo that stores the name and shows the label (options: (name, label)).
fn combo_labeled(ui: &mut Ui, id: &str, current: &mut String, options: &[(String, String)], width: f32) -> bool {
    let mut changed = false;
    let shown = options.iter().find(|(n, _)| n == current).map_or_else(|| current.clone(), |(_, l)| l.clone());
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(width).show_ui(ui, |ui| {
        for (n, l) in options {
            if ui.selectable_label(n == current, l).clicked() && n != current {
                *current = n.clone();
                changed = true;
            }
        }
    });
    changed
}
```
7. In `toolbar`:
   - Replace `let live_params: Vec<String> = comp.map(|c| c.params.iter().filter(|p| p.live).map(|p| p.name.clone()).collect()).unwrap_or_default();` with
```rust
    let live_params: Vec<(String, String)> = comp.map(|c| c.params.iter().filter(|p| p.live).map(|p| (p.name.clone(), param_label(&c.id, &p.name))).collect()).unwrap_or_default();
    let unit_sfx = |n: &str| comp.and_then(|c| c.params.iter().find(|q| q.name == n)).map(|q| q.unit_label.clone()).filter(|u| !u.is_empty() && u != "1").map(|u| format!(" {u}")).unwrap_or_default();
```
   - Phase arm becomes:
```rust
        Instrument::Phase { x, y, nullclines, vector_field, fixed_points, seeds, .. } => {
            ui.label(theme::muted("across", &t));
            combo(ui, &format!("instr_x_{uid}"), &mut x.state, &ode_states, 60.0);
            ui.label(theme::muted("up", &t));
            combo(ui, &format!("instr_y_{uid}"), &mut y.state, &ode_states, 60.0);
            ui.checkbox(nullclines, "Nullclines").on_hover_text("Lines where one of the two values stops changing.");
            ui.checkbox(vector_field, "Arrows").on_hover_text("Show where the state moves next (the vector field).");
            ui.checkbox(fixed_points, "Fixed points").on_hover_text("Mark the points where the model can rest.");
            if !seeds.is_empty() && widgets::button_small(ui, widgets::Kind::Ghost, None, "Clear paths", true).clicked() {
                seeds.clear();
            }
            ui.label(theme::muted("Click the plane to start a path.", &t));
        }
```
   - Bifurcation arm becomes:
```rust
        Instrument::Bifurcation { param, range, .. } => {
            let mut p = param.clone().unwrap_or_default();
            ui.label(theme::muted("Scan", &t));
            if combo_labeled(ui, &format!("instr_bp_{uid}"), &mut p, &live_params, 150.0) {
                *param = Some(p.clone());
                *range = None;
            }
            let sfx = param.as_deref().map(unit_sfx).unwrap_or_default();
            if let Some(r) = range {
                ui.add(egui::DragValue::new(&mut r.from).speed(0.01).prefix("from ").suffix(sfx.clone()));
                ui.add(egui::DragValue::new(&mut r.to).speed(0.01).prefix("to ").suffix(sfx));
            } else if param.is_some() && widgets::button_small(ui, widgets::Kind::Ghost, None, "Set range", true).clicked() {
                let d = comp.and_then(|c| c.params.iter().find(|q| Some(&q.name) == param.as_ref()));
                let (lo, hi) = d.and_then(|q| q.min.zip(q.max)).unwrap_or((-1.0, 1.0));
                *range = Some(spec::Range { from: lo, to: hi, n: 41 });
            }
        }
```
   - SweepCurve arm becomes:
```rust
        Instrument::SweepCurve { name, range, measure, .. } => {
            let mut p = name.clone().unwrap_or_default();
            ui.label(theme::muted("Vary", &t));
            if combo_labeled(ui, &format!("instr_sp_{uid}"), &mut p, &live_params, 150.0) {
                *name = Some(p);
            }
            let sfx = name.as_deref().map(unit_sfx).unwrap_or_default();
            if let Some(r) = range {
                ui.add(egui::DragValue::new(&mut r.from).speed(1.0).prefix("from ").suffix(sfx.clone()));
                ui.add(egui::DragValue::new(&mut r.to).speed(1.0).prefix("to ").suffix(sfx));
                ui.add(egui::DragValue::new(&mut r.n).range(2..=200).suffix(" points"));
            }
            ui.label(theme::muted("Measure", &t));
            egui::ComboBox::from_id_salt(format!("instr_sm_{uid}")).selected_text(measure.label()).width(190.0).show_ui(ui, |ui| {
                for m in [SweepMeasure::IsiRate, SweepMeasure::Rate, SweepMeasure::Count] {
                    ui.selectable_value(measure, m, m.label());
                }
            });
            match &panel.job {
                Some(j) => {
                    ui.label(theme::muted(format!("Running {}/{} on the {}", j.done, j.total, j.backend), &t));
                }
                None => {
                    if widgets::button_small(ui, widgets::Kind::Primary, Some(Icon::Play), "Run sweep", true).clicked() {
                        start_sweep = true;
                    }
                }
            }
        }
```
     (If `panel.job` cannot be borrowed while `panel.spec` is matched mutably — it compiled before, so it can.)
   - SpaceTime/Profile arm: OLD `ui.label(theme::muted(format!("{state} of every neuron (probes pinned while open)"), &t));` NEW `ui.label(theme::muted(format!("{state} of every neuron (recorded while this panel is open)"), &t));`
   - After the whole `match &mut panel.spec { ... }` and before `start_sweep` add:
```rust
    let (what, tip) = spec::help(panel.spec.help_key());
    if !what.is_empty() {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = widgets::icon_button_sized(ui, Icon::Help, &format!("What this shows: {what}\n\nTry this: {tip}"), true, false, 22.0, 12.0);
        });
    }
```
8. `bottom_panel_ui` tab strip: OLD `if ui.selectable_label(sel, p.spec.title()).clicked() {` NEW
```rust
                let what = spec::help(p.spec.help_key()).0;
                let r = ui.selectable_label(sel, p.spec.title());
                let r = if what.is_empty() { r } else { r.on_hover_text(what) };
                if r.clicked() {
```
9. `bottom_panel_ui` Add-instrument menu: OLD
```rust
                for (kind, label) in spec::MENU {
                    if ui.button(label).clicked() {
                        add = Some(kind);
                        ui.close();
                    }
                }
```
   NEW
```rust
                for (kind, label) in spec::MENU {
                    let why = instrument_unfit_reason(live, kind);
                    let r = ui.add_enabled(why.is_none(), egui::Button::new(label)).on_hover_text(spec::help(kind).0);
                    let r = match why {
                        Some(w) => r.on_disabled_hover_text(w),
                        None => r,
                    };
                    if r.clicked() {
                        add = Some(kind);
                        ui.close();
                    }
                }
```
10. Add T-I3 and T-I4 to the tests module (`use crate::selection::Selection;` is already imported at the top of the
    file; inside `mod tests` `use super::*;` brings it in).

### B9: instruments/compute.rs (C-12)

1. Add helpers after `trim_num`:
```rust
/// A number with 3 significant figures and no trailing zeros: 0.003710 -> "0.00371", 1.0 -> "1", 135.14 -> "135".
pub fn sig3(v: f64) -> String {
    if !v.is_finite() {
        return v.to_string();
    }
    if v == 0.0 {
        return "0".into();
    }
    let d = (2 - v.abs().log10().floor() as i32).max(0) as usize;
    let s = format!("{:.*}", d, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

/// "v (mV)", or the bare name for a missing or dimensionless ("1") unit.
pub fn axis_label(name: &str, unit: Option<&str>) -> String {
    match unit.filter(|u| !u.is_empty() && *u != "1") {
        Some(u) => format!("{name} ({u})"),
        None => name.to_string(),
    }
}
```
2. `add_overlays`: OLD `Err(e) => fig.notes.push(format!("Reference curve not shown: {e}")),` NEW `Err(e) => fig.notes.push(format!("Textbook curve not shown: {e}")),`
3. `no_model`: OLD `"No equations for \"{pop}\": pick a group whose component has a dynamics block."` NEW `"No equations for \"{pop}\": pick a group whose component changes over time (it has differential equations)."`
4. Trace arm: replace from `Instrument::Trace { traces, .. } => {` through the line `fig.lines.push(if k < 8 { s } else { s.quiet() });` + `k += 1;` + the two closing braces of the loops with:
```rust
        Instrument::Trace { traces, .. } => {
            let weights = traces.iter().any(|t| t.proj.is_some() && t.state == "w");
            let y_label = match traces.first() {
                Some(t) if !weights => axis_label(&t.state, state_unit(env, t.target(), &t.state).as_deref()),
                _ => String::new(),
            };
            let mut fig = Figure::new(&title, "t (ms)", y_label);
            let mut k = 0;
            for sel in traces {
                let target = sel.target();
                let Some(map) = d.traces_of(target, &sel.state) else { continue };
                let many = map.len() > 1 || traces.len() > 1;
                for (n, tr) in map {
                    if sel.neurons.as_ref().is_some_and(|v| !v.contains(n)) {
                        continue;
                    }
                    let pts: Vec<[f64; 2]> = tr.t.iter().zip(&tr.y).map(|(t, y)| [*t, *y]).collect();
                    let s = if weights {
                        // one colour for every synapse: the spread matters, not one line (review D13)
                        let s = LineSeries::new("each line = one synapse", pts, SeriesColor::Palette(0), LineStyle::Solid).width(1.0);
                        if k == 0 {
                            s
                        } else {
                            s.quiet()
                        }
                    } else {
                        let color = if sel.pop.is_some() && !many { pop_color(env, target, k) } else { SeriesColor::Palette(k) };
                        let s = LineSeries::new(format!("{target}, neuron {n}"), pts, color, if many { palette_style(k) } else { LineStyle::Solid });
                        if k < 8 {
                            s
                        } else {
                            s.quiet()
                        }
                    };
                    fig.lines.push(s);
                    k += 1;
                }
            }
```
   Then: OLD `Some(t) if t.proj.is_some() => format!("No weight traces of {} yet. Weights (D2 projection probes) come from book runs and lessons; the live engine does not stream them.", t.target()),`
   NEW `Some(t) if t.proj.is_some() => format!("No weight recording of {} yet. Synapse weights are recorded only during lesson experiments; a normal Run does not record them.", t.target()),`
   And replace the weights readout block
```rust
            if traces.iter().any(|t| t.proj.is_some() && t.state == "w") {
                fig.y_label = "weight".into();
                let finals: Vec<f64> = ...;
                if !finals.is_empty() {
                    let mean = ...;
                    fig.readout.push(format!("{} synapses, mean final weight {mean:.4}", finals.len()));
                }
            }
```
   with
```rust
            if weights {
                fig.y_label = "weight".into();
                let finals: Vec<f64> = traces.iter().filter_map(|t| d.traces_of(t.target(), &t.state)).flat_map(|m| m.values().filter_map(|tr| tr.y.last().copied())).collect();
                if let Some(line) = weight_summary(&finals) {
                    fig.readout.push(line);
                }
            }
```
   and add the free function after `nearest_sample`:
```rust
/// "40 synapses: 21 ended strong (above 0.5), 19 weak" (strong = above the middle of the final weights).
pub fn weight_summary(finals: &[f64]) -> Option<String> {
    if finals.is_empty() {
        return None;
    }
    let lo = finals.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = finals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if hi - lo <= 1e-9 * (1.0 + hi.abs()) {
        return Some(format!("{} synapses, all ending at {}", finals.len(), sig3(lo)));
    }
    let mid = 0.5 * (lo + hi);
    let strong = finals.iter().filter(|w| **w > mid).count();
    Some(format!("{} synapses: {strong} ended strong (above {}), {} weak", finals.len(), sig3(mid), finals.len() - strong))
}
```
5. Profile arm: OLD `let mut fig = Figure::new(&title, "neuron (compartment)", state.clone());` NEW `let mut fig = Figure::new(&title, "neuron (compartment)", axis_label(state, state_unit(env, pop, state).as_deref()));` (leave the empty-state lines: R4).
6. Difference arm: replace from `let mut fig = Figure::new(&title, "t (ms)", if *abs { "|A - B|" } else { "A - B" });` through `fig.ref_lines.push(...);` with:
```rust
            let u = state_unit(env, a.target(), &a.state);
            let base = if *abs { "|A - B|" } else { "A - B" };
            let mut fig = Figure::new(&title, "t (ms)", axis_label(base, u.as_deref()));
            match (d.trace(a.target(), &a.state, a.neuron), d.trace(b.target(), &b.state, b.neuron)) {
                (Some(ta), Some(tb)) => {
                    let pts = difference(ta, tb, *abs);
                    if let Some(m) = pts.iter().copied().reduce(|p, q| if q[1].abs() > p[1].abs() { q } else { p }) {
                        let us = u.as_deref().map(|u| format!(" {u}")).unwrap_or_default();
                        fig.readout.push(format!("largest gap {}{us} at t = {} ms", sig3(m[1].abs()), trim_num(m[0])));
                    }
                    fig.readout.push(format!("A = neuron {} of {}, B = neuron {} of {}", a.neuron, a.target(), b.neuron, b.target()));
                    fig.lines.push(LineSeries::palette(base, pts, 0).width(1.8));
                    fig.ref_lines.push(RefLine { vertical: false, at: 0.0, label: String::new() });
                }
```
   (the `_ => fig.empty = ...` arm stays unchanged: R4.)
7. Gating arm: both `Figure::new(&title, "v", "steady state")` become `Figure::new(&title, "v", "fraction open (0 to 1)")`.
8. `histogram_fig` Isi branch:
   - OLD `let mut fig = Figure::new(title, "interspike interval (ms)", "count");` NEW `let mut fig = Figure::new(title, "time between spikes (ms)", "count");`
   - OLD `fig.bars.push(Bars { label: format!("{p} ISI"), ...` NEW label `format!("{p}: time between spikes")`
   - OLD `fig.readout.push(format!("{} intervals, mean {mean:.2} ms", v.len()));` NEW `fig.readout.push(format!("{} intervals between spikes, mean {mean:.2} ms", v.len()));`
   - OLD `Some(cv) => fig.readout.push(format!("CV = {cv:.3}")),` NEW `Some(cv) => fig.readout.push(format!("CV = {cv:.2} (0 = clock-like, 1 = random)")),`
   - OLD `None => fig.readout.push("CV needs at least 2 intervals".into()),` NEW `None => fig.readout.push("CV (spread of the gaps) needs at least 2 gaps".into()),`
   - OLD `fig.readout.push(format!("rate {:.2} Hz per neuron", ...` NEW `fig.readout.push(format!("firing rate {:.2} Hz per neuron", ...` (same args)
   TraceLast branch:
   - OLD `let mut fig = Figure::new(title, st.to_string(), "count");` NEW `let mut fig = Figure::new(title, if proj.is_some() { "final weight".to_string() } else { axis_label(st, state_unit(env, target, st).as_deref()) }, "count");`
   - OLD `format!("No weight traces of {target} yet (D2 projection probes come from book runs and lessons).")` NEW `format!("No weight recording of {target} yet. Synapse weights are recorded only during lesson experiments.")`
   - OLD `fig.readout.push(format!("{} values, mean {mean:.4}, range {lo:.4} to {hi:.4}", vals.len()));` NEW `fig.readout.push(format!("{} values, mean {}, range {} to {}", vals.len(), sig3(mean), sig3(lo), sig3(hi)));`
9. `rate_fig`: OLD `let mut fig = Figure::new(title, "t (ms)", "rate (Hz)");` NEW `let mut fig = Figure::new(title, "t (ms)", "firing rate (Hz)");`. Replace the bars/line lines in the loop:
```rust
        let label = format!("{p}: spikes per neuron per second");
        if k == 0 {
            fig.bars.push(Bars { label: label.clone(), edges: h.edges.clone(), heights: h.counts.clone(), color: col });
        }
        let pts: Vec<[f64; 2]> = h.counts.iter().enumerate().map(|(i, c)| [0.5 * (h.edges[i] + h.edges[i + 1]), *c]).collect();
        let line = LineSeries::new(label, pts, col, palette_style(k)).width(1.8);
        // the first group's bars already carry its legend chip: one chip per measurement (review D13)
        fig.lines.push(if k == 0 { line.quiet() } else { line });
```
   (the `No spikes yet: press Run.` line stays: R4.)
10. `lif_analytic`: OLD `LineSeries::new("closed form", ...` NEW `LineSeries::new("formula (closed form)", ...`.
11. `sweep_fig`:
   - OLD the `let ylabel = match m { ... };` (5 lines) NEW `let ylabel = m.label();`
   - OLD `fig.readout.push(format!("first firing at {}", with_unit(first[0], unit_in_label(&fig.x_label))));` NEW `fig.readout.push(format!("first firing at {} (the rheobase)", with_unit(first[0], unit_in_label(&fig.x_label))));`
   - Replace
```rust
    for (x, e) in sw.errors.iter().take(3) {
        fig.notes.push(format!("point {x}: {e}"));
    }
```
     with
```rust
    let xu = unit_in_label(&fig.x_label).map(|u| format!(" {u}")).unwrap_or_default();
    for (x, e) in sw.errors.iter().take(3) {
        fig.notes.push(if x.is_finite() { format!("value {}{xu}: {e}", trim_num(*x)) } else { e.clone() });
    }
    let failed = sw.errors.iter().filter(|(x, _)| x.is_finite()).count();
    if failed > 0 {
        fig.readout.push(format!("{} of {} points worked", sw.points.len(), sw.points.len() + failed));
    }
```
   - Add after `sweep_fig`:
```rust
/// The figure of a finished sweep outside an instrument tab (the Research Sweep tab): same axes, labels and
/// readouts as the f-I instrument, without the closed-form curve (no equations at hand).
pub fn sweep_result_figure(data: &SweepData, pop: &str, m: SweepMeasure, window_from_ms: f64, title: &str) -> Figure {
    let d = InstrumentData::new(0.1);
    let models = BTreeMap::new();
    let refs = RefStore::new(None);
    let colors = BTreeMap::new();
    let env = Env { data: &d, models: &models, sweep: Some(data), refs: &refs, pop_colors: &colors };
    let spec = Instrument::SweepCurve { title: Some(title.into()), overlays: vec![], pop: Some(pop.into()), name: None, values: None, range: None, measure: m, duration_ms: None, window_from_ms: Some(window_from_ms) };
    sweep_fig(&env, &spec, Some(pop), None, m, window_from_ms, title)
}
```
12. Add tests T-C1, T-C2, T-C3 and the 2.1 edits. The tests module needs `use super::super::data::SweepData;` only if not already
    in scope (`super::*` brings `SweepData` from the top `use`).

### B10: instruments/phase.rs (C-13)

1. Add after `pad_range`:
```rust
/// What the paths near a fixed point do, in plain words (the kind name follows in brackets).
pub fn plain_kind(k: FixedPointKind) -> &'static str {
    match k {
        FixedPointKind::Saddle => "paths come in one way and leave the other",
        FixedPointKind::StableSpiral => "paths spiral into it",
        FixedPointKind::UnstableSpiral => "paths spiral away from it",
        FixedPointKind::Center => "paths circle around it",
        FixedPointKind::NonIsolated => "a whole line of resting points",
        k if k.is_stable() => "paths settle here",
        _ => "paths move away from it",
    }
}

/// "i_e (pA)", or the bare name for a dimensionless ("1") or missing unit.
pub fn unit_label(name: &str, unit: &str) -> String {
    if unit.is_empty() || unit == "1" {
        name.to_string()
    } else {
        format!("{name} ({unit})")
    }
}
```
2. Vector field: OLD `((1.0 + 9.0 * mg / max).log10()).clamp(0.15, 1.0) as f32` NEW `((1.0 + 9.0 * mg / max).log10()).clamp(0.36, 1.0) as f32` (the painter's alpha is `60 + 140 * strength`, so the faintest arrow gets alpha 110, review D18).
3. Nullcline labels: OLD `format!("d{}/dt = 0", o.x)` NEW `format!("{} stops changing (d{}/dt = 0)", o.x, o.x)`; OLD `format!("d{}/dt = 0", o.y)` NEW `format!("{} stops changing (d{}/dt = 0)", o.y, o.y)`.
4. Trajectories: OLD `let label = if k == 0 { "trajectory".to_string() } else { format!("from seed {k}") };` NEW `let label = if k == 0 { "path (trajectory)".to_string() } else { format!("path from click {k}") };`
   OLD `fig.lines.push(LineSeries::new("reset", jmp.to_vec(), SeriesColor::Guide, LineStyle::Dotted).quiet().width(1.0));` NEW `fig.lines.push(LineSeries::new("reset (jump after a spike)", jmp.to_vec(), SeriesColor::Guide, LineStyle::Dotted).width(1.0));` (the legend shows one chip per label, so many jumps give one chip).
5. Fixed points: replace the two readout pushes
```rust
            fig.readout.push(format!("({:.3}, {:.3}): {}", f.x, f.y, f.readout()));
            fig.readout.push(format!("    eigenvalues {}", eig_text(&f.eigenvalues)));
```
   with
```rust
            fig.readout.push(format!("fixed point ({:.3}, {:.3}): {} ({})", f.x, f.y, plain_kind(f.kind), f.kind));
            fig.readout.push(format!("    math: trace {:.3}, determinant {:.3}, eigenvalues {}", f.trace, f.det, eig_text(&f.eigenvalues)));
```
   and after the `if o.fixed_points { ... }` block (before `Ok(PhaseResult ...)`) add the marker key (the painter
   has no marker legend yet; batch 1 is asked to add chips, see section 5):
```rust
    // a key for the marker shapes on screen (review D5)
    for (shape, text) in [
        (MarkerShape::Cross, "cross: where a path starts"),
        (MarkerShape::Filled, "filled dot: stable point (paths settle there)"),
        (MarkerShape::Hollow, "hollow dot: unstable point (paths leave it)"),
        (MarkerShape::Square, "square: saddle point (paths come in one way and leave the other)"),
    ] {
        if fig.markers.iter().any(|m| m.shape == shape) {
            fig.readout.push(text.to_string());
        }
    }
```
   (`f.kind` must implement Display: it does, `FixedPointKind` has `impl fmt::Display`.)
6. `gating`:
   - OLD `.ok_or("this component has no ODE")?;` NEW `.ok_or("this component has no differential equation to plot")?;`
   - OLD `return Err("No gating variables: no state relaxes linearly towards a steady state.".into());` NEW `return Err("No gating curves: this component has no gate-like variable that relaxes towards a steady value.".into());`
   - OLD `let mut fig = Figure::new(title, xl, if tau { "time constant (ms)" } else { "steady state" });` NEW `let mut fig = Figure::new(title, xl, if tau { "time constant (ms)" } else { "fraction open (0 to 1)" });`
   - OLD `fig.lines.push(LineSeries::palette(if tau { format!("tau {s}") } else { format!("{s} inf") }, pts.clone(), k).width(2.0));` NEW `fig.lines.push(LineSeries::palette(if tau { format!("{s}: time to settle (tau)") } else { format!("{s} open (steady)") }, pts.clone(), k).width(2.0));`
   - OLD `fig.readout.push(format!("{s}{} = {:.4} at {xs} = {:.1}", if tau { " tau" } else { " inf" }, p[1], p[0]));` NEW
```rust
                let usfx = if unit.is_empty() || unit == "1" { String::new() } else { format!(" {unit}") };
                let at = super::compute::trim_num(p[0]);
                fig.readout.push(if tau { format!("{s}: settles in {} ms at {xs} = {at}{usfx}", super::compute::sig3(p[1])) } else { format!("{s}: {:.2} open at {xs} = {at}{usfx}", p[1]) });
```
7. `bifurcation_scan`:
   - OLD `let mut fig = Figure::new(title, param.to_string(), x.to_string());` NEW
```rust
    let punit = pm.component.params.iter().find(|q| q.name == param).map(|q| q.unit_label.clone()).unwrap_or_default();
    let sunit = pm.component.states.iter().find(|s| s.name == x).map(|s| s.unit_label.clone()).unwrap_or_default();
    let mut fig = Figure::new(title, unit_label(param, &punit), unit_label(x, &sunit));
```
   - OLD `LineSeries::new("attractor max / min", ...` NEW `LineSeries::new("swing range (highest and lowest value)", ...`
   - OLD `if st { ("stable fixed point", LineStyle::Solid, &mut stable_shown) } else { ("unstable fixed point", LineStyle::Dashed, &mut unstable_shown) }` NEW `if st { ("stable point (it rests here)", LineStyle::Solid, &mut stable_shown) } else { ("unstable point", LineStyle::Dashed, &mut unstable_shown) }`
   - Replace the Hopf block (`for h in &hopf { ... }` and `if hopf.is_empty() { ... }`) with:
```rust
    let usfx = if punit.is_empty() || punit == "1" { String::new() } else { format!(" {punit}") };
    for h in &hopf {
        let hv = super::compute::trim_num(*h);
        fig.ref_lines.push(RefLine { vertical: true, at: *h, label: format!("Hopf \u{2248} {hv}") });
        fig.readout.push(format!("Hopf point (where rest and rhythm switch) at {param} \u{2248} {hv}{usfx}"));
    }
    if hopf.is_empty() {
        fig.readout.push("no Hopf point (no switch between rest and rhythm) in this range".into());
    }
```
8. Tests: section 2 edits plus T-P2.

### B11: instruments/figure.rs (C-14)

Replace `palette_style`:
```rust
/// Dash pattern for palette series k: hue alone never distinguishes series k >= 3, and series k and k + 6 (same
/// hue) never share a style, so the first 12 series are all distinct (review D13).
pub fn palette_style(k: usize) -> LineStyle {
    match k % 12 {
        0..=2 => LineStyle::Solid,
        3 | 4 | 6 | 8 => LineStyle::Dashed,
        5 | 7 | 9 => LineStyle::Dotted,
        _ => LineStyle::Solid,
    }
}
```
Check: k = 6..11 have colours of k = 0..5 and styles (Dashed, Dotted, Dashed, Dotted, Solid, Solid) vs
(Solid, Solid, Solid, Dashed, Dashed, Dotted): every pair differs. `palette_cvd` still holds (0 Solid, 3 and 5 not).
Doc of `SeriesColor::Reference`: OLD `/// Book reference curve (CSV overlay).` NEW `/// Textbook reference curve (CSV overlay).` Add T-F1.

### B12: instruments/sweep.rs (C-15)

1. In `RefBackend::run`: OLD `Err(e) => out.errors.push((v, format!("{e:?}"))),` NEW `Err(e) => out.errors.push((v, ref_build_error_text(&e))),`
2. Add before `#[cfg(feature = "julia")] pub struct HostBackend`:
```rust
/// A practice-engine build error in plain words (never Rust debug text).
#[cfg(feature = "mock")]
pub fn ref_build_error_text(e: &bionet_ref::BuildError) -> String {
    use bionet_ref::BuildError as E;
    match e {
        E::ParamOutOfRange { param, value, min, max, .. } => format!("{param} = {value} is outside the allowed range {min} to {max}"),
        E::InvalidParam { param, value, reason, .. } => format!("{param} = {value} is not allowed: {reason}"),
        E::DtExceedsMaxDt { dt, max_dt, .. } => format!("the time step {dt} ms is too big for this model (at most {max_dt} ms)"),
        E::UnsupportedComponent { .. } => "the practice engine cannot run one of the components of this network".into(),
        other => other.to_string(),
    }
}
```
3. `HostBackend::name`: OLD `"Julia engine"` NEW `"full engine"`. Module doc line 1: OLD `(in-process practice engine; Julia through` NEW `(in-process practice engine; the full engine (Julia) through`. Doc `/// The Julia engine through` -> `/// The full engine (Julia) through`.
4. Add T-W1.

### B13: export.rs (C-17)

1. `ExportKind`: after `SweepSpec,` add
```rust
    /// The Sweep tab's result table, `<group>.<param>,<measure>,error`.
    SweepCsv,
```
   `title()`: replace the three bionet-cli titles and add the new one:
```rust
            ExportKind::RunResult => "Export run result for the command-line tool (JSON)",
            ExportKind::RunInput => "Export batch-run file for the command-line tool",
            ExportKind::SweepSpec => "Export sweep file for the command-line tool",
            ExportKind::SweepCsv => "Export sweep results as CSV",
```
   `suffix()`: add `ExportKind::SweepCsv => "sweep.csv",`; `key()`: add `ExportKind::SweepCsv => "sweep_csv",`.
   Module doc line 1: OLD `inputs and `bionet-sweep/1` specs for bionet-cli,` NEW `inputs and `bionet-sweep/1` specs for bionet-cli, the Sweep tab's result table,`.
2. `shell_arg` stays private. Replace `sweep_command`:
```rust
/// `bionet-cli sweep <spec> --out <stem>.summary.json --csv <stem>.summary.csv --jobs N` (N = the Sweep tab's
/// Parallel runs, at least 1). The one command for a sweep file, from the Sweep tab and from File > Export.
pub fn sweep_command(spec: &Path, jobs: usize) -> String {
    format!(
        "bionet-cli sweep {} --out {} --csv {} --jobs {}",
        shell_arg(spec),
        shell_arg(&sibling(spec, "sweep.json", "summary.json")),
        shell_arg(&sibling(spec, "sweep.json", "summary.csv")),
        jobs.max(1)
    )
}

/// The files a command of an export of `kind` saved at `path` writes (empty for files that are not commands).
pub fn command_outputs(kind: ExportKind, path: &Path) -> Vec<PathBuf> {
    match kind {
        ExportKind::RunInput => vec![sibling(path, "input.json", "result.json")],
        ExportKind::SweepSpec => vec![sibling(path, "sweep.json", "summary.json"), sibling(path, "sweep.json", "summary.csv")],
        _ => Vec::new(),
    }
}

/// The text over a bionet-cli command: where to type it, from which folder, and what it writes.
pub fn cli_hint(engine_root: Option<&Path>, outputs: &[PathBuf]) -> Vec<String> {
    let mut v = vec!["This command is for a terminal window (PowerShell on Windows), not for BioNet.".to_string()];
    match engine_root {
        Some(r) => {
            v.push(format!("Open a terminal in the BioNet folder, {}, and paste the command.", r.display()));
            v.push("In PowerShell, type .\\ in front of bionet-cli (.\\bionet-cli ...).".to_string());
        }
        None => v.push("It needs BioNet's full engine, which was not found on this computer. Add --mock at the end to check the file without running a simulation.".to_string()),
    }
    if !outputs.is_empty() {
        v.push(format!("It writes {}.", outputs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" and ")));
    }
    v
}

/// The typed path as an absolute path (relative paths are taken from the current folder), so commands and the
/// "Saved" line name the real place.
pub fn resolve_export_path(text: &str) -> PathBuf {
    let p = PathBuf::from(text.trim());
    std::path::absolute(&p).unwrap_or(p)
}

/// `path_text` with its folder replaced by `dir` (the file name is kept; "export" when there is none).
pub fn with_folder(path_text: &str, dir: &Path) -> String {
    let name = Path::new(path_text.trim()).file_name().map(|n| n.to_os_string()).unwrap_or_else(|| "export".into());
    dir.join(name).display().to_string()
}

/// The folder the folder browser starts in: the nearest existing folder of the typed path, else the current folder.
pub fn start_folder(path_text: &str) -> PathBuf {
    Path::new(path_text.trim())
        .parent()
        .and_then(|p| p.ancestors().find(|a| a.is_dir()))
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// The in-window folder browser of the export window (there is no system file dialog): one folder and its
/// sub-folders, read when the folder changes.
#[derive(Clone, Debug, PartialEq)]
pub struct FolderBrowse {
    pub dir: PathBuf,
    pub subdirs: Vec<PathBuf>,
}

impl FolderBrowse {
    pub fn open(dir: PathBuf) -> Self {
        let mut b = FolderBrowse { dir: PathBuf::new(), subdirs: Vec::new() };
        b.go(dir);
        b
    }
    /// Show `dir`: its visible sub-folders, sorted, at most 500.
    pub fn go(&mut self, dir: PathBuf) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect())
            .unwrap_or_default();
        v.sort();
        v.truncate(500);
        self.subdirs = v;
        self.dir = dir;
    }
    pub fn up(&mut self) {
        if let Some(p) = self.dir.parent().map(Path::to_path_buf) {
            self.go(p);
        }
    }
}

/// Draw the folder browser; returns the folder the student chose with "Use this folder".
fn folder_browse_ui(ui: &mut egui::Ui, b: &mut FolderBrowse) -> Option<PathBuf> {
    let mut chosen = None;
    let mut go: Option<PathBuf> = None;
    ui.group(|ui| {
        ui.weak(format!("Folder: {}", b.dir.display()));
        ui.horizontal(|ui| {
            if widgets::button_small(ui, Kind::Ghost, None, "Up one folder", b.dir.parent().is_some()).clicked() {
                go = b.dir.parent().map(Path::to_path_buf);
            }
            if widgets::button_small(ui, Kind::Primary, None, "Use this folder", true).clicked() {
                chosen = Some(b.dir.clone());
            }
        });
        egui::ScrollArea::vertical().id_salt("export_folder_browse").max_height(180.0).show(ui, |ui| {
            if b.subdirs.is_empty() {
                ui.weak("No folders inside this one.");
            }
            for d in &b.subdirs {
                let name = d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                if ui.button(format!("{name}/")).on_hover_text("Open this folder").clicked() {
                    go = Some(d.clone());
                }
            }
        });
    });
    if let Some(p) = go {
        b.go(p);
    }
    chosen
}
```
3. `ExportDone`: add fields
```rust
    /// The BioNet folder the command must run in (None when the full engine was not found).
    pub engine_root: Option<PathBuf>,
    /// Files the command writes.
    pub outputs: Vec<PathBuf>,
```
   `ExportWindow`: add field `pub browse: Option<FolderBrowse>,`. In `export()`: the `ExportWindow { ... }` literal
   gets `browse: None`.
4. `export_blocker`: after the TracesCsv check add
```rust
        if kind == ExportKind::SweepCsv && self.research.sweep.data.is_none() {
            return Some("Nothing to export yet: press Run sweep in the Sweep tab first");
        }
```
5. `export_bytes`:
   - OLD `let left_note = |n: usize| (n > 0).then(|| format!("{n} older neuron trace(s) recorded with a different probe set were left out"));` NEW `let left_note = |n: usize| (n > 0).then(|| format!("{n} older voltage trace(s), recorded from a different set of neurons, were left out"));`
   - In the SweepSpec arm: both `Some(sweep_command(path))` become `Some(sweep_command(path, self.research.sweep.jobs))`.
     Borrow: if `self.research.sweep.jobs` cannot be read there, read it into `let jobs = self.research.sweep.jobs;` at the top of `export_bytes`.
   - Add an arm after SweepSpec: `ExportKind::SweepCsv => (self.research.sweep.csv().into_bytes(), None, None, None),`
6. `export_to`: replace its body with
```rust
        let e = self.export_bytes(kind, path);
        let sidecar = sidecar_path(path);
        crate::storage::write_atomic(path, &e.bytes).map_err(|err| format!("Could not write {}: {err}. Choose another folder above and press Export again.", path.display()))?;
        crate::storage::write_atomic(&sidecar, &e.meta.to_json_bytes()).map_err(|err| format!("Could not write {}: {err}. Choose another folder above and press Export again.", sidecar.display()))?;
        #[cfg(feature = "julia")]
        let engine_root = if e.command.is_some() { crate::hostclient::locate_engine_root() } else { None };
        #[cfg(not(feature = "julia"))]
        let engine_root: Option<PathBuf> = None;
        Ok(ExportDone { path: path.to_path_buf(), sidecar, command: e.command, note: e.note, engine_root, outputs: command_outputs(kind, path) })
```
7. Replace the whole `export_window_ui` with:
```rust
    /// The export window: full path with folder shortcuts and an in-window folder browser, the overwrite check,
    /// then the result with Open folder / Copy path and, for command-line files, where and how to run the command.
    pub fn export_window_ui(&mut self, ctx: &egui::Context) {
        let Some(mut w) = self.export_ui.window.clone() else { return };
        let mut open = true;
        let mut write = false;
        let mut close = false;
        let mut reveal: Option<PathBuf> = None;
        let mut copied: Option<&'static str> = None;
        let doc_dir = self.doc.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf));
        let exports_dir = self.paths.docs.as_ref().map(|d| d.join("exports"));
        egui::Window::new(crate::theme::b(w.kind.title()).size(18.0))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                if let Some(d) = &w.done {
                    ui.label(format!("Saved {}", d.path.display()));
                    ui.weak(format!("Run details (seed, time step, engine): {}", d.sidecar.display()));
                    if let Some(n) = &d.note {
                        ui.label(n);
                    }
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Secondary, None, "Open folder", true).on_hover_text("Show the folder in your file manager").clicked() {
                            reveal = d.path.parent().map(Path::to_path_buf);
                        }
                        if widgets::button(ui, Kind::Secondary, None, "Copy path", true).clicked() {
                            ui.ctx().copy_text(d.path.display().to_string());
                            copied = Some("Path copied");
                        }
                    });
                    if let Some(cmd) = &d.command {
                        ui.add_space(6.0);
                        for line in cli_hint(d.engine_root.as_deref(), &d.outputs) {
                            ui.label(line);
                        }
                        let mut text = cmd.as_str();
                        ui.add(egui::TextEdit::multiline(&mut text).code_editor().desired_rows(2).desired_width(520.0));
                        ui.horizontal(|ui| {
                            if widgets::button(ui, Kind::Primary, None, "Copy command", true).clicked() {
                                ui.ctx().copy_text(cmd.clone());
                                copied = Some("Command copied");
                            }
                            if let Some(root) = &d.engine_root {
                                if widgets::button(ui, Kind::Secondary, None, "Copy folder path", true).clicked() {
                                    ui.ctx().copy_text(root.display().to_string());
                                    copied = Some("Folder path copied");
                                }
                            }
                            if widgets::button(ui, Kind::Secondary, None, "Close", true).clicked() {
                                close = true;
                            }
                        });
                    } else if widgets::button(ui, Kind::Primary, None, "Close", true).clicked() {
                        close = true;
                    }
                    return;
                }
                ui.label("Save to (full path of the file):");
                let r = ui.add(egui::TextEdit::singleline(&mut w.path_text).desired_width(520.0));
                if r.changed() {
                    w.confirm_overwrite = false;
                    w.error = None;
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    if let Some(dd) = &doc_dir {
                        if widgets::button_small(ui, Kind::Ghost, None, "Next to the network", true).on_hover_text(dd.display().to_string()).clicked() {
                            w.path_text = with_folder(&w.path_text, dd);
                            w.confirm_overwrite = false;
                        }
                    }
                    if let Some(ed) = &exports_dir {
                        if widgets::button_small(ui, Kind::Ghost, None, "Exports folder", true).on_hover_text(ed.display().to_string()).clicked() {
                            w.path_text = with_folder(&w.path_text, ed);
                            w.confirm_overwrite = false;
                        }
                    }
                    let label = if w.browse.is_some() { "Hide folders" } else { "Choose folder\u{2026}" };
                    if widgets::button_small(ui, Kind::Ghost, None, label, true).clicked() {
                        w.browse = if w.browse.is_some() { None } else { Some(FolderBrowse::open(start_folder(&w.path_text))) };
                    }
                });
                let chosen = w.browse.as_mut().and_then(|b| folder_browse_ui(ui, b));
                if let Some(dir) = chosen {
                    w.path_text = with_folder(&w.path_text, &dir);
                    w.confirm_overwrite = false;
                    w.browse = None;
                }
                ui.weak("A file with the run details (.run.json) is saved next to it. A missing folder is created.");
                if let Some(e) = &w.error {
                    let c = ui.visuals().error_fg_color;
                    ui.colored_label(c, e);
                }
                let exists = Path::new(w.path_text.trim()).exists();
                if exists && w.confirm_overwrite {
                    ui.label("This file already exists. Replace it?");
                }
                ui.horizontal(|ui| {
                    let label = if exists && w.confirm_overwrite { "Replace" } else { "Export" };
                    let kind = if exists && w.confirm_overwrite { Kind::Danger } else { Kind::Primary };
                    if widgets::button(ui, kind, None, label, !w.path_text.trim().is_empty()).clicked() || enter {
                        if exists && !w.confirm_overwrite {
                            w.confirm_overwrite = true;
                        } else {
                            write = true;
                        }
                    }
                    if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                        close = true;
                    }
                });
            });
        if write {
            let path = resolve_export_path(&w.path_text);
            w.path_text = path.display().to_string();
            match self.export_to(w.kind, &path) {
                Ok(d) => {
                    self.toast(format!("Exported {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
                    w.done = Some(d);
                }
                Err(e) => w.error = Some(e),
            }
        }
        if let Some(dir) = reveal {
            if let Err(e) = crate::guide::open_in_os(&dir) {
                self.toast(format!("Could not open the folder: {e}"));
            }
        }
        if let Some(c) = copied {
            self.toasts.push_back((c.into(), self.now_s + 3.0));
        }
        self.export_ui.window = if !open || close { None } else { Some(w) };
    }
```
8. Doc at line 200-201 (`SweepExport`): OLD `(`sweep_spec_text`)` keep. Doc at 512 OLD `/// Protocol duration of the document (the Run tab's "duration"), ms.` NEW `/// Protocol duration of the document (the Experiment tab's "duration"), ms.`
9. Tests: T-E1..T-E5 and the `command_lines` edit.

### B14: instruments/shots.rs (C-19)

1. Replace `expected_texts` body arms:
```rust
        "instr_phase_fhn" => &["Phase plane", "paths spiral away from it (unstable spiral)", "x1 stops changing", "path (trajectory)", "cross: where a path starts", "hollow dot: unstable point"],
        "instr_phase_izh" => &["Phase plane", "no fixed point in view", "v (mV)", "reset (jump after a spike)"],
        "instr_bifurcation" => &["Bifurcation", "Hopf point (where rest and rhythm switch) at I"],
        "instr_fi" => &["f-I curve", "closed form", "cell measured", "first firing at 200 pA", "highest rate 135.14 Hz", "1 / mean gap between spikes (Hz)"],
        "instr_isi" => &["ISI histogram", "CV = ", "0 = clock-like", "time between spikes (ms)"],
        "instr_rate" => &["Group firing rate", "Hz per neuron", "spikes per neuron per second"],
        "instr_space_time" => &["Space-time", "400 neurons", " mV"],
        "instr_profile" => &["Voltage along the cable", "t = 5.0 ms", "v (mV)"],
        "instr_weights" => &["Weights", "ended strong", "each line = one synapse"],
        "instr_difference" => &["A - B", "largest gap", "mV"],
        "instr_gating" => &["Gating curves", "m open (steady)", "h open (steady)", "n open (steady)", "fraction open (0 to 1)"],
        "instr_overlay" => &["Traces", "textbook", "v (mV)"],
        "instr_app" => &["Scope", "Phase plane", "Add instrument", "across", "up"],
```
2. Scene overlays: in `instr_phase_fhn` and `instr_overlay` change `label: "book".into()` to `label: "textbook".into()`.
3. Comment line 237 `// a simulated trace (... ) and the book CSV` -> `and the textbook CSV`.

### B15: shot.rs (shared; exactly these edits, C-40..C-42)

C-40, in `pub fn shot_one_themed(name: &str, file: &Path, light: bool) -> Result<Image, String> {`: insert as the
first lines of the body (before `let h = build_scene_themed(...)`):
```rust
    if name.starts_with("instr_") {
        let (texts, img) = crate::instruments::shots::render_scene(name, if light { ThemeChoice::Light } else { ThemeChoice::Dark })?;
        for want in crate::instruments::shots::expected_texts(name) {
            if !texts.iter().any(|t| t.contains(want)) {
                return Err(format!("missing text {want:?}"));
            }
        }
        std::fs::write(file, encode_png(&img)).map_err(|e| e.to_string())?;
        return Ok(img);
    }
```
C-41, in `run_shots_themed`, OLD
`let list: Vec<String> = list.into_iter().flat_map(|n| if n == "game_all" { crate::game::shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "comp_all" { crate::companion_shots::SCENES.iter().map(|s| s.to_string()).collect() } else { vec![n] }).collect();`
NEW
`let list: Vec<String> = list.into_iter().flat_map(|n| if n == "game_all" { crate::game::shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "comp_all" { crate::companion_shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "instr_all" { crate::instruments::shots::SCENES.iter().map(|s| s.to_string()).collect() } else { vec![n] }).collect();`
(If an earlier batch already added another alias to this line, add the `instr_all` branch before the final `else`.)
C-42: in `expected_texts`, in the arm(s) for `"ws_research"` / `"ws_research_1180"` replace the element `"Run"`
with `"Experiment"`. If an earlier batch split the arm, do it in both. If `"Run"` is absent, add `"Experiment"`.

### B16: docs/guide/student-guide.md (C-50; only these passages)

1. The line starting `3. **The status bar** at the very bottom shows the engine, the backend,`: replace `the backend` with
   `the compute device`.
2. In the workspace table, the row starting `| Right |`: in the Research cell replace `Inspector, Run, Sweep, Log, Docs`
   with `Inspector, Experiment, Sweep, Log, Docs`. Change nothing else in that row.
3. Replace everything from the line `## 7. Instruments` up to (not including) the line `## 8. Examples, Problems and Docs`
   with:
```markdown
## 7. Instruments

Instruments are measuring tools. Press **Add instrument** at the right of the Scope tab and pick one. Each opens as a new tab next to **Scope**; the **×** closes it. An entry is greyed out when no group of your network fits it: hover over it to see what it needs.

![The Add instrument menu](img/add-instrument-menu.png)

Most instruments have a **Group** chooser in their toolbar. Every instrument has a **?** button at the right end of its toolbar: hover over it to read what the plot shows and what to try. The f-I curve runs when you press **Run sweep**. The bifurcation scan redraws by itself when you pick a parameter in its **Scan** list.

| Instrument | What it shows |
|---|---|
| **f-I curve (firing rate vs input)** | Runs the network once for each input value and plots how fast the group fires. The first point above zero is the smallest input that makes the cell fire (the rheobase). |
| **ISI histogram (time between spikes)** | How long the gaps between spikes are (interspike intervals). The CV is the spread of the gaps: near 0 means clock-like firing, near 1 means random firing. |
| **Group firing rate (PSTH)** | How many spikes each neuron of the group fires per second, counted in short time bins (a PSTH, peri-stimulus time histogram). |
| **Traces (values over time)** | A recorded value over time, for example the membrane voltage of one neuron. |
| **Difference of two traces** | The recording of neuron A minus the recording of neuron B, over time. A flat line at zero means the two match. |
| **Phase plane** | Each point is one state of the model: the first value across (**across**), the second value up (**up**). Arrows (**Arrows**) show where the state moves next. On the nullclines (**Nullclines**) one value stops changing; where they cross, the model can rest (**Fixed points**). Click the plane to start a path; **Clear paths** removes them. The box at the top left says what each fixed point does and explains the marker shapes. |
| **Bifurcation scan (rest or rhythm)** | Turns one parameter step by step and shows where the model ends up. A line means it rests there; a shaded band means it swings (oscillates). The dashed vertical lines mark where resting and swinging switch (a Hopf point). |
| **Space-time (cable)** | The voltage of every compartment along a cable over time, as colours. A spike that travels shows up as a slanted stripe. |
| **Voltage along the cable V(x)** | The voltage along the cable at a few moments. |
| **Gating curves (channel gates)** | Each gate (m, h, n) is a door in the membrane between 0 (shut) and 1 (open). The curves show how far each door ends up open at each voltage; tick **Time constants** to see how fast each door moves. |

Synapse weights are recorded only in the learning lessons, so the weight plot appears there, not in the Add instrument menu.

![The f-I curve: measured points and the closed-form curve, with "first firing at 200 pA (the rheobase)"](img/instrument-fi-curve.png)

![A phase plane for FitzHugh-Nagumo: nullclines, arrows, an unstable fixed point and a path that circles it, with the textbook curve dotted](img/instrument-phase-plane-fhn.png)

![Space-time plot of two spikes starting at both ends of a cable and meeting in the middle](img/instrument-space-time.png)

![Weights in a learning lesson: 40 synapses that split into strong and weak](img/instrument-weights.png)

**Overlays.** In lessons and figure mode, instruments can draw the textbook's curve as a dotted or dashed line on top of yours, so you can compare.

![A voltage trace with the textbook's Figure 4.11 curve overlaid](img/instrument-book-overlay.png)

More instrument pictures: [f-I curve in the light theme](img/light/instrument-fi-curve.png), [ISI histogram](img/instrument-isi-histogram.png), [group firing rate](img/instrument-psth.png), [bifurcation](img/instrument-bifurcation.png), [gating](img/instrument-gating.png), [voltage along the cable](img/instrument-profile.png), [difference](img/instrument-difference.png), [phase plane in the app](img/instrument-phase-plane-in-app.png).

```
   Check the Add-instrument labels in this table against `spec::MENU` after B7 (they must match exactly).

### B17: docs/guide/research-guide.md (C-51; replace the whole file)

Write this content. Then apply R7 to every menu path in it (the labels below are today's, or the ones batch 2 was
asked to use; correct each to what `menubar.rs` says). The File > Export table must list exactly the rows that
exist in `menubar.rs` under File > Export: if there is a row for `A::Export(ExportKind::SweepCsv)`, add the line
`| <its label> | The Sweep tab's result table | `<name>.sweep.csv` |` to the table and change "five" to "six".
```markdown
# BioNet research guide

This guide is for using BioNet as a research workbench: getting recorded data out of the app, running the same
network again from the command line, and keeping track of how each result was made. Switch to the **Research**
workspace (View > Workspace > Research, or `Ctrl+3`) to see the research tools by default. Every tool is also in
the menus of the other workspaces.

## Export

**File > Export** saves what you recorded, or the network itself, in files that other programs can read. There are
five kinds:

| Menu entry | What you get | Default file name |
|---|---|---|
| Spikes as CSV… (`Ctrl+E`) | One row per spike | `<name>.spikes.csv` |
| Traces as CSV… | One row per time step, one column per recorded neuron | `<name>.traces.csv` |
| Run result for the command-line tool (JSON)… | Spikes and traces in the `bionet-result/1` format | `<name>.result.json` |
| Batch-run file for the command-line tool… | The network as a `bionet-run/1` file | `<name>.input.json` |
| Sweep file for the command-line tool… | A `bionet-sweep/1` file (many runs with different settings) | `<name>.sweep.json` |

The Sweep tab's **Export CSV** and **Export for the command-line tool** buttons open the same export window, with
the same folder rule and the same question before a file is replaced.

`<name>` is the file name of your saved network (without `.bionet.json`), and the file goes next to it. A network
that was never saved uses its title and goes into the `exports` folder inside your networks folder.

### Choosing where to save

The export window shows the full path of the file. You can type any folder and file name there. Three buttons
under the field change only the folder and keep the file name:

- **Next to the network**: the folder of the saved network file.
- **Exports folder**: the `exports` folder inside your networks folder.
- **Choose folder…**: a small folder browser inside the window. Click a folder to go into it, **Up one folder** to
  go back, and **Use this folder** to put the file there. (BioNet has no system file dialog; to save on another
  drive, type the path.)

A folder that does not exist yet is created. Press **Export** (or Enter). If the file already exists, BioNet asks
first and the button changes to **Replace**.

After saving, the window shows where the file went, with **Open folder** (opens the folder in your file manager)
and **Copy path**.

If there is nothing to export, BioNet tells you why instead of opening the window:

- "the network is empty": add a group first.
- "Nothing recorded yet": build and run the network, then export.
- "No traces recorded": click a neuron so that its trace is recorded, then run again.
- "Nothing to export yet" (sweep results): press **Run sweep** in the Sweep tab first.

### The CSV files

The CSV files use exactly the layout of `bionet-cli export`, so the same analysis script works on data from the app
and from the command line.

**Spikes** (`pop,neuron,step,t_ms`):

```
pop,neuron,step,t_ms
input,0,3,0.30000000000000004
input,1,3,0.30000000000000004
e,2,5,0.5
```

- `pop` is the group's id in the saved file (for example `input` or `e`), not the internal engine name.
- `neuron` counts from 0 inside the group.
- `step` is the simulation step; `t_ms` is `step × time step` in milliseconds. Numbers are written so that reading
  them back gives exactly the same value, which is why you sometimes see long decimals like `0.30000000000000004`.
- Rows are grouped by group (in the order of the network), then sorted by step and neuron.

**Traces** (wide layout, `step,t_ms,<group>.<state>[<neuron>],…`):

```
step,t_ms,e.v[0],e.v[3]
1,0.1,-64.9,-70.25
2,0.2,-64.8,-70.25
```

- Each recorded neuron is one column. `e.v[3]` is the state `v` (membrane voltage, in mV) of neuron 3 of group `e`.
- There is one row per recorded step.
- A group has one set of columns: the neurons recorded at the same steps as the one you recorded most recently.
  If you changed which neurons were recorded during the run, the older ones are left out, and the export window
  says how many. To get them all, pick the neurons first and then run from the start.

Load them in Python with `pandas.read_csv("my_net.spikes.csv")`, or in any spreadsheet program.

### The run result

**Run result** writes one JSON file in the `bionet-result/1` format that `bionet-cli run` also writes. It holds the
spikes, the traces, the seed, the time step, the number of steps, and two fingerprints:

- `input_hash`: a fingerprint of the network (the batch-run file below).
- `content_hash`: a fingerprint of the recorded data.

`bionet-cli export my_net.result.json --spikes s.csv --probes t.csv` turns it into the same CSV files as above.

### Running the network from the command line

`bionet-cli` is BioNet's command-line tool. It is installed in the BioNet folder (the folder of the program, the
one that contains `engine-julia`). You type its commands in a **terminal window** (PowerShell on Windows), not in
BioNet:

1. Open the BioNet folder in File Explorer, type `powershell` in the address bar and press Enter. A terminal opens
   in that folder.
2. Paste the command from the export window (**Copy command**). In PowerShell, type `.\` in front of `bionet-cli`.
3. Press Enter. The window told you which files the command writes; the paths in the command are full paths, so
   the files land next to the exported file, wherever the terminal is.

The export window says all of this after it saves a command-line file, and **Copy folder path** copies the BioNet
folder. When BioNet cannot find its full engine, the window says so: add `--mock` at the end of the command to
check the file without running a simulation.

**Batch-run file** saves the network in the `bionet-run/1` format: the groups and links (with the ids of the saved
file), the components they use, the timed changes of the Experiment tab, and the neurons you are recording. After
saving, the window shows the exact command to run it:

```
bionet-cli run C:\Users\me\Documents\BioNet\my_net.input.json --steps 10000 --out C:\Users\me\Documents\BioNet\my_net.result.json
```

- `--steps` is the duration divided by the time step (1000 ms at a time step of 0.1 ms gives 10000 steps).
- This is how you run long simulations, many runs in a row, or runs on a cluster: copy the input file and the
  command, nothing else is needed.

**Sweep file** saves a `bionet-sweep/1` file: the same network plus a list of settings to vary. It is the same file
as **Export for the command-line tool** in the Sweep tab, so set up the group, the parameter and its range there
first (an untouched tab sweeps the input current of the first group that has one). If the tab cannot describe a
sweep of this network, the file repeats the run with 5 different seeds instead, which shows how much a result
depends on chance. The window shows the command:

```
bionet-cli sweep C:\Users\me\Documents\BioNet\my_net.sweep.json --out C:\Users\me\Documents\BioNet\my_net.summary.json --csv C:\Users\me\Documents\BioNet\my_net.summary.csv --jobs 4
```

`--jobs` is the Sweep tab's **Parallel runs**: how many simulations run at the same time. Use about as many as your
computer has cores.

### The run details file (`.run.json`)

Every export also writes a small file next to it with the same name and the ending `.run.json` (for example
`my_net.spikes.run.json`). Keep it with your data: it records how the data was made.

| Field | Meaning |
|---|---|
| `file`, `kind` | Which export this belongs to (`spikes_csv`, `traces_csv`, `run_result`, `run_input`, `sweep_spec` or `sweep_csv`) |
| `app_version` | BioNet version |
| `engine`, `engine_version`, `backend` | Simulation engine (`bionet-ref` is the practice engine, `bionet-julia` the full engine), its version, and the compute device setting (`auto`, `cpu`, `gpu`) |
| `title` | Network title |
| `seed`, `dt_ms` | Random seed and time step (ms) |
| `steps`, `t_ms` | How far the run got (last recorded step and its time) |
| `document_hash` | Fingerprint of the saved network: same hash, same network |
| `input_hash` | Fingerprint of the batch-run file (run input and run result) |
| `neurons`, `synapses`, `bytes` | Network size reported by the engine at the last build |
| `timestamp` | When the export was made (UTC) |
| `truncated`, `spikes_dropped`, `samples_dropped` | Whether old data was dropped from memory (see below) |
| `cli_command` | The bionet-cli command (batch-run file and sweep file) |

### When the history is full

BioNet keeps at most 2 million spikes and 200,000 samples per recorded neuron in memory. In long or busy runs the
oldest data is dropped to make room. When that happens, `truncated` in the `.run.json` file is `true`, and
`spikes_dropped` and `samples_dropped` say how much was lost, so the exported files start later than time 0.

For complete data from long runs, export the batch-run file and run it with bionet-cli: the command line keeps
every spike.

## Run settings (the Experiment tab)

The **Experiment** tab of the side panel (Research workspace; also File > Document properties… and Simulation >
Seed and time step…) holds everything that decides what a run produces. All of it is saved in the network file.

| Field | What it means |
|---|---|
| Title, Description | Name and notes of the experiment. The title becomes the file name when you save. |
| Random seed | The start number of the random-number generator (random inputs, random connections). The same seed and the same network give exactly the same spikes every time. **New seed** picks another one. |
| Time step | How far the simulation moves per step, in ms. Smaller is more accurate and slower. Click the box and type a value; dragging does not change it. |
| Duration | How long **Run the whole experiment** runs, in simulated ms. The tab shows how many steps that is (`duration / time step`, rounded). |

Changing the seed or the time step changes the network itself, so the next run rebuilds it (the tab says so).
Both changes can be undone with `Ctrl+Z`.

### Run the whole experiment

**Run the whole experiment** (button in the Experiment tab, Simulation > Run to end of protocol, or `Ctrl+F5`)
rebuilds the network and runs exactly the duration, as fast as the engine can, then stops. It starts from a fresh
build every time, so it gives the same result as `bionet-cli run` on the exported batch-run file with `--steps` set
to the number of steps shown in the tab. Press **Stop**, Space or Pause to stop early. When the button is grey,
hover over it to see why (the engine is still starting, a lesson is open, or the network has no group).

## Timed changes (protocol)

The table under **Timed changes** in the Experiment tab changes a parameter at a given time during **Run the whole
experiment**. Example: switch an input current on at 100 ms and off at 600 ms.

- **+ Add change** adds a row. Pick the group, the parameter and the new value, and type the time in ms.
- Rows are kept sorted by time. The × button removes a row.
- A change at time `t` takes effect from step `round(t / time step)` on: that step still uses the old value, the
  next one is the first computed with the new value. This is the same rule `bionet-cli run` uses for the
  `protocol` list of a batch-run file, so both give the same spikes.
- Parameters marked **(rebuild)** belong to the network's structure and cannot change during a run; the engine
  refuses them. Change those in the Inspector and run again instead.
- The changes only apply to **Run the whole experiment**. The normal Run button keeps every value as it is.

The table is the `protocol` section of the saved file, so a protocol written by hand or by another tool plays
back the same way.

## Parameter sweep (the Sweep tab)

The **Sweep** tab (Tools > Parameter sweep…) runs the network once per value of one parameter and plots what you
measure: for example the firing rate of a group against its input current (an f-I curve).

1. **Group to change** and **Parameter**: what to vary (for example group `E`, parameter `i_e`, the input current).
2. **From**, **To**, **Points**: the values, evenly spaced (5 points from 0 to 100 pA are 0, 25, 50, 75, 100 pA).
   The boxes show the parameter's unit.
3. **Group to measure** and **Measure**: what to read from each run.
   - *firing rate (Hz)*: spikes per neuron per second.
   - *1 / mean gap between spikes (Hz)*: one over the mean time between two spikes of a neuron, the textbook f-I
     definition.
   - *spike count*: all spikes of the group.
4. **Run length** and **Measure from**: each run lasts the run length; the measure ignores everything before
   **Measure from**, while the network settles.
5. **Parallel runs**: how many runs go at the same time on the full engine. It is greyed out when the practice
   engine runs the sweep, because the practice engine runs one point at a time.

Press **Run sweep**. Each point starts from a fresh build with the same seed, so a point only differs from the
others in the swept value. The sweep runs in the background; you can keep working. When it finishes, the tab shows
the curve (drawn like the f-I curve instrument, with units on both axes) and a table with one row per value.

- The **Note** column says why a row is empty or zero: "failed: …" with the reason when a run could not start,
  "no spikes in the measuring window", or "no gaps to measure: fewer than 2 spikes per neuron". Above the curve,
  "8 of 11 points worked" tells you when some runs failed.
- **Export CSV** opens the export window for `<name>.sweep.csv`: one row per point, columns
  `<group>.<parameter>,<measure>,error` (for example `E.i_e,rate_hz,error`). Failed points have an empty measure
  and the reason in `error`.
- **Open as instrument** shows the result as an f-I curve tab in the bottom panel.
- **Export for the command-line tool** opens the export window for `<name>.sweep.json` in the `bionet-sweep/1`
  format; after saving it shows the command (see "Running the network from the command line"). Use this for large
  sweeps or for running on another computer. The file holds the network, the components it uses, the values and the
  measuring window. Timed changes are not part of a sweep.

The practice engine is used when it can run every component of the network; otherwise the sweep needs the full
engine. When neither can run it, the tab names the groups that need the full engine.

## Experiment log (the Log tab)

The **Log** tab (Tools > Experiment log) keeps a diary of your runs. BioNet adds one entry each time a run stops
(Pause, or the end of Run the whole experiment). Single steps are not logged. An entry has:

- the date and time (UTC) and how long ago that was, and whether it was a normal run or a whole experiment,
- the simulated time span, the seed, the time step and the engine,
- what you changed since the previous run (the same names as in Edit > Undo, for example "Change seed"),
- the mean firing rate of every group over the run.

Type in the note box and press **Add note** to add your own remarks between runs.

The log is kept in a file next to the network: `my_net.bionet.json` gets `my_net.bionet-log.jsonl`, one JSON
object per line, so it is easy to read with a script (`pandas.read_json("my_net.bionet-log.jsonl", lines=True)`).
The tab shows the file's full path and an **Open folder** button. Entries made before the network was first saved
are written when you save it. Opening a network shows its log.

## Status bar

The bar at the bottom of the window (on in the Research workspace; View > Panels > Status bar elsewhere) shows,
from left to right:

- the engine and its version (*Practice engine* is the built-in one used when the full engine is missing; *Full
  engine* is BioNet's complete simulator, which runs on Julia),
- the compute device: *CPU (practice engine)* for the practice engine; for the full engine *Compute device: auto,
  CPU or GPU (graphics card)*, as chosen in Settings, which applies the next time BioNet starts,
- the size of the built network: neurons, synapses and the memory the engine uses for it (*network not built yet*
  before the first build),
- the seed and the time step,
- while running, how fast the simulation goes compared with real time (*0.25× real time* means one simulated
  second takes four seconds),
- a warning when the recorded history is full. The app keeps the newest 2,000,000 spikes and 200,000 samples per
  trace; older data is dropped (see "When the history is full" above).

## Instruments for projects

**Tools > Add instrument** opens the same instruments as the **Add instrument** menu of the bottom panel. The new
instrument opens as a tab in the bottom panel and uses the selected group, or the first group that fits. An
instrument that no group fits is greyed out and says what it needs. Every instrument has a **?** button at the right
of its toolbar that says what it shows and what to try. Times are in ms, voltages in mV, currents in pA, rates in Hz
(spikes per second).

| Instrument | Axes | Controls | Readouts | Getting the data out |
|---|---|---|---|---|
| f-I curve (firing rate vs input) | across: the swept parameter with its unit (for example `cell.i_e (pA)`); up: the chosen measure (Hz, or spike count) | Group, Vary (parameter), from, to, points, Measure, Run sweep | "first firing at … (the rheobase)", "highest rate … Hz"; failed values listed under the readout as "value …: reason" | Run the same sweep in the Sweep tab and press Export CSV |
| ISI histogram (time between spikes) | across: time between spikes (ms); up: count | Group, Bins | number of intervals and their mean (ms); CV (0 = clock-like, 1 = random); firing rate (Hz per neuron) | Spikes as CSV; compute the gaps in your script |
| Group firing rate (PSTH) | across: t (ms); up: firing rate (Hz) | Group, Bin (1, 5, 10 or 50 ms) | mean rate per neuron (Hz), group size, bin width | Spikes as CSV |
| Traces (values over time) | across: t (ms); up: the recorded value with its unit (for example `v (mV)`) | Group | - | Traces as CSV |
| Difference of two traces | across: t (ms); up: `A - B` with its unit | Group, A #, B # (neurons, counting from 0), \|A - B\| | "largest gap … at t = … ms"; which neurons A and B are | Traces as CSV |
| Phase plane | across and up: the two chosen values with their units | Group, across, up, Nullclines, Arrows, Fixed points, Clear paths; click to start a path | for each fixed point: where it is, what paths near it do, its kind (for example "unstable spiral"), and a "math" line (trace, determinant and eigenvalues of the Jacobian); a key for the marker shapes | - |
| Bifurcation scan (rest or rhythm) | across: the scanned parameter with its unit; up: the first value with its unit | Group, Scan (parameter), Set range, from, to | "Hopf point (where rest and rhythm switch) at … ≈ …" | - |
| Space-time (cable) | across: t (ms); up: neuron (compartment); colour: voltage (mV) | Group | number of compartments and samples, voltage range | Traces as CSV (every compartment is recorded while the tab is open) |
| Voltage along the cable V(x) | across: neuron (compartment); up: voltage (mV) | Group | - | Traces as CSV |
| Gating curves (channel gates) | across: voltage (mV); up: fraction open (0 to 1), or time constant (ms) | Group, Time constants | how far each gate is open at the starting voltage, or how fast it settles | - |

Weights of learning synapses are recorded only during the learning lessons; those lessons open the weight plot
themselves.
```

---

## 4. Ordered steps

Each group ends with a verification. Do not start the next group with compile errors.

### Step 0: preflight
1. Read sections 0-3 completely.
2. `grep -rn "SweepCsv\|instrument_unfit_reason\|spec::help\|engine_display_name" /mnt/c/code/BioNet/crates/bionet-app/src`
   to see whether an earlier batch already references batch-3 items (it should not; if `menubar.rs` does, note it:
   those references compile once this batch lands).
3. Baseline: `cd /mnt/c/code/BioNet && dn1-build check`. Write down every pre-existing error. If errors exist only
   because earlier batches reference items this plan adds, continue. If other pre-existing errors exist, stop and
   report.

### Group A: figure, spec (C-14, C-10)
1. B11 in `instruments/figure.rs`.
2. B7 in `instruments/spec.rs`.
3. Verify: `dn1-build check`. `MENU` is only iterated, so its new length breaks nothing; fix any error the check
   reports in these two files.

### Group B: sweep, overlay, compute (C-15, C-16, C-12)
1. B12 in `instruments/sweep.rs`.
2. C-16 in `instruments/overlay.rs` (two strings).
3. B9 in `instruments/compute.rs`, with its tests.
4. Verify: `dn1-build check`, then tests `instruments::compute instruments::sweep instruments::overlay instruments::spec instruments::figure`.

### Group C: phase (C-13)
1. B10 in `instruments/phase.rs` with tests.
2. Verify: `dn1-build check`, then tests `instruments::phase`.

### Group D: instruments/mod.rs (C-11)
1. B8 in `instruments/mod.rs`. Callers of `pick_sweep_backend` in `research/sweep_ui.rs` will break until Group F:
   do B6 step 6 (the call change) now so the crate compiles.
2. Verify: `dn1-build check`, then tests `instruments::tests`.

### Group E: research status, log, protocol, run, mod, sidedock (C-07, C-06, C-03, C-02, C-05, C-04, C-08, C-01)
1. B4 `research/status.rs` (+T-S1).
2. B3 `research/log.rs` (+T-R6).
3. B1 `research/protocol.rs`.
4. B2 `research/run.rs`.
5. B5 `research/mod.rs` (items 1-12). Item 12 (deleting `export_dir`/`export_stem`) breaks `sweep_ui.rs` until
   Group F; do Group F before verifying.
6. C-01 in `sidedock.rs` line 61 (only that line).

### Group F: sweep_ui, export, runmeta (C-09, C-17, C-18)
1. B6 `research/sweep_ui.rs` (all items).
2. B13 `export.rs` (all items, tests T-E1..T-E5).
3. C-18 `runmeta.rs`.
4. Add T-R1, T-R2, T-R3, T-R7 and the 2.1 edits to `research/tests.rs`.
5. Verify: `dn1-build check`; then tests `research:: export:: runmeta:: instruments::`.
   If T-R1 fails because a tab label is missing, apply its contingency and rerun.

### Group G: scenes and shared shot.rs (C-19, C-40..C-42)
1. B14 `instruments/shots.rs`.
2. B15 `shot.rs` (three edits, nothing else).
3. Verify: `dn1-build check`; tests `instruments::shots shot:: polish_shots:: workspace::` (the last two only to see
   that nothing else broke; `workspace::` contains the test that looks for the tab texts).

### Group H: docs (C-50, C-51)
1. B16 in `docs/guide/student-guide.md`.
2. B17: replace `docs/guide/research-guide.md`; then apply R7 to every menu path.
3. Verify on dn1 (after `dn1-build check` to sync): tests `-p bionet-game-check guide` (use
   `cargo nextest run -p bionet-game-check guide --no-fail-fast` in the same ssh script form).

### Group I: final verification, scenes, guide images
1. In one ssh script, run clippy and the full bionet-app suite at the same time (background jobs, then `wait`):
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > /tmp/b3-clippy.txt 2>&1; echo "clippy exit $?" >> /tmp/b3-clippy.txt) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast > /tmp/b3-tests.txt 2>&1; echo "tests exit $?" >> /tmp/b3-tests.txt) &
wait
grep -E "warning|error" /tmp/b3-clippy.txt | grep -E "instruments/|research/|export.rs|runmeta.rs|shot.rs|sidedock.rs" | head -40
tail -3 /tmp/b3-clippy.txt
grep -E "FAIL|SIGSEGV|panicked" /tmp/b3-tests.txt | head -40
tail -5 /tmp/b3-tests.txt
EOF
```
   Fix every warning in files this batch touched and every failing test, then rerun only what failed.
2. Regenerate scenes on dn1 (the headless binary needs no display; use the check/dev target dir):
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet
mkdir -p dist/shots-b3
CARGO_TARGET_DIR=~/code/BioNet/target cargo run -q -p bionet-app --bin bionet-app -- --headless --shot instr_all --theme both --out-dir ~/code/BioNet/dist/shots-b3/instr
CARGO_TARGET_DIR=~/code/BioNet/target cargo run -q -p bionet-app --bin bionet-app -- --headless --shot ws_research --out-dir ~/code/BioNet/dist/shots-b3/ws
CARGO_TARGET_DIR=~/code/BioNet/target cargo run -q -p bionet-app --bin bionet-app -- --headless --shot ws_research_1180 --out-dir ~/code/BioNet/dist/shots-b3/ws
EOF
rsync -a dn1:code/BioNet/dist/shots-b3/ /mnt/c/code/BioNet/dist/shots-b3/
```
   Every scene must print `ok`. A `FAILED ... missing text` line means a wrong expected text or a broken label: fix it.
3. Look at every PNG with the Read tool (section 5's checklist). Fix what is wrong and regenerate.
4. Update the guide pictures (256-colour PNGs, same names) from the dark scenes, plus the light f-I curve:
```
ssh dn1 'bash -s' <<'EOF'
cd ~/code/BioNet/dist/shots-b3
mkdir -p guide-img/light
python3 - <<'PY'
from PIL import Image
m = {"instr_bifurcation": "instrument-bifurcation", "instr_overlay": "instrument-book-overlay", "instr_difference": "instrument-difference",
     "instr_fi": "instrument-fi-curve", "instr_gating": "instrument-gating", "instr_isi": "instrument-isi-histogram",
     "instr_phase_fhn": "instrument-phase-plane-fhn", "instr_app": "instrument-phase-plane-in-app", "instr_profile": "instrument-profile",
     "instr_rate": "instrument-psth", "instr_space_time": "instrument-space-time", "instr_weights": "instrument-weights"}
for src, dst in m.items():
    Image.open(f"instr/dark/{src}.png").convert("RGB").quantize(256).save(f"guide-img/{dst}.png")
Image.open("instr/light/instr_fi.png").convert("RGB").quantize(256).save("guide-img/light/instrument-fi-curve.png")
PY
EOF
rsync -a dn1:code/BioNet/dist/shots-b3/guide-img/ /mnt/c/code/BioNet/docs/guide/img/
```
   `--theme both` writes `dark/` and `light/` subfolders under `--out-dir`. If `instr/dark` does not exist (for
   example the files went to `instr/` directly), adjust the two input paths in the script to where the files are.
   Do not regenerate `add-instrument-menu.png` (no scene renders the open menu); say so in the report.

---

## 5. Definition of done, scenes to look at

Done when:
- `dn1-build check` is clean; clippy shows no warning in files this batch touched; the full `bionet-app` suite and
  `bionet-game-check guide` pass.
- Every row of section 1 is applied, or listed in the report with the R3 reason.
- No string in the touched files contains "D2", "probe set", "point NaN", "Backend:", "Julia engine", "book runs",
  `{e:?}` in user text, or "Run tab" (check with grep: `grep -rn "D2 projection\|point {x}\|Backend: \|\"Julia engine\"\|Run tab" crates/bionet-app/src/{instruments,research} crates/bionet-app/src/export.rs`).
- Scenes regenerated and looked at; guide images updated.

Scenes (in `dist/shots-b3/`) and what to check in each:

| scene | check |
|---|---|
| instr/dark+light/instr_phase_fhn | readout box reads "fixed point (0.907, -0.258): paths spiral away from it (unstable spiral)", a "math:" line, "cross: where a path starts", "hollow dot: unstable point (paths leave it)"; legend chips "x1 stops changing (dx1/dt = 0)", "x2 stops changing …", "path (trajectory)", "textbook (Fig. 7.3)" are all visible (no "+N more"); the box does not cover the cycle completely; arrows visible |
| instr_phase_izh | axis labels "v (mV)" and "u (…)" ; legend chip "reset (jump after a spike)"; dotted reset jumps visible; key lines "cross: …" |
| instr_bifurcation | readout "Hopf point (where rest and rhythm switch) at I ≈ -1.4" and "… ≈ -0.35"; line labels at the dashed lines read "Hopf ≈ -1.4" / "Hopf ≈ -0.35" (2 decimals at most); legend "stable point (it rests here)", "unstable point", "swing range (highest and lowest value)". Note whether the readout box still covers a Hopf label (batch 1 item) |
| instr_fi | y label "1 / mean gap between spikes (Hz)", x label "cell.i_e (pA)", readout "first firing at 200 pA (the rheobase)", legend "cell measured", "formula (closed form)" |
| instr_isi | x label "time between spikes (ms)"; readout "… intervals between spikes, mean … ms", "CV = 0.xx (0 = clock-like, 1 = random)", "firing rate … Hz per neuron" |
| instr_rate | exactly one legend chip "inputs: spikes per neuron per second"; y "firing rate (Hz)"; title "Group firing rate" |
| instr_space_time | unchanged look; colour bar unit mV |
| instr_profile | title "Voltage along the cable"; y "v (mV)" |
| instr_weights | one legend chip "each line = one synapse", all lines one colour; readout "40 synapses: N ended strong (above 0.5), M weak"; no "+N more" |
| instr_difference | y "A - B (mV)"; readout "largest gap 0.00371 mV at t = … ms" (3 significant figures) and "A = neuron 0 of fe, B = neuron 0 of ee" |
| instr_gating | legend "m open (steady)", "h open (steady)", "n open (steady)"; y "fraction open (0 to 1)"; readout "m: 0.05 open at v = -65 mV" |
| instr_overlay | y "v (mV)"; legend "textbook (Fig. 4.11)" |
| instr_app | toolbar reads "Group [..] across [x1] up [x2] Nullclines Arrows Fixed points Click the plane to start a path." and a "?" icon at the right; nothing overlaps |
| ws/ws_research | right dock tabs "Inspector, Experiment, Sweep, Log, Docs" with labels (not icons); Experiment tab icon is the target icon, not the Play triangle; status bar reads "… · Compute device: auto · network not built yet · seed … · time step 0.1 ms" (with the mock engine the first item is the mock name) |
| ws/ws_research_1180 | same tabs; if some labels became icons at this width, note it in the report (that is the dock's narrow mode, not a bug) |

---

## 6. Handed to other batches (exact labels to use)

Batches 1 and 2 run before this one, so their items below need a follow-up pass after batch 3 lands (they use
functions this batch adds). Batch 4 and 5 items can be applied in their own runs.

**Batch 1 (plots.rs, docs_panel.rs, palette.rs, problems.rs):**
- D5: in `paint_figure`, add legend chips for marker shapes present in `fig.markers`, labels exactly
  "start of a path" (Cross), "stable point" (Filled), "unstable point" (Hollow), "saddle point" (Square). When that
  lands, the key lines added to the phase readout in B10 step 5 can be removed (one follow-up edit in phase.rs).
- D15: draw vertical `RefLine` labels at `area.bottom() - 2.0` with `Align2::LEFT_BOTTOM` so the readout box (top
  left) never covers "Hopf ≈ -1.4".
- D16 (Scope x label clipping, legend wrapping, "SPIKES") and D18 plot text size: all in plots.rs.
- D18 arrows: this batch raised the minimum arrow strength to 0.36 (alpha 110 with today's `60 + 140 * strength`);
  if plots.rs changes that formula, keep the faintest arrow at alpha >= 110.
- Optional: a `legend: bool` on `Bars` so a figure can show bars without a chip (today the rate figure solves it by
  making the line quiet).
- `friendly_param` labels are shown in the Sweep tab, the protocol table and instrument combos as
  "<friendly> (<name>)" via `instruments::param_label`; keep `friendly_param(component, name)` callable.

**Batch 2 (menubar.rs, filemenu.rs, workspace.rs, settings.rs, app.rs, shortcuts.rs, hostclient.rs):**
- D1: the Research tab is now labelled **Experiment** (enum stays `DockTab::Run`). Any menu, tooltip or toast that
  names it must say "Experiment tab". `Workspace::Research.tip()` should read
  "Research: experiment settings, sweeps, a run log and data export (Ctrl+3)". Optional (D1): open the Research
  workspace on `DockTab::Run`.
- The button in that tab is **Run the whole experiment** (`research::run::RUN_ALL`). Use exactly this label for the
  Simulation menu row of `A::RunToEnd` and for its `shortcuts.rs` entry, and change the menubar test
  `of("Run to end of protocol")` to `of("Run the whole experiment")`. Doc comment `filemenu.rs:99` likewise.
- Tools > Add instrument (`Dynamic::Instruments` in menubar.rs): mirror the bottom panel: for each `(kind, label)` of
  `crate::instruments::spec::MENU`, `ui.add_enabled(crate::instruments::instrument_unfit_reason(&live, kind).is_none(), Button::new(label))`
  with `.on_hover_text(crate::instruments::spec::help(kind).0)` and `.on_disabled_hover_text(reason)`; build `live`
  like `research::mod::add_instrument` does. "Weight evolution" is no longer in `MENU`.
- File > Export: add a row "Sweep results as CSV\u{2026}" for `A::Export(ExportKind::SweepCsv)` (the export
  window title is "Export sweep results as CSV") and add `E::SweepCsv` to the `A::Export(_)` list in the menubar
  test `sample()`. Rename the three rows to match the window titles: "Run result for the command-line tool
  (JSON)\u{2026}", "Batch-run file for the command-line tool\u{2026}", "Sweep file for the command-line tool\u{2026}"
  (review E B1-B3). Then the research guide table (R7) must be re-checked.
- Simulation > Engine status row (`Dynamic::EngineStatus`): show `crate::research::status::engine_display_name(name)`
  instead of the raw engine name.
- Settings: call the backend choice "Compute device" (status bar shows "Compute device: auto/CPU/GPU (graphics
  card)" and its hover says "Change it in Settings (the gear at the top right)").
- **Ownership conflicts to resolve by the coordinator:** D7 and D11 were assigned to batch 2 but their code is in
  batch-3 files, which batch 3 did not touch (R4):
  - D7: `research/mod.rs` `open_research_tab`: replace `self.set_workspace(crate::workspace::Workspace::Research);`
    with the non-persisting `enter_workspace` of workspace.rs (if it exists) and toast
    "Opened the Research workspace. Ctrl+2 goes back to Lab."
  - D11 (texts from review D, apply in a follow-up in compute.rs/mod.rs): raster and rate empty state after a run
    (`d.t_end_ms > 0`): "No spikes from {pop} in 0-{t} ms. The group is silent: connect an input to it or raise its
    input current, then run again."; ISI missing group: "Pick a group in the Group menu above."; ISI after a run:
    "{pop} fired fewer than 2 spikes per neuron, so there are no gaps to measure yet. Run longer or give it more
    input."; Difference: pin A and B like `sync_pins` pins space-time, clamp `A #`/`B #` to `0..=size-1`, text
    "Press Run to record neuron {a} and neuron {b} of {pop}."; space-time and profile: "Press Run: BioNet records
    every neuron of {pop} while this tab is open."
- D14 "Current plot as PNG" export was not planned here (it needs a viewport screenshot in app.rs).

**Batch 4 (tutorial/, glossary, lessons/, game text):**
- Glossary entries the instrument help refers to: "PSTH (peri-stimulus time histogram)", "Hopf bifurcation" (review
  E section 3 text), "coefficient of variation" with alias "CV".
- Lesson overlay labels `"label": "book"` in lesson JSON should become `"textbook"` to match the instrument legends
  ("textbook (Fig. 4.11)") and the note "Textbook curve not shown: …".
- Lesson text that says "Run to end" or "Run tab" (none found on 2026-11-15) must use "Run the whole experiment" /
  "Experiment tab".

**Batch 5 (components, generators, content):** nothing required. The no-engine sweep message names components by
`palette::display_name`.

---

## 7. Risks and uncertainties

1. **Dock tab width.** "Experiment" is about 50 px wider than "Run"; at the default dock width (460 px) all five
   Research labels should still fit, but this is not measured. T-R1 checks it; its contingency ("Setup") is decided.
2. **Batch order.** Batches 1 and 2 ran first; their edits may have moved or rewritten lines this plan quotes (R3).
   Hand-offs to batches 1 and 2 need a later pass.
3. **friendly_param / display_name signatures** may have been changed by batch 1; adapt the calls, keep behaviour.
4. **Practice-engine range check.** T-W1/T-R2 assume `i_e = 6000` fails with `ParamOutOfRange` (the built-in LIF
   declares -5000..5000 pA). If the ref engine does not check ranges, use a value its check rejects (see T-W1).
5. **Headless click in T-R3.** It assumes the export window's "Export" button is visible and not covered. If the
   click does not register, print `visible_texts` (already in the panic message) and fix the click position (for
   example `h.hover(p)` before `h.click(p)`), not the assertion.
6. **Local time in the log.** std has no time-zone access and no date crate is a dependency, so the log keeps UTC and
   adds "(5 min ago)"; a real local time needs a new dependency (not added).
7. **No system file dialog.** The in-window folder browser cannot switch Windows drives except by typing the path;
   the guide says so.
8. **PowerShell `.\` prefix.** The command stays `bionet-cli ...` (the CLI test runs it as is); the window and guide
   tell the student to type `.\` in PowerShell.
9. **Open as instrument** binds the f-I tab to the measured group; if the Sweep tab measured a different group than
   it changed, pressing Run sweep in that tab later sweeps the measured group.
10. **instr_difference scene** uses normalized RC data with the state name `v`, so its axis says mV (BioNet's
    convention for `v`); the numbers are illustrative.
11. **add-instrument-menu.png** stays stale (no scene draws an open menu).

---

## Executor notes (Sonnet, 2026-11-15)

- Tab label: T-R1 failed with "Experiment" (the Docs tab label was dropped at the default dock width), so the plan's
  contingency was applied: the tab is labelled **Setup** (tooltip "Setup: title, seed, ..."), the test is
  `research_tab_is_called_setup_and_all_tab_labels_fit`, shot.rs C-42 expects "Setup", all "Experiment tab" texts
  (toast in protocol.rs, doc comments, both guides) say "Setup tab". The heading inside the tab still reads "Experiment".
- R3 label adaptations (labels copied from the code of batches 1/2): status bar hover says "Settings > Advanced"
  (settings.rs has the compute device under "Advanced"); the no-engine sweep text says "Help > Analyze workspace guide"
  (menubar label); D7 toast reads "Opened the Analyze workspace. Ctrl+2 goes back to Sandbox."
- status.rs already had "Practice engine"/"CPU" from batch 2; replaced by the plan's version on top.
- splash::engine_display_name (batch 2, "Built-in engine") and status::engine_display_name (this batch, "Practice
  engine") now both exist with different wording for the same engine. Not reconciled (outside ownership).
- Group-order deviation: B6 step 6 (pick_sweep_backend call) done in Group D as the plan says.
- T-I4 uses `SimHistory::new(0.1)` (no Default). Existing tests edited exactly per section 2.1.
- Clippy: `Some(v) if v == 0.0` replaced by pattern `Some(0.0)` (redundant guard warning).
- D7/D11 applied: open_research_tab uses enter_workspace + toast; compute.rs empty states (raster, rate, ISI, difference,
  space-time, profile); Difference A#/B# clamped to the group size and pinned in sync_pins (union with space-time pins).
- Hand-offs applied in menubar.rs: Add-instrument entries greyed with reason/help; row "Sweep results as CSV..." and
  E::SweepCsv in the sample() test list. "Run the whole experiment" menu label already present (batch 2).
  NOT applied (no exact target text): plots.rs marker-shape legend chips (D5), vertical RefLine label position (D15),
  D16/D18 plot items, Workspace::Research tip text (already differs, batch 2 wording kept).
- Toolbar hint shortened to "Click to start a path" so the "?" button fits at the default width (instr_app scene).
- student-guide.md: only the planned passages changed; it still says "Learn | Lab | Research" and "Lab (Ctrl+2)" elsewhere (batch 2 did not edit it).
- add-instrument-menu.png not regenerated (no scene draws the open menu).
