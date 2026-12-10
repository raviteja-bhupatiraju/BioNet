# UX integration pass: plan

Executor: Sonnet, no other context. Planner: Opus, 2026-11-15. Repo `/mnt/c/code/BioNet`, crate `crates/bionet-app`.

This pass fixes the inconsistencies **between** the five usability batches (`docs/plans/ux-batch-{1-lab,2-shell,
3-research,4-lessons,5-components}.md`, all merged; the tree compiles and its tests pass). Every OLD text below was
read from the current tree on 2026-11-15. Line numbers are hints: always find the OLD text by content. If an OLD text
is not found exactly once, stop and report it; do not guess.

---

## 0. Rules, decisions and scope

### 0.1 Hard rules
- Never change component ids, lesson ids, step ids, pinned numbers, grading values, option order, serde names
  (`"lab"`, `"research"`), enum names (`Workspace::Lab`, `Workspace::Research`, `DockTab::Run`) or identifiers
  that contain `practice` (`PRACTICE_WHY`, `USE_PRACTICE_NOW`, `A::UsePracticeEngine`, `sweep_on_practice`,
  `sweep_runs_on_practice`). Only the strings shown below change.
- Do **not** edit `crates/bionet-app/src/hostclient.rs`. Its strings are already canonical and three are read by
  code: `is_fallback_text` looks for `"BioNet is using its built-in engine"` (hostclient.rs:19), `stopped_text`
  looks for the input prefix `"cannot start engine program"` (:24), `fallback_notice` looks for `"as you asked"`
  (:38). The prefix `"The Julia engine stopped ("` stays (review E calls it pinned).
- Do not write the marker `BioNet is using its built-in engine` into any new string (it would make
  `is_fallback_text` true for it). New problem text uses "BioNet is running on its built-in engine".
- The three shared test files `src/shot.rs`, `src/polish_shots.rs`, `src/tutorial/shots.rs`: **no edits are needed
  in this pass**; do not touch them. (Checked: their pins are "built-in engine", "Built-in engine", "Extra labs",
  "EXTRA LAB", "Setup", "Analyze"; none of them changes.)
- Do not edit comments (`//`, `///`, `//!`) except the five doc comments listed in the change table.
- Do not start the GUI. Headless `--headless --shot` runs are allowed (no window).
- All builds, tests and clippy run on dn1 (commands in section 4).

### 0.2 Canonical student-facing vocabulary (decided; use exactly these)

| Concept | Use | Do not use | Why |
|---|---|---|---|
| In-app simulator (bionet-ref) | **built-in engine** (label/pill: **Built-in engine**) | practice engine | Batch 2 shell, hostclient test `notices_are_fallback_texts` (asserts no "practice"), splash test `engine_names_are_one_pair`, batch 4 glossary term (alias "practice engine" kept). Review E's table predates batch 2. |
| Complete simulator (Julia) | **full engine** (label/pill: **Full engine**; "full engine (Julia)" where Julia must be named) | Julia engine (except the pinned `"The Julia engine stopped ("`) | already batch 2's choice |
| Workspaces (display) | **Learn**, **Sandbox**, **Analyze** | Lab, Research | `workspace.rs` `Workspace::label` |
| Analyze side-panel tab (DockTab::Run) | **Setup** | Run tab, Experiment tab | batch 3 executor note |
| Lessons outside the course (`lessons/*`, game labs) | **extra lab(s)**, heading **Extra labs**, overline EXTRA LAB | quick tour(s), tour, stand-alone labs | batch 4 (`lesson/panel.rs:185`, `game/copy.rs:28`) |
| Course-panel coverage page (MapView::BookMap) | **Progress** | Textbook map, Book map | batch 4 (`tutorial/map.rs:432`) |
| Curve from the book's figures | **published curve** | textbook curve, book curve | batch 4 (`tutorial/figure.rs`, `lesson/text.rs`) |
| Place of a running lesson in titles | **Lesson 1.3**, **Extra lab**, **Boss** (sentence case of `place_overline`) | Lesson 16 (list index) | batch 4 `lesson/text.rs::course_number` |
| A palette item | **component** | neuron type | review E section 4 |

### 0.3 Files this pass edits

App code: `splash.rs` (test only), `research/status.rs`, `research/log.rs`, `research/sweep_ui.rs`, `research/tests.rs`,
`problems.rs`, `palette.rs`, `instruments/mod.rs`, `instruments/sweep.rs`, `instruments/compute.rs`,
`instruments/overlay.rs`, `instruments/shots.rs` (test only), `lesson/run.rs`, `lesson/text.rs`, `filemenu.rs`,
`titlebar.rs` (test only), `docs_panel.rs`, `plots.rs`, `menubar.rs`, `settings.rs`, `workspace.rs` (one doc
comment), `tutorial/widgets/sim_mini.rs`, `main.rs`, `refclient.rs`.
Content and docs: `tutorial/u01_brain_as_computer/t01_05_columns_maps/practice.json`,
`tutorial/u01_brain_as_computer/t01_07_learning_memory/practice.json`, `tutorial/u01_brain_as_computer/t01_01_computing_element/practice.json`,
`docs/guide/{student-guide,research-guide,install-and-troubleshooting,teacher-guide,README,architecture}.md`,
`docs/usability/param-labels.md` (append only), `installer/bionet.iss`, `scripts/run.ps1`,
`scripts/make-installer.ps1`, guide PNGs in `docs/guide/img/` (regenerated, section 5).
Nothing else.

---

## 1. Change table

Risk: L = text only; M = layout or logic; H = touches many tests. "Test" = the test that proves it (new tests in section 3).
In every table cell of this plan, `\|` stands for a literal `|` in the source (markdown escaping); OLD/NEW texts in
cells are otherwise exact and are matched as substrings of the line.

| id | item | file:line (hint) | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| E1 | engine name in status bar/log | research/status.rs:94 | `        "bionet-ref" => "Practice engine".into(),` | `        "bionet-ref" => crate::splash::BUILTIN_NAME.into(),` | L | plain_status_items, engine_names_are_one_pair |
| E2 | same | research/status.rs:95 | `        "bionet-julia" => "Full engine".into(),` | `        "bionet-julia" => crate::splash::FULL_NAME.into(),` | L | same |
| E3 | doc comment | research/status.rs:91 | `/// Student-facing engine name: the practice engine (built in) or the full engine; other names unchanged.` | `/// Student-facing engine name, the same words as the engine pill (splash::BUILTIN_NAME / FULL_NAME); other names unchanged.` | L | - |
| E4 | status bar device | research/status.rs:126 | `            "CPU (practice engine)".to_string()` | `            "CPU (built-in engine)".to_string()` | L | status_bar_shows_built_numbers |
| E5 | status test | research/status.rs:199 | `        assert_eq!(engine_display_name("bionet-ref"), "Practice engine");` | `        assert_eq!(engine_display_name("bionet-ref"), "Built-in engine");` | L | plain_status_items |
| E6 | log doc comment | research/log.rs:113 | `/// "bionet-ref 1" -> "Practice engine 1": the stored engine text with the student-facing engine name.` | `/// "bionet-ref 1" -> "Built-in engine 1": the stored engine text with the student-facing engine name.` | L | - |
| E7 | log test | research/log.rs:316 | `        assert_eq!(engine_entry_text("bionet-ref 1"), "Practice engine 1");` | `        assert_eq!(engine_entry_text("bionet-ref 1"), "Built-in engine 1");` | L | log_lines_are_plain |
| E8 | log test | research/log.rs:319 | `... time step 0.1 ms \u{b7} Practice engine 1"));` (replace only the words `Practice engine 1`) | `... time step 0.1 ms \u{b7} Built-in engine 1"));` | L | log_lines_are_plain |
| E9 | research test | research/tests.rs:166 | `    assert!(line.contains("Practice engine") && line.contains("time step "), "{line}");` | `    assert!(line.contains("Built-in engine") && line.contains("time step "), "{line}");` | L | one_log_entry_per_run_and_sidecar_round_trip |
| E10 | research test | research/tests.rs:207 | `    assert_eq!(job.backend, "practice engine");` | `    assert_eq!(job.backend, "built-in engine");` | L | sweep_on_practice_engine_gives_n_points_and_a_spec |
| E11 | research test | research/tests.rs:238 | `    assert!(info.engine.starts_with("Practice engine"), "{}", info.engine);` | `    assert!(info.engine.starts_with("Built-in engine"), "{}", info.engine);` | L | status_bar_shows_built_numbers |
| E12 | research test | research/tests.rs:249 | `    assert!(texts.iter().any(\|t\| t == "CPU (practice engine)"), "{texts:?}");` | `    assert!(texts.iter().any(\|t\| t == "CPU (built-in engine)"), "{texts:?}");` | L | status_bar_shows_built_numbers |
| E13 | sweep backend name (shown as "Running 3/11 on the …") | instruments/sweep.rs:48 | `        "practice engine"` | `        "built-in engine"` | L | E10 |
| E14 | sweep build error | instruments/sweep.rs:89 | `"the practice engine cannot run one of the components of this network"` | `"the built-in engine cannot run one of the components of this network"` | L | - |
| E15 | no-engine sweep text, 3 arms | instruments/mod.rs:409-411 | see 2.1 | see 2.1 | L | sweep_engine_choice_and_message |
| E16 | Problems why | problems.rs:21 | see 2.1 | see 2.1 | L | p008_p009, engine_names_are_one_pair |
| E17 | Problems title | problems.rs:324 | `                title: format!("The practice engine cannot run \u{201c}{name}\u{201d}"),` | `                title: format!("The built-in engine cannot run \u{201c}{name}\u{201d}"),` | L | p008_p009 |
| E18 | Problems test | problems.rs:528 | `        assert_eq!(v[1].title, "The practice engine cannot run \u{201c}Other\u{201d}");` | `        assert_eq!(v[1].title, "The built-in engine cannot run \u{201c}Other\u{201d}");` | L | p008_p009 |
| E19 | greyed palette row tip | palette.rs:365 | `const NEEDS_FULL_ENGINE: &str = "Needs the full engine. The practice engine, running now, runs only the Simple neuron, the Random spike source and the two standard synapses.";` | `const NEEDS_FULL_ENGINE: &str = "Needs the full engine. The built-in engine, running now, runs only the Simple neuron, the Random spike source and the two standard synapses.";` | L | palette tests |
| E20 | lesson step blocked | lesson/run.rs:504 | `Some(format!("This experiment needs the full engine: the practice engine cannot {first}. You can still read the lesson and use the widgets."))` | `Some(format!("This experiment needs the full engine: the built-in engine cannot {first}. You can still read the lesson and use the widgets."))` | L | playthrough (asserts "needs the full engine") |
| E21 | Sweep tab tooltips | research/sweep_ui.rs:348 | `(full engine only; the practice engine runs one at a time).` | `(full engine only; the built-in engine runs one at a time).` | L | - |
| E22 | same | research/sweep_ui.rs:349 | `.on_disabled_hover_text("The practice engine runs one point at a time.");` | `.on_disabled_hover_text("The built-in engine runs one point at a time.");` | L | - |
| E23 | `--help` usage | main.rs:6 | `ref (built-in practice engine), mock");` | `ref (built-in engine), mock");` | L | - |
| E24 | stderr log | refclient.rs:287 | `"bionet: could not start the practice engine thread: {e}"` | `"bionet: could not start the built-in engine thread: {e}"` | L | - |
| E25 | lesson step text (student-facing) | t01_05 practice.json:858 | ` The practice engine is too slow for a network this big` | ` The built-in engine is too slow for a network this big` | L | tutorial::practice |
| E26 | lesson step text | t01_07 practice.json:720 | ` The practice engine has no rate-based Hebbian synapse` | ` The built-in engine has no rate-based Hebbian synapse` | L | tutorial::practice |
| E27 | `about` fields (authors) | t01_01, t01_05, t01_07 practice.json line 2 | `for the built-in practice engine (bionet-ref` | `for the built-in engine (bionet-ref` | L | - |
| E28 | installer message | installer/bionet.iss:70 | `BioNet runs on its built-in practice engine:` | `BioNet runs on its built-in engine:` | L | - |
| E29 | run script | scripts/run.ps1:5 | `uses its built-in practice engine.` | `uses its built-in engine.` | L | - |
| E30 | run script | scripts/run.ps1:24 | `BioNet starts on its built-in practice engine.` | `BioNet starts on its built-in engine.` | L | - |
| E31 | run script | scripts/run.ps1:31 | `'(none: practice engine)'` | `'(none: built-in engine)'` | L | - |
| E32 | installer script comment | scripts/make-installer.ps1:10 | `without Julia the app runs the built-in practice engine)` | `without Julia the app runs the built-in engine)` | L | - |
| E33 | guides | docs/guide/*.md | see 2.6 | see 2.6 | L | grep in DoD |
| T1 | sentence-case place label | lesson/text.rs after `place_overline` (ends ~235) | (new fn) | see 2.2 | L | place_labels (extended) |
| T2 | window + title-bar text | filemenu.rs:403-407 | see 2.2 | see 2.2 | M | lesson_title_in_the_bar (rewritten) |
| T3 | title-bar test | titlebar.rs:485-495 | see 2.2 | see 2.2 | L | itself |
| P1 | param labels: 3 semantic fixes | docs_panel.rs:86 (insert before `(s, "w") if s.starts_with("stim_")`) | - | see 2.3 | L | labels_follow_the_component_meaning (new), friendly_names_cover_builtins |
| P2 | reconciliation record | docs/usability/param-labels.md (append) | - | see 2.3 | L | - |
| D15 | vertical reference-line labels at the bottom (Hopf label no longer under the readout box) | plots.rs:934-936 | see 2.4 | see 2.4 | M | hopf_labels_clear_of_the_readout (new) |
| D16 | x-axis label inside the card (descenders were clipped) | plots.rs:261-276 | see 2.4 | see 2.4 | M | time_label_fits_inside_the_scope_cards (new) |
| R1 | raster row labels: wider gutter for group names | plots.rs:253-255 (new fns), 449-451 | see 2.4 | see 2.4 | M | raster_gutter_fits_group_names, raster_group_names_are_not_cut (new) |
| PAL | palette names wrap to 3 lines (no "Simple neuron (leaky …") | palette.rs:422, 436, 465, 478 | see 2.5 | see 2.5 | M | palette_names_are_not_cut (new) |
| M1 | Learn menu "Quick tours" -> "Extra labs" | menubar.rs:220, 364, 369, 371 | see 2.5 | see 2.5 | L | learn_menu_uses_the_course_words (new) |
| M2 | Learn menu "Textbook map" -> "Progress" | menubar.rs:223 | `    row!(Learn, "", "Textbook map", A::OpenLearnPage(LearnPage::BookMap), None, always),` | `    row!(Learn, "", "Progress", A::OpenLearnPage(LearnPage::BookMap), None, always),` | L | same |
| M3 | doc comments naming the menu row | filemenu.rs:142; workspace.rs:267 | `Textbook map` (in each comment) | `Progress` | L | - |
| M4 | reset confirmation names the labs | settings.rs:109, 110 | `in the course and in the tours` (both lines; use replace_all) | `in the course and in the extra labs` | L | settings tests |
| M5 | Reference widget button | tutorial/widgets/sim_mini.rs:27 | `"Open in the lab"` | `"Open on the canvas"` | L | - |
| C1 | published curve note | instruments/compute.rs:50 | `            Err(e) => fig.notes.push(format!("Textbook curve not shown: {e}")),` | `            Err(e) => fig.notes.push(format!("Published curve not shown: {e}")),` | L | overlay tests |
| C2 | published curve error | instruments/overlay.rs:58 | `the repository folder with the textbook curves was not found.` | `the repository folder with the published curves was not found.` | L | overlay.rs:113 still finds "repository folder" |
| G | guides: workspaces, menus, settings, engine, captions | docs/guide/*.md | section 2.6 | section 2.6 | L | grep in DoD |
| IMG | regenerate guide images that have an exact scene | docs/guide/img | section 5 | section 5 | L | look at each |

Batch-3 hand-offs decided (item 5): D15 do (row D15); D16 "t (ms)" clipping do (row D16); **dropped** with reason:
- D5 marker-shape legend chips: dropped. The phase readout already prints one key line per marker shape on screen
  (`instruments/phase.rs:332-341`, pinned by `phase.rs:600-601` and the `instr_phase_fhn` expected texts "cross:
  where a path starts", "hollow dot: unstable point"). Chips would repeat the same words in the crowded legend row.
- D16 legend wrapping ("SPIKES +3 more") and "SPIK" at 1024 px: dropped. "+N more" has a hover list of the names
  (plots.rs:429-431) and the canvas cards carry the same colours; wrapping changes the Scope header height that
  several layout tests measure.
- D18 plot text size: backlog (section 8). D18 arrows: already done by batch 3 (minimum alpha 110).
- `Workspace::Research.tip()` rewrite: dropped. The current tip, "Analyze: measurements, sweeps, a log of your runs
  and data export (Ctrl+3)", already uses the new name; batch 3's proposed text says "Research".
- Hopf label at -1.4 under the readout box: fixed by D15.

---

## 2. Exact edits

### 2.1 Engine naming (E15, E16)

`crates/bionet-app/src/instruments/mod.rs`, function `no_engine_text` (around line 407). Replace the three arms:

OLD
```rust
        [] => "This sweep cannot run: the full engine is not running, and this copy of BioNet has no practice engine.".into(),
        [one] => format!("This sweep cannot run: {one} needs the full engine, which is not running. The practice engine runs only the simplest components. Swap or remove that group, or see Help > Analyze workspace guide."),
        many => format!("This sweep cannot run: {} need the full engine, which is not running. The practice engine runs only the simplest components. Swap or remove those groups, or see Help > Analyze workspace guide.", many.join(", ")),
```
NEW
```rust
        [] => "This sweep cannot run: the full engine is not running, and this copy of BioNet has no built-in engine.".into(),
        [one] => format!("This sweep cannot run: {one} needs the full engine, which is not running. The built-in engine runs only the simplest components. Swap or remove that group, or see Help > Analyze workspace guide."),
        many => format!("This sweep cannot run: {} need the full engine, which is not running. The built-in engine runs only the simplest components. Swap or remove those groups, or see Help > Analyze workspace guide.", many.join(", ")),
```

`crates/bionet-app/src/problems.rs:21`:

OLD
```rust
pub const PRACTICE_WHY: &str = "BioNet is using its built-in practice engine, because the full engine (Julia) is not running on this computer. The practice engine runs leaky integrate-and-fire neurons, random spike inputs and the standard synapses. Swap this group for one of those, or install BioNet with the full engine.";
```
NEW
```rust
pub const PRACTICE_WHY: &str = "BioNet is running on its built-in engine, because the full engine (Julia) is not running on this computer. The built-in engine runs leaky integrate-and-fire neurons, random spike inputs and the standard synapses. Swap this group for one of those, or install BioNet with the full engine.";
```

### 2.2 Title bar and window title (T1-T3)

`crates/bionet-app/src/lesson/text.rs`: insert directly after the closing `}` of `pub fn place_overline` (the
function that ends with `format!("LESSON {fallback}")` / `    }` / `}`), before `#[cfg(test)]`:
```rust

/// The same place in sentence case, for the window title and the title bar: "Lesson 1.3", "Extra lab", "Boss";
/// other ids "Lesson {fallback}".
pub fn place_label(lesson_id: &str, fallback: usize) -> String {
    if let Some(n) = course_number(lesson_id) {
        format!("Lesson {n}")
    } else if lesson_id.starts_with("bionet.game.boss.") {
        "Boss".to_string()
    } else if is_extra_lab(lesson_id) {
        "Extra lab".to_string()
    } else {
        format!("Lesson {fallback}")
    }
}
```
In the same file, test `place_labels`: after the line
`        assert!(is_extra_lab("bionet.lesson.00_basics") && !is_extra_lab("bionet.game.boss.b1_calm_cortex"));` add
```rust
        assert_eq!(place_label("bionet.tutorial.t01_03_speed_limits", 9), "Lesson 1.3");
        assert_eq!(place_label("bionet.lesson.01_lif", 2), "Extra lab");
        assert_eq!(place_label("bionet.game.lab_fast_synapses", 17), "Extra lab");
        assert_eq!(place_label("bionet.game.boss.b1_calm_cortex", 16), "Boss");
        assert_eq!(place_label("x.y", 4), "Lesson 4");
```

`crates/bionet-app/src/filemenu.rs:403-407`:

OLD
```rust
    /// The project part of the title and whether it has unsaved changes ("Lesson N" during a lesson).
    pub fn title_parts(&self) -> (String, bool) {
        match &self.lesson {
            Some(r) => (format!("Lesson {}", self.lessons.get(r.entry).map_or(r.entry + 1, |e| e.number)), false),
            None => (self.doc.title.clone(), self.dirty()),
```
NEW
```rust
    /// The project part of the title and whether it has unsaved changes ("Lesson 1.3 · title", "Extra lab · title",
    /// "Boss · title" during a lesson; the same numbering as the lesson card).
    pub fn title_parts(&self) -> (String, bool) {
        match &self.lesson {
            Some(r) => {
                let place = crate::lesson::text::place_label(&r.lesson.id, self.lessons.get(r.entry).map_or(r.entry + 1, |e| e.number));
                (format!("{place} \u{b7} {}", r.lesson.title), false)
            }
            None => (self.doc.title.clone(), self.dirty()),
```
(`window_title` and `titlebar_project` use `title_parts`; no other change. The title bar already shortens a long
project text with "…" and shows the full text in its tooltip.)

`crates/bionet-app/src/titlebar.rs`, test `lesson_title_in_the_bar` (around 485-495):

OLD
```rust
        let want = format!("Lesson {}", h.app.lessons[h.app.lesson.as_ref().unwrap().entry].number);
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| *t == want), "{r:?}");
        assert!(!r.iter().any(|(t, _)| t.starts_with("Untitled")), "{r:?}");
```
NEW
```rust
        let run = h.app.lesson.as_ref().unwrap();
        let want = format!("{} \u{b7} {}", crate::lesson::text::place_label(&run.lesson.id, h.app.lessons[run.entry].number), run.lesson.title);
        assert!(want.starts_with("Extra lab \u{b7} "), "lesson 0 is an extra lab: {want}");
        assert_eq!(h.app.window_title(), format!("BioNet \u{2014} {want}"));
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| t.starts_with("Extra lab \u{b7} ")), "{r:?}");
        assert!(!r.iter().any(|(t, _)| t.starts_with("Untitled")), "{r:?}");
```
If `row` returns `&str` instead of `String` the closure still compiles (`starts_with` works on both).

### 2.3 Parameter labels (P1, P2)

Comparison done for this plan with the script in Appendix A (it parses the three match tables of
`docs_panel.rs` and every table row of `docs/usability/param-labels.md`, expanding the cable block for both cable
files and testing `segK`/`injJ` as `seg1`/`inj1`). Result: 466 (component, parameter) rows; 194 identical
(case-insensitive), 272 differ in wording, **0 fall through to the generic fallback** (as
`friendly_names_cover_builtins` already guarantees). So nothing is added for missing labels. The 126 distinct
conflicts are in Appendix A with a choice per row. Batch 1 wins everywhere except three rows where its generic
label names the wrong quantity:

| row | component.param | .bn doc | batch 1 label (wrong) | new label |
|---|---|---|---|---|
| S1 | alpha_curr.tau_syn | "Time to peak of the synaptic current (also its decay time constant)." | Synapse fade time | Time to peak |
| S2 | stp_tm.w0 | "Absolute efficacy: the conductance jump if every resource were released at once" | Starting weight | Maximum weight |
| S3 | nmda_cond.w0 | "Peak conductance of the glutamate-bound channels after one spike" (fixed, not learned) | Starting weight | Weight |

`crates/bionet-app/src/docs_panel.rs`, in `special_label`: insert three arms directly **before** the line
`        (s, "w") if s.starts_with("stim_") => "Amplitude",`
```rust
        ("alpha_curr", "tau_syn") => "Time to peak",
        ("stp_tm", "w0") => "Maximum weight",
        ("nmda_cond", "w0") => "Weight",
```
No other label changes; no label contains "Setting"; all are under 44 characters and start with a capital.

`docs/usability/param-labels.md`: append at the end of the file (after the last table row):
```markdown

## Reconciliation (UX integration pass, 2026-11-15)

`crates/bionet-app/src/docs_panel.rs` (`friendly_param`, written by batch 1) is the source of truth for the labels
the app shows. Compared mechanically with this table (script in `docs/plans/ux-integration.md`, Appendix A): every
parameter already has an app label, so nothing falls back to a generic word. Where the two tables differ in wording,
the app keeps batch 1's label (shipped, tested, and used in lesson slider texts). Three rows of this table were
adopted because batch 1's generic label named the wrong quantity: `alpha_curr.tau_syn` "Time to peak",
`stp_tm.w0` "Maximum weight", `nmda_cond.w0` "Weight". The other rows of this table are a reference, not what
the app shows.
```

### 2.4 Plots (D15, D16, R1) in `crates/bionet-app/src/plots.rs`

**R1a** New helpers directly after `fn plot_area` (which is
`fn plot_area(card: Rect) -> Rect {` / `    Rect::from_min_max(card.min + vec2(58.0, 26.0), card.max - vec2(10.0, 24.0))` / `}`):
```rust

/// Left gutter of the raster card: room for the longest group name (11.5 pt bold) plus 16 px, at least the standard
/// 58 px and at most 30 % of the card (a longer name still ends in "…").
pub fn raster_gutter(name_w: f32, card_w: f32) -> f32 {
    (name_w + 16.0).clamp(58.0, (card_w * 0.3).max(58.0))
}

/// The raster's plot area: like `plot_area`, with the left gutter sized for the group names.
fn raster_area(card: Rect, name_w: f32) -> Rect {
    let mut a = plot_area(card);
    a.min.x = card.min.x + raster_gutter(name_w, card.width());
    a
}
```

**R1b** In the Scope function (around line 450):

OLD
```rust
    let r_area = plot_area(raster_card);
```
NEW
```rust
    // the raster's left gutter fits the group names ("Excitatory (E)" was cut to "Excitat…" in 48 px)
    let name_w = cx.model.pops.values().map(|p| ui.painter().layout_no_wrap(p.name.clone(), egui::FontId::new(11.5, theme::bold()), b.axis_text).size().x).fold(0.0, f32::max);
    let r_area = raster_area(raster_card, name_w);
```
(The row-label code at ~513 already derives its width from `r_area.left() - raster_card.left() - 10.0`; leave it.)

**D16** Replace the whole function `draw_x_axis_labeled` (lines ~261-276):

OLD
```rust
fn draw_x_axis_labeled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str) {
    let ticks = nice_ticks(xf.x0, xf.x1, 6);
    let step = if ticks.len() > 1 { ticks[1] - ticks[0] } else { 1.0 };
    let mut last_right = f32::NEG_INFINITY;
    for t in ticks {
        let x = xf.to_screen(t, xf.y0).x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], Stroke::new(1.0, b.plot_grid));
        let g = painter.layout_no_wrap(format_tick(t, step), egui::FontId::monospace(10.5), b.axis_text);
        let left = x - g.size().x / 2.0;
        if left > last_right + 4.0 && left + g.size().x <= area.right() + 6.0 {
            last_right = left + g.size().x;
            painter.galley(pos2(left, area.bottom() + 3.0), g, b.axis_text);
        }
    }
    painter.text(pos2(area.right(), area.bottom() + 14.0), egui::Align2::RIGHT_TOP, label, egui::FontId::proportional(11.0), b.axis_text);
}
```
NEW
```rust
fn draw_x_axis_labeled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str) {
    // The axis label ends 1 px above the card's 24 px bottom gutter, so its descenders are never clipped (review
    // D16); tick numbers that would run into it are skipped.
    let lg = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.0), b.axis_text);
    let label_left = area.right() - lg.size().x;
    let ticks = nice_ticks(xf.x0, xf.x1, 6);
    let step = if ticks.len() > 1 { ticks[1] - ticks[0] } else { 1.0 };
    let mut last_right = f32::NEG_INFINITY;
    for t in ticks {
        let x = xf.to_screen(t, xf.y0).x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], Stroke::new(1.0, b.plot_grid));
        let g = painter.layout_no_wrap(format_tick(t, step), egui::FontId::monospace(10.5), b.axis_text);
        let left = x - g.size().x / 2.0;
        if left > last_right + 4.0 && left + g.size().x <= area.right() + 6.0 && left + g.size().x <= label_left - 6.0 {
            last_right = left + g.size().x;
            painter.galley(pos2(left, area.bottom() + 3.0), g, b.axis_text);
        }
    }
    let label_top = area.bottom() + 23.0 - lg.size().y;
    painter.galley(pos2(label_left, label_top), lg, b.axis_text);
}
```

**D15** In `paint_figure`, block `// reference lines` (around 934-937):

OLD
```rust
        if !rl.label.is_empty() {
            let at = if rl.vertical { a + vec2(3.0, 2.0) } else { pos2(area.right() - 3.0, a.y - 2.0) };
            let al = if rl.vertical { egui::Align2::LEFT_TOP } else { egui::Align2::RIGHT_BOTTOM };
```
NEW
```rust
        if !rl.label.is_empty() {
            // vertical lines are labelled at their bottom end: the readout box (top left) never covers them (review D15)
            let at = if rl.vertical { pos2(a.x + 3.0, area.bottom() - 2.0) } else { pos2(area.right() - 3.0, a.y - 2.0) };
            let al = if rl.vertical { egui::Align2::LEFT_BOTTOM } else { egui::Align2::RIGHT_BOTTOM };
```
(The only vertical labelled lines are "Hopf ≈ …" in the bifurcation scan and "start" in the gating curves; both
bottoms are free in today's scenes.)

### 2.5 Palette, menus, small strings

**PAL** `crates/bionet-app/src/palette.rs`:
- line ~422 doc: OLD `/// One drag row (groups and electrodes). The name wraps to at most two lines. Returns (row response of the drag`
  NEW `/// One drag row (groups and electrodes). The name wraps to at most three lines. Returns (row response of the drag`
- line ~436 (in `fn row`): OLD
  `            job.wrap = egui::text::TextWrapping { max_width: label_w, max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };`
  NEW
  `            job.wrap = egui::text::TextWrapping { max_width: label_w, max_rows: 3, break_anywhere: false, overflow_character: Some('\u{2026}') };`
- line ~465 doc: OLD `/// One radio row (synapses and learning rules): a painted radio dot and a name that wraps to two lines.`
  NEW `/// One radio row (synapses and learning rules): a painted radio dot and a name that wraps to three lines.`
- line ~478 (in `fn synapse_row`): OLD
  `        job.wrap = egui::text::TextWrapping { max_width: (w - 24.0).max(10.0), max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };`
  NEW
  `        job.wrap = egui::text::TextWrapping { max_width: (w - 24.0).max(10.0), max_rows: 3, break_anywhere: false, overflow_character: Some('\u{2026}') };`

Why this and not shorter names or a wider column: display names are pinned in palette tests, lessons, guides and
batch 4's content; the column width is shared by the Sandbox/Analyze layout tests. Rows grow by one line only for
the long names (row height is measured per frame; `hidden_rows_keep_layout` stays valid).
Fallback (decided): if the new test `palette_names_are_not_cut` lists names, change both `max_rows: 3` to
`max_rows: 4` and rerun. If it still lists names, replace the test's `names` vector with exactly these eight names,
which must then pass, and report the remaining names: "Simple neuron (leaky integrate-and-fire)", "Izhikevich neuron
(many firing patterns)", "Neuron without leak (perfect integrator)", "Neuron with a soft threshold (quadratic)",
"Simple neuron, excitatory and inhibitory inputs", "Ion-channel neuron (Hodgkin-Huxley)", "Ion channels with
voltage held fixed (clamp)", "Two-variable spiking model (FitzHugh-Nagumo)".

**M1** `crates/bionet-app/src/menubar.rs`:
- line ~220: OLD `    dynamic!(Learn, "Quick tours", StandaloneLabs, always),` NEW `    dynamic!(Learn, "Extra labs", StandaloneLabs, always),`
- line ~364: OLD `            ui.label(crate::theme::muted("Short guided tours of BioNet itself, separate from the course.", &t).size(12.0));`
  NEW `            ui.label(crate::theme::muted("Hands-on labs that go with the course lessons. Each one stands on its own.", &t).size(12.0));`
  (the same sentence as the lesson picker, `lesson/panel.rs:186`)
- line ~369: OLD `                        (format!("Tour {}: {}{}", e.number, l.title, if done { " \u{2014} done" } else { "" }), true)`
  NEW `                        (format!("{}{}", l.title, if done { " \u{2014} done" } else { "" }), true)`
  (the picker lists extra labs by title, without numbers)
- line ~371: OLD `                    Err(_) => (format!("Tour {}", e.number), false),` NEW `                    Err(_) => (format!("Extra lab {}", e.number), false),`
  (same as `lesson/panel.rs:218`)

**M2/M3/M4/M5/C1/C2**: exactly as in the change table.

### 2.6 Guides (G, E33)

Edit with the Edit tool. "Line" is a hint; OLD is exact. Where a block is replaced, Read the given range first and
use its exact text as OLD (start and end lines are quoted).

#### docs/guide/student-guide.md

| # | line | OLD | NEW |
|---|---|---|---|
| S1 | 42 | `After that you see the lab with an empty canvas.` | `After that BioNet opens the **Learn** workspace: the course on the left, the Reference page on the right and **Start learning** in the middle of the empty canvas. The **Sandbox** workspace (**Ctrl+2**) is where you build your own networks. Its empty canvas looks like this:` |
| S2 | 44 | `![The empty lab: palette on the left, empty canvas with Start learning, Load demo network and Browse 85 examples, Inspector on the right, Scope plots at the bottom](img/lab-empty-canvas.png)` | `![The empty Sandbox: components on the left, the empty canvas with Start learning, Load demo network and Browse 90 examples, Inspector on the right, Scope plots at the bottom](img/lab-empty-canvas.png)` |
| S3 | 57 | `the workspace switcher (**Learn \| Lab \| Research**)` | `the workspace switcher (**Learn \| Sandbox \| Analyze**)` |
| S4 | 59 | `It is on in Research.` | `It is on in Analyze.` |
| S5 | 63-69 | the 7 menu rows (Read lines 63-69: first `\| **File** \| New, Open…, ...`, last `\| **Help** \| Keyboard and mouse…, ...`) | the 7 rows in block S5 below |
| S6 | 71 | `covers the lab, the **Simulation** menu` | `covers the canvas, the **Simulation** menu` |
| S7 | 73-87 | Read lines 73-87: first `### Workspaces: Learn, Lab and Research`, last `The Research workspace is for running careful experiments: ... explains its tabs.` | block S7 below |
| S8 | 251 | `**Learn → Stand-alone labs** has short labs outside the course; the course is the main way to learn.` | `**Learn → Extra labs** has hands-on labs that go with the course lessons; the course is the main way to learn.` |
| S9 | 255 | `**Learn → Glossary**, **Learn → Notes** and **Learn → Book map** open those pages` | `**Learn → Glossary**, **Learn → Notes** and **Learn → Progress** open those pages` |
| S10 | 259 | `- **Start the course** (later **Continue**) takes you to where you left off.` | `- **Start learning** (later **Continue learning**) takes you to where you left off.` |
| S11 | 261 | `- **Lessons**: units and lessons in book order, with page numbers and stars.` | `- **Lessons**: units and lessons in textbook order, numbered like 1.3, with stars.` |
| S12 | 262 | `- **Book map**: the book chapter by chapter, showing which sections you have done.` | `- **Progress**: the textbook chapter by chapter, showing which sections you have done.` |
| S13 | 294 | `draws your curve on top of the book's curve (book dashed, yours solid)` | `draws your curve on top of the published curve (published curve dashed, yours solid)` |
| S14 | 303 | `on the built-in practice engine.` | `on the built-in engine.` |
| S15 | 321 | `drag a neuron type from the palette onto the canvas` | `drag a component from the palette onto the canvas` |
| S16 | 325 | `![A demo network: an Input group connected to an excitatory group E and an inhibitory group I](img/inspector.png)` | `![The demo network: Random input drives Excitatory (E), which drives Inhibitory (I); the Inspector shows the selected group's parameters](img/inspector.png)` |
| S17 | 424 | `![Problems: "Link Input → E is faster than one time step" with Set the delay to 0.1 ms, Show me and Learn why](img/problems-panel.png)` | `![Problems: "Link Random input → Excitatory (E) is faster than one time step" with Set the delay to 0.1 ms, Show me and Learn why](img/problems-panel.png)` |
| S18 | 430 | `![Docs for the leaky integrate-and-fire neuron: What it does, Settings, How real is it?, Common mix-ups](img/docs-component.png)` | `![Docs for the Simple neuron (leaky integrate-and-fire): What it does, Parameters, How real is it?, Common mix-ups](img/docs-component.png)` |
| S19 | 447 | `![The "Save your changes?" prompt with Save, Don't save and Cancel](img/save-prompt.png)` | `![The prompt "Save … before starting a new network?" with Save, Don't save and Cancel](img/save-prompt.png)` |
| S20 | 453 | `![Settings: Theme (Dark, Light, System, High contrast), Text size, Reduce motion, autosave, Game features, Reset lesson progress](img/settings.png)` | `![Settings: Theme (Dark, Light, System, High contrast), Text size, Reduce motion, recovery copy, Workspace, window frame, Game features, Reset all progress and Advanced](img/settings.png)` |
| S21 | 458-463 | Read lines 458-463: first `- **Save my network automatically every 10 seconds**.`, last `- **Reset lesson progress…** forgets which lessons you finished. It asks first.` | block S21 below |
| S22 | 497 | `\| Ctrl+1 / Ctrl+2 / Ctrl+3 \| Learn / Lab / Research workspace \|` | `\| Ctrl+1 / Ctrl+2 / Ctrl+3 \| Learn / Sandbox / Analyze workspace \|` |

(In the table above `\|` stands for a literal `|` in the file.)

Block S5 (NEW for lines 63-69):
```markdown
| **File** | New, Open…, Open recent, Open example…, Save, Save as…, Export (spikes or traces as CSV, files for the command-line tool, sweep results as CSV), Document properties, Quit (Exit on Windows) |
| **Edit** | Undo, Redo, Delete, Select all, Flip selected groups, Tidy up network, Settings… |
| **View** | Workspace (Learn, Sandbox, Analyze), Zoom in and out, Fit everything, Reset view, Panels (show or hide Components, Side panel, Plots, Problems, Status bar; Reset side panel width), Keep plots scrolled to now |
| **Simulation** | Run / Pause, Step, Run the whole experiment, Rewind to start, Build / rebuild, Speed (1/10×, 1× (real time), 10×, As fast as possible), Time steps per press of Step…, Seed and time step, Engine (which engine runs, Use the built-in engine now, About the engines…) |
| **Tools** | Add instrument, Parameter sweep, Experiment log, and under **Advanced** the tools for component files in VS Code, Reload user components and Show drawing speed (frame time) |
| **Learn** | Course, World map (with the game on), Extra labs, Glossary, Notes, Progress, Profile… (with the game on), Teacher view (for instructors)… |
| **Help** | Keyboard and mouse…, Student guide, Teacher guide, Analyze workspace guide, Component docs, Recent messages…, Show the crash log, About BioNet |
```

Block S7 (NEW for lines 73-87):
```markdown
### Workspaces: Learn, Sandbox and Analyze

A workspace decides what the window shows at first. Nothing is hidden for good: every tool stays in the menus. Switch with the buttons at the top right, with **View → Workspace**, or with **Ctrl+1**, **Ctrl+2** and **Ctrl+3**. BioNet remembers your choice for next time.

| | **Learn** (Ctrl+1, the default) | **Sandbox** (Ctrl+2) | **Analyze** (Ctrl+3) |
|---|---|---|---|
| Left | The course map (Lessons, Progress, Glossary, Notes) | The palette, with a search box | The palette, with a search box |
| Right | Reference, Lesson, Inspector, Docs | Inspector, Docs | Inspector, Setup, Sweep, Log, Docs |
| Problems | Folded away | Open | Folded away (the counts stay visible) |
| Empty canvas | Start learning (later Continue learning) | Start learning, Load demo network, Browse examples | Open…, Open example…, Load demo network |
| Game banners | On (with the game on) | On | Off |

When you start a lesson from Sandbox or Analyze, BioNet switches to Learn. When you leave the lesson (or press **Back to the map** at the end), it takes you back to the workspace you came from.

The Analyze workspace is for running careful experiments: set the seed and the run length, play a protocol, sweep a parameter, keep a log and export the data. The **Analyze workspace guide** (**Help → Analyze workspace guide**) explains its tabs.
```

Block S21 (NEW for lines 458-463):
```markdown
- **Keep a recovery copy of my network every 10 seconds**: if BioNet closes unexpectedly, it offers this copy the next time it starts.
- **Workspace**: the workspace BioNet opens in (Learn, Sandbox or Analyze).
- **Use your computer's standard window frame instead of BioNet's own**: try this if you can't drag or resize the window. It takes effect after BioNet restarts.
- **Game features (stars, XP, badges and the world map)**: turn the game off if you only want the course and the Sandbox. (Your teacher may decide this for the class.)
- **Reset all progress…** forgets every lesson you finished. It asks first. Your notes and saved networks are kept.
- **Advanced (compute device, code editor)**: the compute device for the full engine (Automatic, CPU or GPU), used the next time BioNet starts; Automatic is right for almost everyone. **Code editor**: leave it empty and BioNet looks for VS Code by itself, or type the full path of the program that should open component files.
```

#### docs/guide/research-guide.md

| # | line | OLD | NEW |
|---|---|---|---|
| R1 | 1 | `# BioNet research guide` | `# BioNet Analyze workspace guide` |
| R2 | 148 | `(\`bionet-ref\` is the practice engine, \`bionet-julia\` the full engine)` | `(\`bionet-ref\` is the built-in engine, \`bionet-julia\` the full engine)` |
| R3 | 223-224 | `It is greyed out when the practice` + newline + `   engine runs the sweep, because the practice engine runs one point at a time.` | `It is greyed out when the built-in` + newline + `   engine runs the sweep, because the built-in engine runs one point at a time.` |
| R4 | 242 | `The practice engine is used when it can run every component of the network;` | `The built-in engine is used when it can run every component of the network;` |
| R5 | 267-270 | the four lines below (OLD) | the four lines below (NEW) |

R5 OLD:
```markdown
- the engine and its version (*Practice engine* is the built-in one used when the full engine is missing; *Full
  engine* is BioNet's complete simulator, which runs on Julia),
- the compute device: *CPU (practice engine)* for the practice engine; for the full engine *Compute device: auto,
  CPU or GPU (graphics card)*, as chosen in Settings, which applies the next time BioNet starts,
```
R5 NEW:
```markdown
- the engine and its version (*Built-in engine* is the small simulator used when the full engine is missing;
  *Full engine* is BioNet's complete simulator, which runs on Julia),
- the compute device: *CPU (built-in engine)* for the built-in engine; for the full engine *Compute device: auto,
  CPU or GPU (graphics card)*, as chosen in Settings > Advanced, which applies the next time BioNet starts,
```

#### docs/guide/install-and-troubleshooting.md

| # | line | OLD | NEW |
|---|---|---|---|
| I1 | 9 | `3. [Engines: Julia and the practice engine](#3-engines-julia-and-the-practice-engine)` | `3. [Engines: the full engine and the built-in engine](#3-engines-the-full-engine-and-the-built-in-engine)` |
| I2 | 27 | `"Without Julia, BioNet runs on its built-in practice engine: the simple neurons work, many course experiments are read-only."` | `"Without Julia, BioNet runs on its built-in engine: the simple neurons work, many course experiments are read-only."` |
| I3 | 37 | `The first start can take up to a minute while Julia gets ready", with Continue without waiting](img/splash.png)` | `The first start can take up to a minute while the full engine loads", with Continue without waiting](img/splash.png)` |
| I4 | 39 | `On start, BioNet launches its Julia engine in the background.` | `On start, BioNet launches its full engine (Julia) in the background.` |
| I5 | 42 | `- If the engine has not answered after about 8 seconds, the top bar offers **Use the practice engine now**.` | `- If the engine has not answered after about 8 seconds, the splash screen and the top bar offer **Use the built-in engine now** (also in **Simulation → Engine**).` |
| I6 | 43 | `BioNet switches to the practice engine by itself and tells you so.` | `BioNet switches to the built-in engine by itself and tells you so.` |
| I7 | 45 | `![The top bar while the engine starts: "Starting engine…" and "Use the practice engine now"](img/engine-hung.png)` | `![The top bar while the engine starts: "Starting engine…" and "Use the built-in engine now"](img/engine-hung.png)` |
| I8 | 47-70 | Read lines 47-70: first `## 3. Engines: Julia and the practice engine`, last `To force an engine for testing, start BioNet with ...` | block I8 below |
| I9 | 74 | `"The experiments in this lesson need BioNet's full engine, which is not running on this computer. You can read everything, look at the figures and play with the widgets."` | `"Reading mode. This lesson's experiments need BioNet's full engine, and it is not running on this computer. You can still read every page, look at the figures and move the widget sliders."` |
| I10 | 77 | `run a simpler model neuron on the practice engine instead` | `run a simpler model neuron on the built-in engine instead` |
| I11 | 133 | `- The practice engine cannot run your own components. Use the full Julia engine.` | `- The built-in engine cannot run your own components. Use the full engine (Julia).` |
| I12 | 140 | `**The engine pill says "Practice engine"**` | `**The engine pill says "Built-in engine"**` |
| I13 | 141 | `or **Use the practice engine now** for simple lessons.` | `or **Use the built-in engine now** for simple lessons.` |
| I14 | 144 | `The practice engine is running. Use **Open Reference**` | `The built-in engine is running. Use **Open Reference**` |
| I15 | 153 | `the script still starts BioNet, on the practice engine.` | `the script still starts BioNet, on the built-in engine.` |
| I16 | 179 | `falling back to the practice engine).` | `falling back to the built-in engine).` |

Block I8 (NEW for lines 47-70):
```markdown
## 3. Engines: the full engine and the built-in engine

BioNet has two simulation engines:

| | Full engine (Julia) | Built-in engine |
|---|---|---|
| Needs | Julia 1.13 (bundled or installed) | nothing |
| Models | every component: Hodgkin-Huxley, cables, compartments, plasticity rules, dynamical systems, your own `.bn` components | the core models: leaky integrate-and-fire, Poisson input, exponential conductance synapse and its STDP version |
| Speed | multi-threaded; optional GPU | single-threaded, fine for small networks |
| Engine pill (top right) | **Full engine** (green) | **Built-in engine** (blue) |

The built-in engine follows the same step rules as the full engine for the shared models, so results for those models agree exactly.

**When BioNet falls back to the built-in engine**, it shows a note that stays until you close it: "The full engine (Julia) is not running, so BioNet is using its built-in engine. Simple neurons work; some components are greyed out until the full engine runs." Click the blue **Built-in engine** pill (or **Simulation → Engine → About the engines…**) to open the Engine window. Its **Details** give the reason:

- "The full engine's files (the engine-julia folder) were not found next to BioNet, so BioNet is using its built-in engine. Reinstall BioNet with the standard installer to get the full engine." (the installation has no `engine-julia` folder and `BIONET_ROOT` does not point to one)
- "Julia was not found on this computer (…), so BioNet is using its built-in engine. Install BioNet with the standard installer, which includes Julia, or see Help > Student guide." (the engine folder is there, but Julia could not be started; the brackets name the program BioNet tried)
- "The Julia engine stopped (…), so BioNet is using its built-in engine. Restart BioNet to try the full engine again." (the reason from Julia is shown in the brackets)
- "The full engine did not start within a minute, so BioNet is using its built-in engine. Restart BioNet to try the full engine again."
- "BioNet is using its built-in engine, as you asked. Restart BioNet to use the full engine again." (after **Use the built-in engine now**)

![Toast messages, including the blue built-in engine message](img/toasts.png)

To force an engine for testing, start BioNet with `--engine julia` (default; falls back when Julia is missing), `--engine ref` (built-in engine only) or `--engine mock` (a test engine with made-up neurons; lessons do not run on it).
```
(The five quotes are copied from `hostclient.rs` constants `NO_ENGINE_FOLDER_TEXT`, `stopped_text`, `TIMEOUT_TEXT`,
`ASKED_TEXT`; the note is `FALLBACK_NOTICE`. Before saving, open `hostclient.rs` lines 8-35 and confirm each quote
matches word for word; fix the guide, never the code.)

#### docs/guide/teacher-guide.md

| # | line | OLD | NEW |
|---|---|---|---|
| TG1 | 27 | `The first start of the Julia engine takes up to a minute.` | `The first start of the full engine takes up to a minute.` |
| TG2 | 28 | `It should say **Julia engine**. If it says **Practice engine**, see` | `It should say **Full engine**. If it says **Built-in engine**, see` |
| TG3 | 49 | `Open it from **Help → Teacher view…** in the top bar` | `Open it from **Learn → Teacher view (for instructors)…** in the menu row` |
| TG4 | 156 | `means the lesson runs on the Julia engine.` | `means the lesson runs on the full engine (Julia).` |

#### docs/guide/README.md

| # | line | OLD | NEW |
|---|---|---|---|
| RM1 | 44 | `it then uses the practice engine (below).` | `it then uses the built-in engine (below).` |
| RM2 | 53 | `BioNet runs its built-in **practice engine**:` | `BioNet runs its **built-in engine**:` |
| RM3 | 68 | `installers, Julia, the practice engine, GPU, common problems.` | `installers, Julia, the built-in engine, GPU, common problems.` |

#### docs/guide/architecture.md (same length on purpose: line 13 is inside a box drawing)

| # | line | OLD | NEW |
|---|---|---|---|
| A1 | 13 | `in process: the "practice engine")` | `in process: the "built-in engine")` |
| A2 | 22 | `inside the app, the practice engine.` | `inside the app, the built-in engine.` |
| A3 | 64 | `This is what makes the practice engine a faithful fallback` | `This is what makes the built-in engine a faithful fallback` |
| A4 | 123 | `(Julia optional: without it the practice engine runs)` | `(Julia optional: without it the built-in engine runs)` |

Not edited (decided): captions of guide images that are **not** regenerated in section 5 keep describing their
(old) picture, except I7 (engine name). `docs/companion/` is not read by the app: not edited.
`tutorial/glossary.json` keeps the alias "practice engine" (it lets the glossary find old wording).

---

## 3. New and updated tests

Updated (exact edits in section 1/2): `research::status::tests::plain_status_items` (E5), `research::log::tests::log_lines_are_plain`
(E7, E8), `research::tests::{one_log_entry_per_run_and_sidecar_round_trip, sweep_on_practice_engine_gives_n_points_and_a_spec, status_bar_shows_built_numbers}`
(E9-E12), `problems::tests::p008_p009` (E18), `lesson::text::tests::place_labels` (T1), `titlebar::...::lesson_title_in_the_bar` (T3).

New:

**N1** `crates/bionet-app/src/splash.rs`, test `engine_names_are_one_pair`: after its `for s in [PILL_TIP_STARTING, ...] { ... }`
loop (before the test's closing `}`), add:
```rust
        // one name for the built-in engine everywhere: status bar and log, Problems, sweeps, lessons (integration pass)
        assert_eq!(crate::research::status::engine_display_name("bionet-ref"), BUILTIN_NAME);
        assert_eq!(crate::research::status::engine_display_name("bionet-julia"), FULL_NAME);
        assert!(!crate::hostclient::is_fallback_text(crate::problems::PRACTICE_WHY), "the Problems text is not a fallback notice");
        for s in [crate::problems::PRACTICE_WHY, crate::tutorial::avail::PRACTICE_CALLOUT, crate::tutorial::avail::READ_ONLY_CALLOUT, crate::tutorial::avail::READ_ONLY_TOAST] {
            assert!(!s.to_lowercase().contains("practice engine"), "{s}");
        }
        for parts in [vec![], vec!["A".to_string()], vec!["A".to_string(), "B".to_string()]] {
            let t = crate::instruments::no_engine_text(&parts);
            assert!(!t.to_lowercase().contains("practice engine"), "{t}");
        }
```

**N2** `crates/bionet-app/src/docs_panel.rs`, `mod tests`: directly after test `labels_for_known_cases` (whose last line is
`        assert_eq!(param_label("user.thing", &d), "Quality factor");` then `    }`), add:
```rust

    /// Integration pass: three labels where the generic table named the wrong quantity (docs/usability/param-labels.md).
    #[test]
    fn labels_follow_the_component_meaning() {
        assert_eq!(friendly_param("book.alpha_curr", "tau_syn"), "Time to peak");
        assert_eq!(friendly_param("book.stp_tm", "w0"), "Maximum weight");
        assert_eq!(friendly_param("book.nmda_cond", "w0"), "Weight");
        assert_eq!(friendly_param("bionet.exp_cond", "tau_syn"), "Synapse fade time");
        assert_eq!(friendly_param("book.bcm", "w0"), "Starting weight");
    }
```

**N3** `crates/bionet-app/src/plots.rs`, `mod tests` (starts at `#[cfg(test)]` ~1072): add as the last test, directly after
`fn voltage_empty_text_when_focused() { ... }`:
```rust

    #[test]
    fn raster_gutter_fits_group_names() {
        assert_eq!(raster_gutter(20.0, 500.0), 58.0);
        assert_eq!(raster_gutter(85.0, 500.0), 101.0);
        assert_eq!(raster_gutter(400.0, 500.0), 150.0);
        assert_eq!(raster_gutter(85.0, 100.0), 58.0);
    }
```

**N4** `crates/bionet-app/src/plots.rs`: append at the very end of the file:
```rust

#[cfg(all(test, feature = "mock"))]
mod scope_layout_tests {
    /// Review D16: the time-axis label "t (ms)" of both Scope cards is drawn whole (not cut by the card's clip).
    #[test]
    fn time_label_fits_inside_the_scope_cards() {
        let h = crate::shot::build_scene_themed("ws_lab", crate::theme::ThemeChoice::Dark).unwrap();
        let mut found = 0;
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                if t.galley.text() == "t (ms)" {
                    let r = egui::Rect::from_min_size(t.pos, t.galley.size());
                    assert!(r.max.y <= c.clip_rect.max.y + 0.5, "\"t (ms)\" is cut: text {r:?}, clip {:?}", c.clip_rect);
                    found += 1;
                }
            }
        }
        assert_eq!(found, 2, "one time label per Scope card");
    }

    /// Integration pass: the raster's row labels show the whole group names of the demo (no "Excitat…").
    #[test]
    fn raster_group_names_are_not_cut() {
        let h = crate::shot::build_scene_themed("ws_lab", crate::theme::ThemeChoice::Dark).unwrap();
        let mut cut = Vec::new();
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let s = t.galley.text();
                if ["Random input", "Excitatory (E)", "Inhibitory (I)"].contains(&s) && t.galley.elided {
                    cut.push(s.to_string());
                }
            }
        }
        assert!(cut.is_empty(), "raster names shortened with an ellipsis: {cut:?}");
    }
}
```
(`epaint::Galley::elided` exists in epaint 0.37.0, checked.)

**N5** `crates/bionet-app/src/instruments/shots.rs`, `mod tests`: add after test `space_time_400`:
```rust

    /// Review D15: the "Hopf ≈ …" labels at the dashed lines are not under the readout box (top left of the plot).
    #[test]
    fn hopf_labels_clear_of_the_readout() {
        let s = scene_spec("instr_bifurcation").unwrap();
        let mut panel = InstrumentPanel::new(s.spec.clone());
        let colors = BTreeMap::new();
        let mut stage = Stage::new(ThemeChoice::Dark, 1200.0, 700.0);
        for _ in 0..3 {
            stage.frame(|ui| {
                let env = Env { data: &s.data, models: &s.models, sweep: s.sweep.as_ref(), refs: &s.refs, pop_colors: &colors };
                panel.show(ui, Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)), &env, 1);
            });
        }
        let mut readout: Option<Rect> = None;
        let mut labels = Vec::new();
        for c in &stage.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let r = Rect::from_min_size(t.pos, t.galley.size());
                let text = t.galley.text();
                if text.starts_with("Hopf point") {
                    readout = Some(readout.map_or(r, |o| o.union(r)));
                } else if text.starts_with("Hopf \u{2248}") {
                    labels.push((text.to_string(), r));
                }
            }
        }
        let box_r = readout.expect("readout lines");
        assert!(labels.len() >= 2, "{labels:?}");
        for (text, r) in labels {
            assert!(!r.intersects(box_r), "{text} at {r:?} is under the readout {box_r:?}");
        }
    }
```
If `vec2` is not in scope there, write `egui::vec2`; if `InstrumentPanel`/`Env` are not in scope, copy the `use`
lines that `render_scene` relies on (they are at the top of `instruments/shots.rs`) into the test with full paths.

**N6** `crates/bionet-app/src/palette.rs`, `mod headless_tests`: after test `palette_shows_the_new_groups`, add:
```rust

    /// Integration pass: no palette name ends in an ellipsis at the default palette width (names wrap to three lines).
    #[test]
    fn palette_names_are_not_cut() {
        let mut h = Headless::new();
        h.set_height(4000.0);
        h.frames(8);
        let names: Vec<&str> = super::DISPLAY_NAMES.iter().map(|(_, d)| *d).collect();
        let mut cut = Vec::new();
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                if t.galley.elided && names.contains(&t.galley.text()) {
                    cut.push(t.galley.text().to_string());
                }
            }
        }
        assert!(cut.is_empty(), "palette names cut: {cut:?}");
    }
```
(See the decided fallback in 2.5 PAL if it fails.)

**N7** `crates/bionet-app/src/menubar.rs`, test module: after test `developer_tools_live_in_the_advanced_submenu`, add:
```rust

    #[test]
    fn learn_menu_uses_the_course_words() {
        assert!(MENU.iter().any(|s| s.menu == Menu::Learn && s.sub == "Extra labs"), "Learn > Extra labs");
        assert!(MENU.iter().any(|s| s.menu == Menu::Learn && s.label == "Progress"), "Learn > Progress");
        for s in MENU {
            for bad in ["Quick tours", "Textbook map", "Tour "] {
                assert!(!s.label.contains(bad) && !s.sub.contains(bad), "{:?} / {:?} contains {bad:?}", s.sub, s.label);
            }
        }
    }
```

---

## 4. Ordered steps (each ends with a dn1 verification)

Verification template (VERIFY with FILTERS):
```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app FILTERS --no-fail-fast 2>&1 | tail -40
EOF
```
(`dn1-build check` syncs the tree and runs `cargo check --workspace --all-targets`; fix every error from that one
run before running tests. Summarize failures; do not paste whole logs.)

**Step 1 - engine naming in code (E1-E24, N1).** Apply E1-E24 and N1. VERIFY with FILTERS =
`splash:: research:: problems:: hostclient:: instruments:: palette::tests refclient`

**Step 2 - title bar (T1-T3).** VERIFY with FILTERS = `titlebar:: lesson::text:: filemenu::`

**Step 3 - parameter labels (P1, N2).** Apply P1 and N2. VERIFY with FILTERS = `docs_panel::`
Then, read-only and locally (no build needed): save Appendix A's script as `cmp_labels.py` in your scratchpad
directory (never in the repo) and run `python3 -I <scratchpad>/cmp_labels.py /mnt/c/code/BioNet | head -1`.
Expected: `rows=466 same=197 diff=269 fallback=0`.

**Step 4 - plots (D15, D16, R1, N3-N5).** VERIFY with FILTERS = `plots:: instruments::shots instruments::phase`

**Step 5 - palette, menus, small strings (PAL, M1-M5, C1, C2, N6, N7).** VERIFY with FILTERS =
`palette:: menubar:: settings:: instruments::overlay instruments::compute tutorial::widgets polish_shots::tests::one_primary_entry_point`

**Step 6 - content, guides, installer, scripts (E25-E33, G, P2).** Edit the JSON files with the Edit tool only
(keep them valid JSON; the three edits are inside existing strings). VERIFY with FILTERS =
`tutorial::practice docs_panel::tests::lesson_controls_have_labels lesson::playthrough`

**Step 7 - full suite and clippy (once, concurrently).**
```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-test nice -n 19 cargo nextest run -p bionet-app --no-fail-fast > /tmp/uxi-tests.log 2>&1; echo "tests exit $?" >> /tmp/uxi-tests.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy nice -n 19 cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > /tmp/uxi-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/uxi-clippy.log) &
wait
tail -3 /tmp/uxi-clippy.log
grep -E "^warning|^error" /tmp/uxi-clippy.log | head -30
grep -E "FAIL|panicked|SIGSEGV" /tmp/uxi-tests.log | head -40
tail -5 /tmp/uxi-tests.log
EOF
```
Run without Julia variables (do not set `BIONET_JULIA`). Fix every clippy warning in lines this pass touched and
every failing test, then rerun only what failed with the VERIFY template.

**Step 8 - screenshots and guide images (section 5).**

**Step 9 - final greps (DoD 3-5).**

---

## 5. Screenshots to regenerate and look at; guide images

### 5.1 Render on dn1 and copy back
```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo build -p bionet-app --quiet
B=~/code/targets/BioNet-test/debug/bionet-app
O=~/code/BioNet/.scratch/screenshots/ux-integration
mkdir -p $O/light
for s in empty ws_lab ws_lab_1180 ws_research ws_research_1180 docs toasts engine_builtin splash settings save_prompt inspector tidy problems high_contrast hud lesson lesson_picker gallery; do
  $B --headless --shot $s --theme dark --out-dir $O || echo "FAILED $s"
done
$B --headless --shot settings --theme light --out-dir $O/light || echo "FAILED settings light"
$B --headless --shot instr_all --theme both --out-dir $O/instr || echo "FAILED instr_all"
EOF
mkdir -p /mnt/c/code/BioNet/.scratch/screenshots/ux-integration && rsync -a dn1:code/BioNet/.scratch/screenshots/ux-integration/ /mnt/c/code/BioNet/.scratch/screenshots/ux-integration/
```
Every scene must print `ok`. A `FAILED … missing text` line means a broken label or a wrong expected text: fix the
label (expected texts in the shared files must not change). If `instr/dark` does not exist, find where
`--theme both` wrote the files and use that path below.

### 5.2 Look at each PNG with the Read tool

| scene | check |
|---|---|
| ws_lab | Palette: "Simple neuron (leaky integrate-and-fire)" and "Izhikevich neuron (many firing patterns)" shown whole on up to three lines, no "…" in any visible palette name; rows do not overlap. Raster row labels read "Random input", "Excitatory (E)", "Inhibitory (I)" in full; the raster plot starts further right than before but its first tick "0" is visible. "t (ms)" at the bottom right of both Scope cards is whole (descenders of "(ms)" visible) and no tick number overlaps it. |
| ws_lab_1180 | same palette and raster checks at 1180 px; if a group name still needs "…" because of the 30 % cap, note it (allowed). |
| ws_research, ws_research_1180 | Switcher "Learn \| Sandbox \| Analyze"; tabs "Inspector, Setup, Sweep, Log, Docs"; status bar first items "mock 0.1.0 · Compute device: auto" (mock engine); raster labels whole. |
| docs | Palette long names in NEURONS: DETAILED ("Ion-channel neuron (Hodgkin-Huxley)", "Ion channels with voltage held fixed (clamp)", "Two-variable spiking model (FitzHugh-Nagumo)") whole. Docs page unchanged. |
| toasts, engine_builtin | Wording "built-in engine" / "Built-in engine" only; no "practice". |
| empty, splash, settings, save_prompt, inspector, tidy, problems, high_contrast, gallery | Same as before this pass except the palette wrapping and the raster gutter; nothing overlaps. |
| hud | Title bar reads "Extra lab · The membrane as an RC circuit, then threshold: the LIF" (may end in "…" at the right); the lesson card overline still "EXTRA LAB · STEP 12 OF 13". |
| lesson | Title bar starts "Extra lab · Meet BioNet". |
| lesson_picker | Heading "Extra labs"; unchanged otherwise. |
| instr/dark/instr_bifurcation | Both "Hopf ≈ -1.4" and "Hopf ≈ -0.35" labels at the **bottom** of their dashed lines, fully readable, not under the readout box; "x" axis label whole. |
| instr/dark/instr_gating | "start" label at the bottom of its dashed line, not on top of a curve. |
| instr/dark/* (all 13) | x-axis label (e.g. "time between spikes (ms)") whole; at least 3 tick numbers remain on every x axis. |

If a check fails, fix it within this pass's edits and render again.

### 5.3 Update guide images that have an exact scene (256-colour PNG, same names)
```bash
ssh dn1 'bash -s' <<'EOF'
cd ~/code/BioNet/.scratch/screenshots/ux-integration
mkdir -p guide-img/light
python3 - <<'PY'
from PIL import Image
def q(src, dst):
    Image.open(src).convert("RGB").quantize(256).save(dst)
app = {"splash": "splash", "empty": "lab-empty-canvas", "toasts": "toasts", "settings": "settings",
       "save_prompt": "save-prompt", "inspector": "inspector", "tidy": "tidy", "problems": "problems-panel",
       "docs": "docs-component", "high_contrast": "high-contrast", "gallery": "examples-gallery"}
for src, dst in app.items():
    q(f"{src}.png", f"guide-img/{dst}.png")
q("light/settings.png", "guide-img/light/settings.png")
instr = {"instr_bifurcation": "instrument-bifurcation", "instr_overlay": "instrument-book-overlay", "instr_difference": "instrument-difference",
         "instr_fi": "instrument-fi-curve", "instr_gating": "instrument-gating", "instr_isi": "instrument-isi-histogram",
         "instr_phase_fhn": "instrument-phase-plane-fhn", "instr_app": "instrument-phase-plane-in-app", "instr_profile": "instrument-profile",
         "instr_rate": "instrument-psth", "instr_space_time": "instrument-space-time", "instr_weights": "instrument-weights"}
for src, dst in instr.items():
    q(f"instr/dark/{src}.png", f"guide-img/{dst}.png")
q("instr/light/instr_fi.png", "guide-img/light/instrument-fi-curve.png")
PY
EOF
rsync -a dn1:code/BioNet/.scratch/screenshots/ux-integration/guide-img/ /mnt/c/code/BioNet/docs/guide/img/
```
Then Read `docs/guide/img/lab-empty-canvas.png`, `inspector.png`, `problems-panel.png`, `docs-component.png`,
`settings.png` and `toasts.png` once each and confirm the captions edited in 2.6 (S2, S16, S17, S18, S20, I8 toast
caption) describe them. If the example count on lab-empty-canvas is not 90, change "Browse 90 examples" in S2 to the
number shown.

### 5.4 Guide images that stay stale (no exact `--shot` scene, or content not verified); not regenerated

Show the pre-workspace top bar ("Extra labs | Course | Play") or old wording. Listed for a later pass:
`engine-hung.png` (needs the 8 s fallback offer; only the test-only polish scene draws it), `file-menu.png`,
`edit-menu.png`, `keyboard-help.png`, `open-window.png`, `link-inspector.png` (shows "Synapse fade time" and the old
group names), `flip.png`, `zoomed-in-neurons.png` (candidate scene `canvas_close`, content not verified),
`raster-and-voltage.png` and `light/raster-and-voltage.png` (candidate `plots`, not verified), `add-instrument-menu.png`
(no scene draws the open menu), `course-map.png` and `course-book-map.png` (show "Start the course", "Book map"; only
test-written `tut_course_map`/`tut_book_map` scenes), `glossary.png`, `notes.png`, `reference-*.png`,
`explain-equation.png` (+light), `figure-reproduce.png`, `reading-mode.png`, `practice-version.png` (tutorial
test scenes only), `lesson-first-steps.png`, `lesson-challenge.png`, `lesson-experiment-checked.png`,
`lesson-complete.png`, `lesson-hint.png`, `lesson-level-strip.png` (candidate scenes `lesson`, `hud`, `experiment`,
`celebration`, content not verified), and the game images (`map-*.png`, `badge-cabinet.png`, `boss-defeated.png`,
`daily-practice.png`, `level-card-suggested-later.png`, `minigame-put-in-order.png`, `profile-*.png`,
`teacher-*.png`, `class-board.png`, `light/map-cortex-city.png`; `game_*` scenes exist, mapping not verified).

---

## 6. Definition of done

1. `dn1-build check` clean; full `bionet-app` suite passes (step 7); `cargo clippy -p bionet-app --all-targets
   --no-deps` has no warning in lines this pass touched.
2. Every row of the change table applied; tests N1-N7 exist and pass; no edit in `hostclient.rs`, `shot.rs`,
   `polish_shots.rs`, `tutorial/shots.rs`.
3. `cd /mnt/c/code/BioNet && grep -rnIi "practice engine" crates/bionet-app/src docs/guide installer scripts tutorial | grep -vE '^[^:]+:[0-9]+:\s*//'`
   prints exactly these lines and nothing else (the first three are assertion messages, the fourth is the menubar
   test's list of forbidden words, the last two are the glossary alias):
   `crates/bionet-app/src/menubar.rs:…: for bad in [… "practice engine" …]`,
   `crates/bionet-app/src/research/tests.rs:…: … "the demo sweeps on the practice engine");`,
   `crates/bionet-app/src/tutorial/shots.rs:…: … "the R0 welcome lesson starts on the practice engine");`,
   `crates/bionet-app/src/tutorial/practice.rs:…: … "{id}/{}: the experiment did not start on the practice engine" …`,
   `tutorial/glossary.json:…: "practice engine"`, `tutorial/schema/tools/ux4_glossary.py:…`.
4. `grep -rnE "Learn \| Lab|\*\*Lab\*\*|\*\*Research\*\*|Research workspace|Lab or Research|Stand-alone labs|Quick tours|Textbook map|Research guide" docs/guide crates/bionet-app/src | grep -vE '^[^:]+:[0-9]+:\s*//'`
   prints nothing. (Code comments that still say "Research workspace", e.g. `research/status.rs:1`,
   `research/mod.rs:142`, `research/tests.rs:250`, are filtered out on purpose and stay unchanged.)
5. `grep -rn "Textbook curve\|textbook curves" crates/bionet-app/src` prints nothing.
6. Appendix A script prints `rows=466 same=197 diff=269 fallback=0` as its first line.
7. The screenshots of 5.2 were rendered and looked at; the guide images of 5.3 replaced and their captions checked.
8. Report: the step results, anything that needed the decided fallbacks (2.5 PAL, 5.3 example count), and any
   check of 5.2 that could not be met.

---

## 7. Risks

1. **Raster gutter (R1)** moves the raster plot's left edge. Clicks on the raster map through the same `rxf`, so
   selection stays correct; no test clicks raster coordinates (checked: no `click` in plots/polish/shot tests on
   the raster). If a layout test measures the raster area, report it; do not change the 30 % cap.
2. **x-axis label (D16)** can drop the rightmost tick number when the axis label is long. Accepted; check 5.2 asks for
   at least 3 ticks.
3. **Palette 3 lines** makes some rows taller; `palette_shows_the_new_groups` and `hidden_rows_keep_layout` are
   height-agnostic. The decided fallback is in 2.5.
4. **Title text** now includes the lesson title; long titles are shortened by the title bar's own `plan()` with "…"
   (tooltip has the full text). `project_name_is_painted_in_the_bar` uses a document, not a lesson: unaffected.
5. **Engine strings**: only display strings change; stored data keeps raw ids (`bionet-ref`), the log maps them at
   display time, so old logs read correctly. `PRACTICE_WHY` deliberately avoids the fallback marker (N1 asserts it).
6. **Guide edits**: block replacements must match exactly; read the range first. Anchors: only the install guide
   TOC link (I1) points to a renamed heading; the student guide has no link to "Workspaces: …".
7. **Practice JSON**: the edits are inside string values; a broken quote would fail `tutorial::practice` and
   `lesson_controls_have_labels` in step 6.

---

## 8. Backlog (not done in this pass)

- Title bar: show the step ("Step 3 of 7") or unit in the title-bar tooltip (the title itself now shows "Lesson 1.3 · title").
- Settings: "(restart BioNet to apply)" next to settings whose saved value differs from the running one (window
  frame, compute device) (review D18).
- Settings > Appearance: "Plot text size" (100-200 %) feeding the FontIds in `paint_figure` and `card_frame` (review D18).
- Parameter labels: batch 1's plain labels differ from review E's vocabulary for three common parameters
  (`e_rev` "Synapse target voltage" vs "reversal potential", `delay` "Travel time" vs "delay", `i_e` "Steady push
  (input current)" vs "input current"); changing them touches `links.rs` pins and lesson texts.
- Lesson panel shows "EXTRA LAB" twice for extra labs (world chip line and the overline).
- Scope legend wrapping instead of "+N more" (review D16).
- Regenerate the stale guide images of 5.4 once scenes exist (or their content is verified).

---

## Appendix A: label comparison (method, script, conflicts)

Method: parse `IZHIKEVICH`, `special_label`, `cable_label` and `common_label` from `docs_panel.rs` with regular
expressions and evaluate them in the same order as `table_label` (special, cable, common); parse every
`**component**` heading and `| \`param\` | label | unit |` row of `param-labels.md` (the cable heading names two
components; `segK_`/`injJ_` rows are tested as `seg1_`/`inj1_`); compare labels case-insensitively. Save the script
to your scratchpad (not the repo) and run `python3 -I <scratchpad>/cmp_labels.py /mnt/c/code/BioNet`.

```python
#!/usr/bin/env python3
"""Compare docs_panel.rs label tables (batch 1) with docs/usability/param-labels.md (batch 5). Read-only.
usage: python3 -I cmp_labels.py /mnt/c/code/BioNet"""
import re, sys, os
root = sys.argv[1]
src = open(os.path.join(root, 'crates/bionet-app/src/docs_panel.rs'), encoding='utf-8').read()
def body(fn):
    i = src.index('fn ' + fn + '(')
    j = src.index('_ => return None', i)
    return src[i:j]
IZH = re.search(r'const IZHIKEVICH: \[&str; \d+\] = \[([^\]]*)\]', src).group(1)
IZH = re.findall(r'"([^"]+)"', IZH)
special = []  # (comps or None, name, guard, label)
for m in re.finditer(r'^\s*\((.*?)\)\s*(if [^=]*?)?=>\s*"([^"]*)"', body('special_label'), re.M):
    pat, guard, label = m.group(1), (m.group(2) or '').strip(), m.group(3)
    left, name = pat.rsplit(',', 1)
    name = name.strip().strip('"'); left = left.strip()
    comps = None if left in ('_', 's') else re.findall(r'"([^"]+)"', left)
    special.append((comps, name, guard, label))
common = dict(re.findall(r'^\s*"([^"]+)"\s*=>\s*"([^"]*)"', body('common_label'), re.M))
cb = src[src.index('fn cable_label('):src.index('fn common_label(')]
segw = dict(re.findall(r'"([^"]+)" => "([^"]*)"', cb))
injw = dict(re.findall(r'"([^"]+)" => format!\("([^"]*)"', cb))
def cable(name):
    m = re.fullmatch(r'(seg|inj)(\d+)_(.+)', name)
    if not m: return None
    kind, k, f = m.groups()
    if kind == 'seg':
        return f'Segment {k}: {segw[f]}' if f in segw else None
    return injw[f].replace('{k}', k) if f in injw else None
def label(comp, name):
    c = comp.rsplit('.', 1)[-1]
    for comps, n, guard, lab in special:
        if n != name: continue
        if guard == 'if izh' and c not in IZH: continue
        if guard.startswith('if s.starts_with') and not c.startswith(re.search(r'"([^"]+)"', guard).group(1)): continue
        if comps is not None and c not in comps: continue
        return lab, 'special'
    x = cable(name)
    if x: return x, 'cable'
    if name in common: return common[name], 'common'
    return None, 'fallback'
md = open(os.path.join(root, 'docs/usability/param-labels.md'), encoding='utf-8').read()
rows = []
comps = []
for line in md.splitlines():
    m = re.match(r'\*\*([\w.]+)(?: and ([\w.]+))?\*\*', line)
    if m:
        comps = [x for x in m.groups() if x]; continue
    m = re.match(r'\| `([^`]+)` \| ([^|]+?) \| ([^|]*?) \|$', line)
    if m and comps:
        for c in comps: rows.append((c, m.group(1), m.group(2), m.group(3)))
same = diff = fb = 0
out = []
for c, p, lab5, unit in rows:
    pp = p.replace('segK', 'seg1').replace('injJ', 'inj1')
    lab1, src1 = label(c, pp)
    l5 = lab5.replace('Segment K', 'Segment 1').replace('Injection J', 'Injection 1')
    if lab1 is None: fb += 1; out.append(('FALLBACK', c, p, '-', lab5)); continue
    if lab1.lower() == l5.lower(): same += 1
    else: diff += 1; out.append(('DIFF', c, p, f'{lab1} [{src1}]', lab5))
print(f'rows={len(rows)} same={same} diff={diff} fallback={fb}')
for o in out: print('\t'.join(o))
```

Result before this pass: `rows=466 same=194 diff=272 fallback=0`; after P1: `rows=466 same=197 diff=269 fallback=0`.

Reason codes: **W** = wording only; batch 1's label is shipped, covered by `friendly_names_cover_builtins` and
`lesson_controls_have_labels`, and appears in lesson slider and goal texts, so batch 1 wins (rule of this pass).
**P1** = pinned by `shot.rs` `inspector` expected text "Leak time". **P2** = pinned by
`docs_panel::tests::labels_for_known_cases`. **S1-S3** = batch 1's generic label names the wrong quantity (section 2.3);
batch 5 wins.

The 126 distinct conflicts (same parameter, same pair of labels, components grouped):

| # | param | components (n) | batch 1 (docs_panel.rs) | batch 5 (param-labels.md) | keep | why |
|---|---|---|---|---|---|---|
| 1 | `tau_m` | adaptive_lif,lif,lif_analytic,lif_cond,lif_curr,lif_noise, ... (10) | Leak time | Membrane time constant | batch 1 | P1 |
| 2 | `c_m` | adaptive_lif,adex,hh,hh_book,izh2007_cond,izh2007_cond_si, ... (18) | Membrane size (capacitance) | Capacitance | batch 1 | P2 |
| 3 | `v_reset` | adaptive_lif,adex,lif,lif_cond,lif_curr,lif_noise, ... (9) | Voltage after a spike | Reset voltage | batch 1 | W |
| 4 | `t_ref` | adaptive_lif,lif,lif_cond,lif_curr,lif_noise,lif_norm_euler, ... (9) | Rest time after a spike | Refractory time | batch 1 | W |
| 5 | `i_e` | adaptive_lif,adex,hh,hh_book,izh2007_cond,izh2007_cond_si, ... (21) | Steady push (input current) | Input current | batch 1 | W |
| 6 | `tau_a` | adaptive_lif (1) | Adaptation fade time | Adaptation time constant | batch 1 | W |
| 7 | `v_t` | adex (1) | Spike onset voltage | Threshold voltage | batch 1 | W |
| 8 | `a` | adex (1) | Adaptation coupling (a) | Subthreshold adaptation | batch 1 | W |
| 9 | `b` | adex (1) | Adaptation jump (b) | Adaptation jump | batch 1 | W |
| 10 | `site` | alpha_cond_inh_site,alpha_cond_site (2) | Compartment of the synapse | Synapse compartment | batch 1 | W |
| 11 | `tau_syn` | alpha_curr (1) | Synapse fade time | Time to peak | **batch 5** | S1 |
| 12 | `tau` | alpha_direct (1) | Kernel time constant | Waveform time constant | batch 1 | W |
| 13 | `kernel` | alpha_direct (1) | Kernel shape | Waveform shape | batch 1 | W |
| 14 | `w0` | bcm,hebb_rate,stdp_inverted,stdp_mult_alpha,stdp_mult_direct (5) | Starting weight | Initial weight | batch 1 | W |
| 15 | `r_target` | bcm (1) | Target firing rate | Target rate | batch 1 | W |
| 16 | `theta0` | bcm (1) | Starting threshold | Initial threshold | batch 1 | W |
| 17 | `tau_theta` | bcm (1) | Threshold averaging time | Threshold time constant | batch 1 | W |
| 18 | `tau_syn` | bcm,exp_cond,exp_cond_gen,exp_cond_stdp,exp_curr,exp_curr_inh, ... (11) | Synapse fade time | Synapse time constant | batch 1 | W |
| 19 | `intra_rate` | burst_input (1) | Rate inside a burst | Rate within burst | batch 1 | W |
| 20 | `phase0` | burst_input,rate_unit,regular_input (3) | Starting phase | Start phase | batch 1 | W |
| 21 | `e_rev` | exp_cond,exp_cond_stdp (2) | Synapse target voltage | Reversal potential | batch 1 | W |
| 22 | `tau_plus` | exp_cond_stdp (1) | Learning window before | Pre-first window | batch 1 | W |
| 23 | `tau_minus` | exp_cond_stdp (1) | Learning window after | Post-first window | batch 1 | W |
| 24 | `a_plus` | exp_cond_stdp (1) | Strengthen step | Strengthening step | batch 1 | W |
| 25 | `a_minus` | exp_cond_stdp (1) | Weaken step | Weakening step | batch 1 | W |
| 26 | `w` | exp_curr_inh (1) | Weight | Inhibition size | batch 1 | W |
| 27 | `a` | fhn (1) | Nullcline shift (a) | Nullcline shift | batch 1 | W |
| 28 | `b` | fhn (1) | Nullcline slope (b) | Nullcline slope | batch 1 | W |
| 29 | `c` | fhn (1) | Time-scale ratio (c) | Speed ratio | batch 1 | W |
| 30 | `I` | fhn (1) | Input current | Input | batch 1 | W |
| 31 | `ramp_rate` | fhn (1) | Ramp slope of I | Ramp slope | batch 1 | W |
| 32 | `i_scale` | fhn (1) | Current for one unit of I | Current per unit | batch 1 | W |
| 33 | `x1_0` | fhn,linear_osc,lorenz,vanderpol (4) | Start value of x1 | Initial x1 | batch 1 | W |
| 34 | `x2_0` | fhn,linear_osc,lorenz,vanderpol (4) | Start value of x2 | Initial x2 | batch 1 | W |
| 35 | `theta` | hebb_rate (1) | Weakening threshold rate | Weakening threshold | batch 1 | W |
| 36 | `k` | izh2007_cond,izh2007_cond_si,izhikevich2007,izhikevich2007_gs (4) | Voltage gain (k) | Voltage gain | batch 1 | W |
| 37 | `a` | izh2007_cond,izh2007_cond_si,izhikevich,izhikevich2007,izhikevich2007_gs (5) | Recovery speed (a) | Recovery rate | batch 1 | W |
| 38 | `b` | izh2007_cond,izh2007_cond_si,izhikevich,izhikevich2007,izhikevich2007_gs (5) | Recovery sensitivity (b) | Recovery sensitivity | batch 1 | W |
| 39 | `c` | izh2007_cond,izh2007_cond_si,izhikevich,izhikevich2007,izhikevich2007_gs (5) | Voltage after a spike (c) | Reset voltage | batch 1 | P2 |
| 40 | `d` | izh2007_cond,izh2007_cond_si,izhikevich,izhikevich2007,izhikevich2007_gs (5) | Recovery jump after a spike (d) | Recovery jump | batch 1 | W |
| 41 | `c_m` | izhikevich,resonate_fire (2) | Input scaling (C) | Input scaling | batch 1 | P2 |
| 42 | `e_r` | lif_analytic,lif_norm_euler,lif_norm_exact (3) | Resting and reset voltage | Resting voltage | batch 1 | W |
| 43 | `m11` | linear_osc (1) | Effect of x1 on x1 | x1 self-coupling | batch 1 | W |
| 44 | `m12` | linear_osc (1) | Effect of x2 on x1 | x2 to x1 | batch 1 | W |
| 45 | `m21` | linear_osc (1) | Effect of x1 on x2 | x1 to x2 | batch 1 | W |
| 46 | `m22` | linear_osc (1) | Effect of x2 on x2 | x2 self-coupling | batch 1 | W |
| 47 | `b1` | linear_osc (1) | Constant push on x1 | Push on x1 | batch 1 | W |
| 48 | `b2` | linear_osc (1) | Constant push on x2 | Push on x2 | batch 1 | W |
| 49 | `sigma` | lorenz (1) | Prandtl number (sigma) | Prandtl number | batch 1 | W |
| 50 | `r` | lorenz (1) | Heating strength (r) | Heating strength | batch 1 | W |
| 51 | `b` | lorenz (1) | Geometry factor (b) | Geometry factor | batch 1 | W |
| 52 | `x3_0` | lorenz (1) | Start value of x3 | Initial x3 | batch 1 | W |
| 53 | `x1_0` | lotka_volterra (1) | Start number of prey | Initial prey | batch 1 | W |
| 54 | `x2_0` | lotka_volterra (1) | Start number of predators | Initial predators | batch 1 | W |
| 55 | `w0` | ltp_early_late (1) | Starting weight | Baseline weight | batch 1 | W |
| 56 | `e_max` | ltp_early_late (1) | Largest early change | Early-LTP limit | batch 1 | W |
| 57 | `tau_early` | ltp_early_late (1) | Early-LTP fade time | Early-LTP decay time | batch 1 | W |
| 58 | `tau_late` | ltp_early_late (1) | Late-LTP build time | Capture time constant | batch 1 | W |
| 59 | `l_max` | ltp_early_late (1) | Largest late change | Late-LTP limit | batch 1 | W |
| 60 | `z` | nernst (1) | Ion charge (valence) | Ion charge | batch 1 | W |
| 61 | `c_out` | nernst (1) | Concentration outside | Outside concentration | batch 1 | W |
| 62 | `c_in` | nernst (1) | Concentration inside | Inside concentration | batch 1 | W |
| 63 | `w0` | nmda_cond (1) | Starting weight | Weight | **batch 5** | S3 |
| 64 | `mg` | nmda_cond (1) | Magnesium level | Magnesium concentration | batch 1 | W |
| 65 | `k_mg` | nmda_cond (1) | Half-block magnesium level | Half-block magnesium | batch 1 | W |
| 66 | `rate` | poisson_corr,poisson_ref (2) | Random firing rate | Firing rate | batch 1 | W |
| 67 | `c` | poisson_corr (1) | Shared-spike fraction | Shared-spike chance | batch 1 | W |
| 68 | `seed_mother` | poisson_corr (1) | Shared random seed | Shared-source seed | batch 1 | W |
| 69 | `freq` | poisson_inhom (1) | Frequency | Swing frequency | batch 1 | W |
| 70 | `t_step` | poisson_inhom (1) | Time of the rate step | Step time | batch 1 | W |
| 71 | `t_ref` | poisson_ref (1) | Dead time after a spike | Dead time | batch 1 | W |
| 72 | `delta_v` | qif (1) | Soft threshold distance | Soft-threshold distance | batch 1 | W |
| 73 | `w` | quantal_syn (1) | Size of one quantum | Quantal amplitude | batch 1 | W |
| 74 | `tau_r` | rate_unit (1) | Rate follow time | Rate time constant | batch 1 | W |
| 75 | `r_max` | rate_unit (1) | Top firing rate | Maximum rate | batch 1 | W |
| 76 | `i_half` | rate_unit (1) | Half-rate current | Half-rate input | batch 1 | W |
| 77 | `i_width` | rate_unit (1) | Current range of the rise | Curve width | batch 1 | W |
| 78 | `f0` | resonate_fire (1) | Ringing frequency | Natural frequency | batch 1 | W |
| 79 | `tau_d` | resonate_fire (1) | Ringing fade time | Damping time | batch 1 | W |
| 80 | `y_th` | resonate_fire (1) | Spike threshold (y) | Firing threshold | batch 1 | W |
| 81 | `a_ltp` | stdp_inverted,stdp_mult_alpha,stdp_mult_direct (3) | Largest strengthening | Max strengthening | batch 1 | W |
| 82 | `a_ltd` | stdp_inverted,stdp_mult_alpha,stdp_mult_direct (3) | Largest weakening | Max weakening | batch 1 | W |
| 83 | `k_min` | stdp_inverted,stdp_mult_alpha,stdp_mult_direct (3) | Lowest strength | Lowest weight | batch 1 | W |
| 84 | `k_max` | stdp_inverted,stdp_mult_alpha,stdp_mult_direct (3) | Highest strength | Highest weight | batch 1 | W |
| 85 | `soft` | stdp_mult_alpha (1) | Soft bound (0 or 1) | Soft upper limit | batch 1 | W |
| 86 | `w` | stim_alpha (1) | Amplitude | Peak current | batch 1 | W |
| 87 | `w` | stim_dc (1) | Amplitude | Current | batch 1 | W |
| 88 | `w` | stim_pulse_train (1) | Amplitude | Pulse current | batch 1 | W |
| 89 | `period` | stim_pulse_train (1) | Pulse interval | Pulse period | batch 1 | W |
| 90 | `width` | stim_pulse_train (1) | Pulse length | Pulse width | batch 1 | W |
| 91 | `w` | stim_ramp (1) | Starting current | Start current | batch 1 | W |
| 92 | `w` | stim_sine (1) | Amplitude | Wave amplitude | batch 1 | W |
| 93 | `dc` | stim_sine (1) | Offset current | Constant offset | batch 1 | W |
| 94 | `w` | stim_step (1) | Amplitude | Step current | batch 1 | P2 |
| 95 | `w0` | stp_tm (1) | Starting weight | Maximum weight | **batch 5** | S2 |
| 96 | `sg_width` | surrogate_lif (1) | Surrogate width (learning only) | Surrogate width | batch 1 | W |
| 97 | `c` | vanderpol (1) | Nonlinearity (c) | Nonlinearity | batch 1 | W |
| 98 | `nseg` | cable_passive,cable_hh (2) | Number of segments | Segments used | batch 1 | W |
| 99 | `heat_mode` | cable_passive,cable_hh (2) | Heat-equation mode (0 or 1) | Heat-equation mode | batch 1 | W |
| 100 | `scheme` | cable_passive,cable_hh (2) | Stepping order (0 or 1) | Gate update order | batch 1 | W |
| 101 | `active` | cable_passive,cable_hh (2) | Ion channels on (0 or 1) | Ion channels on | batch 1 | W |
| 102 | `theta` | cable_passive,cable_hh (2) | Time-stepping weight (theta) | Time-stepping weight | batch 1 | W |
| 103 | `spike_comp` | cable_passive,cable_hh (2) | Spike reporting compartment | Spike compartment | batch 1 | W |
| 104 | `input_comp` | cable_passive,cable_hh (2) | Synaptic input compartment | Input compartment | batch 1 | W |
| 105 | `segK_parent` | cable_passive,cable_hh (2) | Segment K: parent segment | Segment K parent | batch 1 | W |
| 106 | `segK_attach` | cable_passive,cable_hh (2) | Segment K: end it attaches to | Segment K attach end | batch 1 | W |
| 107 | `segK_rev` | cable_passive,cable_hh (2) | Segment K: index direction | Segment K numbering reversed | batch 1 | W |
| 108 | `segK_ncomp` | cable_passive,cable_hh (2) | Segment K: number of compartments | Segment K compartments | batch 1 | W |
| 109 | `segK_bc0` | cable_passive,cable_hh (2) | Segment K: start boundary type | Segment K near-end boundary | batch 1 | W |
| 110 | `segK_bc1` | cable_passive,cable_hh (2) | Segment K: end boundary type | Segment K far-end boundary | batch 1 | W |
| 111 | `segK_len_um` | cable_passive,cable_hh (2) | Segment K: length | Segment K length | batch 1 | W |
| 112 | `segK_radius_um` | cable_passive,cable_hh (2) | Segment K: radius | Segment K radius | batch 1 | W |
| 113 | `segK_cm_scale` | cable_passive,cable_hh (2) | Segment K: capacitance factor (myelin) | Segment K capacitance factor | batch 1 | P2 |
| 114 | `segK_gna_scale` | cable_passive,cable_hh (2) | Segment K: sodium channel factor | Segment K sodium factor | batch 1 | W |
| 115 | `segK_gk_scale` | cable_passive,cable_hh (2) | Segment K: potassium channel factor | Segment K potassium factor | batch 1 | W |
| 116 | `segK_gl_scale` | cable_passive,cable_hh (2) | Segment K: leak factor | Segment K leak factor | batch 1 | W |
| 117 | `segK_vb0` | cable_passive,cable_hh (2) | Segment K: start boundary voltage | Segment K near-end voltage | batch 1 | W |
| 118 | `segK_vb1` | cable_passive,cable_hh (2) | Segment K: end boundary voltage | Segment K far-end voltage | batch 1 | W |
| 119 | `segK_vi0` | cable_passive,cable_hh (2) | Segment K: start voltage offset, first | Segment K near start offset | batch 1 | W |
| 120 | `segK_vi1` | cable_passive,cable_hh (2) | Segment K: start voltage offset, last | Segment K far start offset | batch 1 | W |
| 121 | `segK_iline` | cable_passive,cable_hh (2) | Segment K: current per length | Segment K spread current | batch 1 | W |
| 122 | `injJ_comp` | cable_passive,cable_hh (2) | Entry compartment (injection J) | Injection J compartment | batch 1 | W |
| 123 | `injJ_kind` | cable_passive,cable_hh (2) | Waveform (injection J) | Injection J waveform | batch 1 | W |
| 124 | `injJ_amp` | cable_passive,cable_hh (2) | Input current (injection J) | Injection J amplitude | batch 1 | P2 |
| 125 | `injJ_t0` | cable_passive,cable_hh (2) | Start time (injection J) | Injection J start time | batch 1 | W |
| 126 | `injJ_tau` | cable_passive,cable_hh (2) | Duration or rise (injection J) | Injection J time scale | batch 1 | W |

---

## Executor notes (Sonnet, 2026-11-15)

- PAL fallback used: `palette_names_are_not_cut` failed with `max_rows: 3` (cut: "Two-variable spiking model (FitzHugh-Nagumo)", "Sliding-threshold learning rule (BCM)"), so both `max_rows` became 4 (passes). The two palette doc comments say "four lines" accordingly (plan text said three).
- Test edit not in the plan: the taller palette rows pushed "FOR CHECKING RESULTS" out of the 4000 px headless height, so `palette_shows_the_new_groups` and `palette_names_are_not_cut` use `h.set_height(6000.0)`.
- Step 7 was run as the final request specified (whole workspace with the Julia variables, excluding `julia_lessons_pass` and `julia_bosses_pass`, plus workspace clippy) instead of the plan's `-p bionet-app` run without Julia.
- DoD 3 grep also lists `splash.rs:456,460` (N1's own assertion messages/`contains("practice engine")`) and DoD 4 lists `menubar.rs:567` (N7's forbidden-word list `"Quick tours", "Textbook map"`): these are the new tests' own strings, as for the plan's listed menubar.rs line.
- `filemenu.rs` doc comment: the plan's `·` was written literally in the comment (NEW code uses `\u{b7}`).
- `--theme light` writes below `<out-dir>/light/`, so the light settings shot is `light/light/settings.png`; guide image copy used that path.
- ws_lab_1180 / ws_research_1180: "Excitatory (E)" is still shortened ("Excitatory…") by the 30 % gutter cap at 1180 px (allowed by the plan).
- Final run: workspace nextest with the Julia variables (1501 passed, 4 skipped by the filter, `grep -c ' SKIPPED'` = 0), workspace clippy `--no-deps` exit 0 with only the 4 known bionet-core/bionet-proto warnings. The `bionet-tutorial-check`/`bionet-lessons-check`/`bionet-audit-check` suites are inside that workspace run.
