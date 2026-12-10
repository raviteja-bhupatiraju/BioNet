# Plan: lane L-tutorial-ui (the Tutorial in the app)

Status: plan, then executed in the same lane. Author: L-tutorial-ui agent, 2026-11-13.
Spec: `docs/plans/tutorial.md` §9.5, §10 (all), §11.2, Coordinator rulings and User mandate; `docs/plans/book-gap.md`
L-tutorial-ui entry; `docs/plans/game.md` §15 (what the game layer needs from this lane); `docs/plans/l-tutorial-core.md`
§1–§6 (published data contract: manifest, unit.json, meta.json, reader.md, widgets, expression grammar);
`docs/plans/l-lessonfmt.md` §5 (app gating, NEEDS LF3); `docs/plans/l-instruments.md` (embedding API, NEEDS LI5);
`docs/plans/ui-polish.md` (tokens, icons §8, sizing rule, shots §19); `docs/plans/learn.md` §10–§12 (runner, panel,
celebration, progress).

Owned: `crates/bionet-app/src/tutorial/**` (new), `crates/bionet-app/src/icons.rs` (book and cable icons),
`crates/bionet-app/build.rs` (tutorial embedding), registration edits in `app.rs`, `lib.rs`, `sidedock.rs`,
`docs/NEEDS.md` (append), this file. Scoped one-to-three-line edits outside that list are listed in §12 (deviations).
Read only: `tutorial/**` (curriculum lanes), `crates/bionet-lesson`, `crates/bionet-analysis`, `instruments/**`.
Test data: the unit lanes' current `tutorial/u0{1,2,3,4,7}_*/**` are copied into this copy **for testing only**; they
are not part of this lane's delivery (the unit lanes merge their own folders).

## 1. Decisions

**U1 Data access (`tutorial/data.rs`, `tutorial/embedded`).** `build.rs` embeds exactly: `tutorial/tutorial.json`,
`glossary.json`, `coverage.json`, `figures.json`, and for every `tutorial/u*/` folder: `unit.json` and, per lesson
folder, `lesson.json`, `meta.json`, `reader.md`, `widgets/*.json`, `assets/*.svg`. Nothing else (never the book PDF,
`SimTut.html` or `schema/**`; schemas are documentation, the app's serde types are the runtime contract). The folder is
`tutorial/` (falls back to `Tutorial/` if only that exists, NEEDS TC0 history). Generated table:
`TUTORIAL_FILES: &[(&str /*path relative to tutorial/*/, &str /*text*/)]`. Runtime override `BIONET_TUTORIAL_DIR`:
when set, files are read from that directory instead (whole tree, same file filter), so authors see edits without a
rebuild. `TutorialData::load()` parses everything once at startup into typed structs; a broken file never panics: it
becomes a `DataError {path, message}` listed in the course map footer ("2 tutorial files could not be read") and the
affected lesson is shown as coming soon.

**U2 Types are tolerant copies of the core lane's serde types.** `tutorial/data.rs` mirrors
`crates/bionet-tutorial-check/src/data.rs` (Manifest, UnitFile, Meta, StepMeta, Glossary, Coverage, Figures) and
`widgets/spec.rs` mirrors its `widgets.rs` types, **without** `deny_unknown_fields` (the checker is strict; the app must
keep working when a later additive field appears). The expression parser is a copy of the checker's `expr.rs`
(grammar l-tutorial-core §5.1; NEEDS TC3 asks for one shared public parser).

**U3 Tutorial lessons run in learn's runner, filtered to what it can grade (LF3).** For each authored lesson:
`Lesson::from_json` + `validate_with_components(catalog)`; then `avail::playable(lesson, meta, env)` builds a
**filtered copy** that keeps only steps the app can run and grade:
- a step whose `meta.steps[id].requires` has an unmet token is removed (T-D5) — tokens: `component:<id>` (in the
  catalog), `instrument:<kind>` (in `instruments::spec` kinds), `widget:<kind>` (the five kinds), `feature:<name>`
  (in `APP_FEATURES`), `lane:<id>` (always unmet: content not merged);
- a step that uses a semantic feature the runner lacks (`step_dt`, `proj_params`, `protocol`, `extra_conditions`,
  `sweep`) is removed with note "This part arrives in a later update" (the runner uses `network_for_step`/`check`;
  NEEDS LF3(b) for `run_plan`);
- `APP_FEATURES = [engine_julia, instruments, equations, book]`: Julia lessons are runnable **on the Julia engine
  only**; `Lesson::unsupported(&APP_FEATURES)` on the filtered copy must be empty;
- lesson-level unmet `meta.requires`, a lesson with no runnable step left, a lesson whose JSON/validation fails, or a
  lesson with no folder → `ComingSoon`.
The removed steps are listed in the Lesson tab header card of the reader ("2 parts of this lesson arrive in a later
update") and never block completion: completion = all *kept* steps done (learn's rule on the filtered lesson).
Builtin lessons (`lessons/*`) get the same LF3 gate in `app.rs` right after `load_lessons`: a lesson with unsupported
features becomes `Err("This lesson needs a newer BioNet (uses: sweep, protocol)")`, and a Julia lesson never starts on
bionet-ref (§U5).

**U4 Availability (`tutorial/avail.rs`).** `pub enum Availability { Available, NeedsJulia, ComingSoon }`, computed by
`lesson_availability(id)` from (catalog, engine kind, filtered lesson). `NeedsJulia` = runnable but `engine: julia`
while the engine is the practice RefClient (`engine_name == "bionet-ref"`) or mock. Recomputed on startup and when
`engine_name` changes. A `NeedsJulia` lesson still opens (reader, widgets, steps), with the banner "This lesson needs
the full engine. BioNet could not start Julia." and experiments disabled (`LessonUiCtx.experiments_allowed = false`,
`RunExperiment` refused with a toast).

**U5 Where tutorial lessons live in `app.lessons`: one slot.** `app.lessons` keeps the builtin lessons. Opening a
tutorial lesson pushes (or replaces) one `LessonEntry {dir: "tutorial/<id>", number: LL, lesson: filtered}` at index
`n_builtin` and starts it through `start_lesson`. When no lesson runs, the slot is removed (each frame,
`tutorial::tick`). So the Lessons menu and the lesson picker keep showing only builtin lessons; the active tutorial
lesson shows "LESSON 7" (its number in the unit). The celebration's "Next lesson" and the panel's "Next lesson" use
`entry + 1`, which does not exist for the slot: the app instead asks `tutorial::next_lesson(id)` (celebration in
`app.rs`); the course map's Continue and the reader's "Next lesson" button cover the rest. `LessonEvent::NextLesson`
for a tutorial run → `open_lesson(next)`.

**U6 Workspace (§10.1).** `TutorialState.active: bool` toggled by the top-bar button "Tutorial" (painted `Icon::Book`,
colour `tab_lesson`) placed directly right of the menus (so the game's `Play` goes right of it), by the onboarding card
"Start the course" and by `open_lesson`. When active: the left panel shows the **course map** instead of the palette
(id `tutorial_map`, default 280 px, min 220, resizable), with a `Palette` tab in the map header when no lesson runs
(learn D3 locks structure during lessons anyway); the side dock gains a first tab **Reference** (Icon::Book,
`tab_lesson`), tabs become `[Reference] [Lesson] [Inspector] [Docs]`. Entering saves `(dock_tab, palette width is
egui's)` and leaving restores the dock tab. Narrow (< 1100 px screen): the map collapses to a 44 px icon rail (unit
numbers as round buttons; click expands). The canvas and the bottom panel are unchanged; lesson instruments and
overlays use the bottom panel's instrument tabs (`InstrumentsState`), opened from the reader's figure cards.

**U7 Course map (`tutorial/map.rs`).** Header: overline `COURSE`, title from the manifest, `Continue` (primary,
resumes `last.lesson`/`last.step`; hidden before the first lesson: then `Start the course`), search box (filters
lesson titles, section ids/keys from `coverage.json`, glossary terms; results grouped). View switch
(segmented): `Lessons | Book map | Glossary | Notes`. Lessons view: per unit a header card (overline `UNIT 2 · CHAPTER
2`, title, `pp. 41–74`, gradient progress bar `done/total`, click → unit page), then rows: status mark (done = Pass,
current = ring in accent, not started = faint ring), title, page chip `pp. 57–59`, and on the right one badge when not
available: `Coming soon` (faint) or `Needs Julia` (warning). Prerequisites not done → row text muted, tooltip "We
suggest finishing {titles} first". Never locked. `CourseDecor` (game §15.1) is an optional input: when
`decor.show`, rows draw up to 3 stars (Icon::Star 10 px, `warning` filled / `text_faint` outline) right of the page
chip, unit headers append `{world_title} · {a}/{b} stars`, `boss_after` adds a clickable boss row that emits
`TutorialOut::OpenGameLevel(id)`, `chip` adds a small chip. No reward UI of our own (game §15.5). Unit page (click
on the unit header): summary, goals, recap, a practice list of all quiz questions of the unit's lessons (read-only
"Show answer"), the coverage strip, the unit's notes.

**U8 Book map.** For the selected unit: a horizontal strip over the chapter's page range; every `coverage.json`
section row of the unit is a segment `[pages]`, coloured `success` when all its target lessons are done, `accent_soft`
when some are, `bg_sunken` otherwise, reading-card rows hatched; hover shows `2.3.4 Interspike interval…, pp. 57–59`;
click opens the first target lesson. Footer: "Book coverage: 34 of 41 sections done". Coverage computation is pure
(`coverage::unit_coverage(cov, unit, done_set)`), tested.

**U9 Reference tab = reader (`tutorial/reader/*.rs`).** Parser `reader/parse.rs` (same syntax and errors as the
checker's `reader.rs`, extended to keep a block/inline tree for rendering): `Doc {title, blocks: Vec<Node>}` with
`Node = Heading{level, text, anchor} | Para(Vec<Inline>) | List{ordered, items} | Equation{tex, eq} | Figure(id) |
Widget(id) | Try(step) | Callout{kind, attrs, children} | Code{lang, text}`; `Inline = Text | Bold | Italic | Code |
Math(tex) | Link{text, url} | Glossary(term)`. Lints exposed for tests (quote word count ≤ 25, ≤ 2 quotes, H1, book
at end). Renderer `reader/view.rs`: header `Maida, Brain Simulation, pp. X–Y` (game G-D9) + lesson title; body width
`min(available, 70 ch ≈ 620 px)` laid out once per width (no `available - constant` sizing); body 15/22, headings
SemiBold 18/16; equations through `math.rs`; `:::book` → "Read along" card; `:::quote` → indented quote card with
`p. N`; `:::erratum` → warning-kind card "Correction (p. N)"; `:::note`, `:::optional` (collapsible, title from
attribute), `:::original` (plain), `:::further` ("Further reading" list), `:::code` (mono card); figure cards (§U11);
inline widgets (§U13); `{{try id}}` chip "Try it: <step title>" → jumps to that step (`lesson_goto`, only if reachable;
otherwise opens the lesson). Glossary auto-link: first occurrence per section (H2) of a term or alias, whole word,
case-insensitive, outside math/code; explicit `[[term]]` always links; link click → glossary popover card (short,
symbol rendered, unit, "More" opens the Glossary view) and `TutorialOut::GlossaryOpened`. Current step: the reader
scrolls to `meta.steps[step].reader_anchor` when the step changes (once per change), and that heading gets a 3 px
accent bar. Lessons without a `reader.md` show a generated page: title, summary, the steps' narrative texts, and the
book card from the manifest pages. `open_reference(lesson, anchor, page)`: with a page, scrolls to the first section
inside a `:::book pages=` range containing it.

**U10 Math (`tutorial/math.rs`, `tutorial/explain.rs`).** A TeX-subset layout engine: tokenizer → parser → box tree
(`MathBox {w, ascent, descent, kind}`) → layout at a font size → paint to egui shapes (text galleys + lines). Supported:
`\frac \dfrac`, `^ _` (nested, braces), `\sqrt`, Greek (all lower and the upper ones with own glyphs), `\dot \ddot
\bar \hat \vec \tilde`, `\partial \sum \int \prod`, `\ln \exp \log \sin \cos \tan \tanh \min \max \lim`,
`\mathrm \mathbf \mathit \mathcal \operatorname \text`, `\cdot \times \pm \mp \le \ge \ne \approx \sim \propto
\infty \to \leftarrow \rightarrow \Rightarrow \land \lor \lnot \in \ldots \cdots \quad \qquad \, \; \! \\_ \{ \}`,
`\left( \right)` with `( ) [ ] | . \{ \}` (stretched by drawing), `\begin{bmatrix|pmatrix|matrix}` (≤ 4×4),
`\begin{cases}`. Unknown command → `MathError::Unknown`, and the whole equation is drawn in its **linear form**
(`linear(tex)`: TeX stripped to readable text) with a faint "text form" mark. Spoken form `spoken(tex)` ("T equals tau
times the log of R I over R I minus V threshold") is set as the AccessKit label. Each leaf box keeps its source symbol;
hover over a symbol → tooltip from the step equation `bind`/glossary `symbol` match (name, unit, meaning). Test:
every `ode_latex` and `event`/effect output of every component in the catalog lays out without fallback.
"Explain" (per display equation with `{eq=…}`, and per lesson step `equations` entry rendered from
`EquationRef::resolve` + `bionet_dsl::render::ode_latex`): a card under the equation with one slider per variable of
the expression (component ODE: the component's params with their declared ranges, values from the lesson network;
reader equations: the glossary-symbol variables found in a same-lesson explorer widget with that `eq`, else none →
"This equation has no live sliders yet"), the live result (RHS value), a mini line plot of the RHS over the first
slider, and "Show me in the simulation" which highlights the bound population (`app.highlight`). Emits
`TutorialOut::EquationExplained{eq}`. Sliders are a local sandbox copy unless the current step lists the parameter
as changeable (then they send `LessonEvent::SetControl`).

**U11 Figure cards and figure mode (`tutorial/figure.rs`).** Card: `Fig 2.8a · p. 59`, the original
`caption_summary`, mode badge `S`/`W`/`D` (text + colour), and a primary button: S → `Reproduce`, W → `Open widget`,
D → none (the card itself is the original description). Reproduce: if a figure target step exists in the open lesson
and is kept, go to that step and run it (`start_experiment`); else open `figures.json.example` (examples/book_*) via
`PendingAction::OpenExample`. When the run (or the recorded history) exists, the figure view opens as a bottom-panel
instrument: an `instruments::spec::Instrument::Trace` with `overlays` = the figure's CSVs (dashed reference "book,
Fig 2.8a, p. 59"), computed with `InstrumentPanel::show` and an `Env` built from the lesson's last `SimResults`
(LI5); a fit readout card in the reader under the figure card: RMSE and max deviation of live vs CSV (pure
`figure::fit(live, csv, map)` with the CSV scaling header `# t_scale_to_bionet`, `# y_offset`, ...), status mark Pass
/ Warning against the step's reference tolerance (`extra_conditions` `reference` test, else none = "no tolerance").
`book units | BioNet units` toggle applies the scaling header inversely. "Save figure" writes
`<docs>/figures/fig_2_8a.png` (rasterized with `shot::rasterize` of the panel's shapes, feature mock; otherwise CSV
only) and `fig_2_8a.csv` of the live series. Emits `FigureViewed` on card show (once per lesson open) and
`FigureReproduced{figure, passed, rmse}` after a fit.

**U12 Glossary, notes, progress (`tutorial/glossary.rs`, `tutorial/notes.rs`, `tutorial/progress.rs`).** Glossary
view: search, list of terms (term, symbol rendered, short), expanded card (long, unit, pages, lessons as links, "see"
links). Notes view and per-lesson notes card at the bottom of the Reference: a multiline text box (Markdown kept as
text), per step "I found this hard" toggle in the Reference header for the current step; "Export my notes" writes one
Markdown file per unit to `<docs>/notes/unit_02.md`. **Store: `<config>/tutorial.json`** (not inside learn's
`progress.json`, whose `Progress` struct would drop unknown keys on its next write; game G-D6 moves the config folder
per profile, which moves this file with it): `{"schema": 1, "lessons": {id: {state, steps_done, predictions_right,
quiz_score, last_step, seconds, hard_steps}}, "notes": {id: text}, "last": {lesson, step}, "figures": {id: {passed,
rmse}}}`. Lesson completion itself stays learn's `progress.lessons[lesson id]` (the runner writes it); the tutorial
store adds what learn lacks. Written atomically (`storage::write_json`) debounced ≥ 2 s and on leave. Round-trip test.

**U13 Widgets (`tutorial/widgets/*.rs`).** One module per kind, each `fn ui(ui, &mut State, &Spec, &Ctx) ->
Vec<WidgetOut>`; state kept per (lesson, widget id) in `TutorialState.widgets`. Sizing: width = the reader column,
heights fixed per element (sliders 26, plot 180, field 300, diagram from the SVG aspect ratio). Repaint only on input
(the diagram animation uses `anim_until` while playing).
1. `explorer`: sliders (log scale when `log`), outputs (`digits`, unit), plot (line/bar over `x.var`, `from`/`to`
   numbers or expressions; series styles solid/dashed/points/bars), questions (numeric with tol, expr answer evaluated
   at the current sliders, choice) with Check → verdict → `WidgetAnswered{correct}`. Expressions are parsed once and
   cached; evaluation errors show "—".
2. `field2d`: plane `state`: vector field arrows (normalised), nullclines (marching squares on a 101² grid), fixed
   points via `bionet_analysis::Plane`-free local Newton (same as the instruments) with `classify` readout, RK4
   trajectories from `starts` (and backward when set), click to add a start when `draggable_starts`, draggable region
   (W-trap); plane `trace_det`: a τ–Δ plane on the left (parabola Δ = τ²/4, axes, the point (a+d, ad−bc), draggable)
   and the live portrait on the right; sliders for `params`; questions as explorer.
3. `stepper`: 14 algorithm ids (l-tutorial-core §5.3) implemented as pure `fn frames(data) -> Result<Vec<Frame>>`
   (`stepper_algos.rs`); a `Frame` = caption + optional table / matrix / vector / bars / polyline plot. UI: frame k of
   n, `Previous`, `Next step`, `Reset`; predictions shown before `at_step` (`Next` disabled until answered; answer
   graded, explanation, `WidgetAnswered`). Unknown algorithm (e.g. `matrix2`) → "This widget arrives in a later
   update" card.
4. `diagram`: minimal SVG subset painter (`svg.rs`): `svg viewBox`, `g` (style inheritance, `transform`
   translate/scale/matrix), `rect circle ellipse line polyline polygon path` (M L H V C S Q T A Z, absolute and
   relative; arcs flattened), `text` (x, y, font-size, anchor), attributes `fill stroke stroke-width opacity`, `display`.
   Drawn on a light "paper" card in every theme (original drawings use dark ink). Hotspots: element bounding boxes by
   id; hover → label + text + glossary link. Animation: keyframes toggle ids; Play/Pause, scrub slider when `scrub`.
   `graph`: nodes/edges drawn over the paper, editable (click node A then B toggles A→B), adjacency matrix beside.
   `explorer` sub-widget rendered under it. Missing SVG → hotspot list card.
5. `sim_mini`: a "Try this" card: example title, the plot kind, changeable sliders (shown, applied to the opened
   network) and `Open in the lab` (opens `examples/<example>` through `PendingAction::OpenExample`, leaving the
   lesson only after the usual confirm). An embedded second engine is out of scope (deviation D4).
Validation `widgets::validate(spec, ctx)` = the checker's rules (tested for all five kinds).

**U14 Events and hooks for the game lane (`tutorial/events.rs`).** `pub enum TutorialOut` exactly as game §15.2
(`OpenGameLevel, ReferenceOpened, FigureViewed, FigureReproduced, EquationExplained, GlossaryOpened, TableOpened,
ErratumOpened, WidgetAnswered, LessonOpened`). Queue `TutorialState.out: Vec<TutorialOut>`, drained by
`app.take_tutorial_out()` (the game forwards them; until then they are dropped each frame after an optional debug log).
**Lesson signals without touching `lesson/run.rs`:** `LessonWatcher` diffs a snapshot of `app.lesson` each frame and
emits `LessonSignal` (names = game §14.4): `LessonStarted{lesson}`, `StepEntered{lesson, step}`,
`PredictionLocked{lesson, step, verdict}`, `PredictionGraded{lesson, step, correct, guess, answer, tol}`,
`HintShown{lesson, step, index}`, `AnswerShown{lesson, step}`, `ExperimentFinished{lesson, step, passed}`,
`StepDone{lesson, step, kind}`, `LessonCompleted{lesson, stats: LessonStats}`, `QuizAnswered{lesson, index, correct}`,
`LessonLeft{lesson, completed}`; `LessonStats {steps_available, steps_done, predictions_right, predictions_total,
hints_used, answers_shown, runs, seconds}`. Queue `TutorialState.signals`, drained by `app.take_lesson_signals()`. The
game may later replace the watcher with direct hooks (game §14.4); the enum stays. The tutorial itself consumes the
signals for its store (predictions_right, seconds, last_step).
**Open API** (`tutorial/mod.rs`, game §15.3): `open_lesson(app, id, step: Option<usize>)`, `open_reference(app,
lesson, anchor: Option<&str>, page: Option<u32>)`, `open_figure(app, figure)`, `lesson_availability(app, id) ->
Availability`, `glossary_terms(app) -> &[GlossaryEntry]`, `figures(app) -> &[FigureEntry]`, `manifest(app) ->
&TutorialManifest`, `next_lesson(app, id)`; `decor: Option<CourseDecor>` field set by the game (`tutorial/decor.rs`,
exact types of game §15.1). Headless helpers (feature mock): `debug_open_tutorial(app)`, `debug_open_lesson(app, id)`.

**U15 Engine and top bar.** The engine pill is unchanged (it already names Julia vs practice engine). The top-bar
`Tutorial` button: Ghost when off, selected (accent-soft fill) when on; label hidden in narrow bar mode (icon only,
tooltip "Tutorial: the course on Maida's Brain Simulation").

## 2. Book component icons (`icons.rs`, ui-polish §8.2)
New `CompIcon` families (24×24 design box, same strokes as the existing set, one bespoke glyph each, so
`distinct_shapes` holds) and their id mapping:

| CompIcon | ids | kind | glyph |
|---|---|---|---|
| StimStep, StimPulses, StimRamp, StimSine, StimDc, StimAlpha | book.stim_step, _pulse_train, _ramp, _sine, _dc, _alpha | synapse (electrode) | electrode needle (top-left, filled tip) + its waveform on a baseline |
| CablePassive, CableHh | bionet.cable_passive, bionet.cable_hh | neuron | three linked compartment boxes; HH adds a spike on the last box |
| Spiral2D | book.linear_osc, book.damped_spring | neuron | axes + inward spiral |
| LimitCycle | book.vanderpol, book.fhn | neuron | axes + closed cycle with an arrow |
| Butterfly | book.lorenz | neuron | two lobes |
| Orbits | book.lotka_volterra | neuron | nested closed orbits |
| CondNeuron | book.lif_cond, book.izh2007_cond, book.izh2007_cond_si | neuron | soma + LIF trace + conductance "g" port (small hollow circle with a bar) |
| HhBook | book.hh_book | neuron | HH trace + gate box |
| VClamp | book.hh_vclamp | neuron | flat clamped line + gate curves |
| RcCircuit | book.rc_circuit | neuron | resistor zig-zag parallel to capacitor plates |
| Nernst | book.nernst | neuron | battery (long/short plates) + ion dots |
| LifVariant | book.lif_analytic, book.lif_norm_euler, book.lif_norm_exact | neuron | LIF glyph with a small "dt" staircase |
| Izh2007 | book.izhikevich2007, book.izhikevich2007_gs | neuron | Izhikevich glyph with a u-curve |
| LifNoise | book.lif_noise | neuron | soma + jagged noisy trace |
| AlphaCond, AlphaCondInh, AlphaDirect | book.alpha_cond, _inh, book.alpha_direct | synapse | hollow synapse knob + alpha bump (Inh: minus, inverted; Direct: three stacked bumps) |
| DualExp | book.dual_exp_cond | synapse | rise-then-decay with two time-constant ticks |
| ExpCondGen | book.exp_cond_gen | synapse | ExpCond glyph + gear dot (generated) |
| TraceEuler | book.exp_trace_euler | synapse | decay drawn as a staircase (Euler) |
| Quantal | book.quantal_syn | synapse | knob with three vesicle dots, two released |
| PoissonRef, PoissonInhom, PoissonCorr | book.poisson_ref, _inhom, _corr | input | Poisson box + ticks with a dead-time gap / rate envelope / two aligned rows |
The `every_library_component_has_icon` exemption for `book.*` and `bionet.cable*` is removed; a test also asserts
every `book.*` icon kind matches the component kind family (electrodes are synapse-kind components).

## 3. Files
| File | Content |
|---|---|
| `tutorial/mod.rs` | `TutorialState`, open API (U14), `tick` (slot removal, watcher, availability refresh, store debounce), top-bar button, workspace switch |
| `tutorial/data.rs` | serde types (U2), `TutorialData::load`, embedded/override sources, `DataError` |
| `tutorial/avail.rs` | `APP_FEATURES`, requirement tokens, `playable()` filtered lesson, `Availability`, LF3 gate for builtin lessons |
| `tutorial/coverage.rs` | unit coverage and section status (pure) |
| `tutorial/progress.rs` | `TutorialStore` (U12), load/save, round trip |
| `tutorial/events.rs` | `TutorialOut`, `LessonSignal`, `LessonStats`, `LessonWatcher` |
| `tutorial/decor.rs` | `CourseDecor`, `RowDecor`, `UnitDecor` |
| `tutorial/map.rs` | course map panel, unit page, book map, search, rail |
| `tutorial/glossary.rs`, `tutorial/notes.rs` | views + export |
| `tutorial/reader/{mod,parse,view}.rs` | reader parser, renderer, auto-link |
| `tutorial/math.rs` | TeX layout engine, linear and spoken forms |
| `tutorial/explain.rs` | Explain card |
| `tutorial/figure.rs` | figure cards, fit, CSV scaling, export |
| `tutorial/expr.rs` | widget expression parser (copy of the checker's) |
| `tutorial/widgets/{mod,spec,explorer,field2d,stepper,stepper_algos,diagram,svg,sim_mini}.rs` | widgets (U13) |
| `tutorial/shots.rs` | headless scenes (feature mock) and their test |
| `tutorial/testdata/` | small fixture tutorial (one unit, two lessons, every directive, every widget kind) for deterministic tests |

## 4. Registration edits
- `lib.rs`: `pub mod tutorial;`
- `app.rs`: field `pub tutorial: crate::tutorial::TutorialState` (+ default, loaded in `new`); LF3 gate on `lessons`
  after `load_lessons`; left panel: course map instead of the palette when `tutorial.active`; side-dock ctx gets the
  Reference closure; `tutorial::tick(self)` after `lesson_tick`; `RunExperiment` refusal for NeedsJulia; celebration
  `has_next`/`NextLesson` for the slot; `LessonEvent::NextLesson` for tutorial runs; experiments_allowed gate;
  `take_tutorial_out()`, `take_lesson_signals()`.
- `sidedock.rs`: `DockTab::Reference` (first tab, shown only when the tutorial is active) and an optional
  `reference: Option<&mut dyn FnMut(&mut Ui)>` in `SidedockCtx` called for that tab.
- `build.rs`: the tutorial table (U1).

## 5. Sizing and repaint
Course map and reader: exact rects (`ui.available_rect_before_wrap()` once, children by `new_child`), scroll areas
fill their rect; nothing derived from `available_*` minus a constant (ui-polish rule). Text column width capped at
620 px. Idle: no repaint requests (test `tutorial_idle_no_repaint`). Math layouts and parsed readers are cached by
(text hash, font size, width).

## 6. Tests (`tutorial::*::tests`, nextest `-p bionet-app tutorial`)
- data: embedded manifest parses (8 units, 78 lessons); every embedded tutorial file parses or is listed in
  `errors` with its path; the PDF/HTML are not embedded (build table has no `.pdf`/`.html`); override dir works.
- reader: all directives (fixture), quote-length rule (> 25 words, words mismatch, > 2 quotes = errors), H1/book-end
  rules, auto-link first-use-per-section, anchors; every embedded `reader.md` parses without error.
- math: fractions (layout: numerator above bar above denominator), sub/superscripts, matrix 3×3 cells aligned,
  cases, `\left( \right)` heights, unknown command → fallback with linear text, spoken form; every `ode_latex` /
  effect output of the catalog's components lays out **without** fallback.
- coverage: unit coverage counts on the real coverage.json with a fake done set; reading-card rows.
- progress: store round trip; debounce; learn progress untouched.
- availability: fake catalog without `book.fhn` → step with `component:book.fhn` removed; `lane:` always unmet;
  julia lesson on ref → NeedsJulia; all steps removed → ComingSoon; unsupported features removed; LF3 builtin gate.
- widgets: `validate` for the five kinds (valid + one invalid each); every embedded widget validates or is a known
  later-update case (unknown stepper algorithm); explorer evaluation; field2d fixed point classify of a centre and a
  spiral; every stepper algorithm produces ≥ 2 frames and matches a hand value (Thomas solves a 3×3 exactly, Hines
  eliminate equals dense solve, Euler geometry y1 = y0 + dt f, interp crossing time, outer product recalls a pattern).
- svg: path parser (M/L/C/Z, relative, arcs), bounding boxes of ids in the real neuron.svg.
- events: watcher emits `LessonStarted`, `StepEntered`, `StepDone`, `LessonCompleted` with stats on a scripted R0
  lesson on RefClient (`t00_01_welcome`); `TutorialOut` from figure/glossary/equation actions.
- icons: exemption removed; kinds match.
- shots (feature mock, Headless): scenes `tut_course_map`, `tut_book_map`, `tut_reader` (equation + figure card),
  `tut_explain`, `tut_overlay` (figure fit readout + overlay instrument), `tut_glossary`, `tut_notes`,
  `tut_coming_soon`, `tut_needs_julia`, `tut_widgets` (explorer + stepper + field2d + diagram) in Dark and Light to
  `$BIONET_SHOTS_DIR` (default `$TMPDIR/bionet-tutorial-shots/{dark,light}`), expected texts checked, non-blank.
- perf: `tutorial_frame_time` (reader + 2 instrument tabs + overlay; asserted < 16.7 ms in release, printed in debug).
- Existing app tests stay green (`all_scenes*`, `panel_sizes_stable`, `idle_requests_no_repaint`, glyph tests).

## 7. Verification (rust-builds.md; dn1 only)
`dn1-build check`; then `CARGO_TARGET_DIR=~/code/targets/BioNet-tutui-test cargo nextest run -p bionet-app` (targeted
`tutorial` filter while iterating), and at the end clippy (`~/code/targets/BioNet-tutui-clippy`) + the full
`bionet-app` suite + `bionet-tutorial-check` (unchanged crate, sanity) in parallel.

## 8. Out of scope / deviations (also in NEEDS)
- D1 Steps using `run_plan` features are hidden until the runner supports them (NEEDS LF3(b), owner app/learn).
- D2 Tutorial progress lives in `<config>/tutorial.json` (U12), not in `progress.json`.
- D3 Scoped edits outside the grant: `filemenu.rs` (Tutorial button call + `MenuAction::ToggleTutorial` + its apply
  arm, 3 lines), `onboarding.rs` (`Start the course` button and `EmptyEvent::StartCourse`, keeping `Start lesson 1`).
- D4 `sim_mini` opens the example in the lab instead of a second embedded engine.
- D5 "Save figure" PNG uses the headless rasterizer and is available in builds with feature `mock` (the default).

## 9. Implementation record (2026-11-13)
- Delivered: `tutorial/{mod, data, avail, coverage, progress, events, decor, map, glossary, notes, figure, explain, expr,
  math, shots}.rs`, `tutorial/reader/{mod, parse, view}.rs`, `tutorial/widgets/{mod, spec, plot, explorer, field2d,
  stepper, stepper_algos, diagram, svg, sim_mini}.rs`; 30 bespoke book/cable component icons in `icons.rs` (exemption
  removed, `book_icon_kinds_match` added); `build.rs` tutorial table; registration in `app.rs`, `lib.rs`, `sidedock.rs`;
  scoped lines in `filemenu.rs` and `onboarding.rs` (D3).
- Deviations from §1–§8:
  1. Reader equations get a live Explain card when `explain::tex_to_expr` can turn the TeX into an expression
     (sliders per variable, live result, mini plot); otherwise the card lists the equation's glossary symbols and
     embeds the lesson's explorer. Component equations of the current step get the full ODE card (U10).
  2. The fixture tutorial (`tutorial/testdata/`) was not needed: tests use the embedded data (core files are merged;
     unit-lane data is checked leniently: core-lane files must be clean, unit-lane problems are printed, NEEDS TU2).
  3. Map rows reserve their right-hand part (pages, badge, stars) by measured width before the truncated title.
  4. Data errors are listed in the course map only in author mode (`BIONET_TUTORIAL_DIR`), and logged once to stderr.
  5. `:::book` accepts comma page lists (NEEDS TU3a).
  6. The `matrix2` stepper id and widget files that do not match the schema show "later update" / "could not be read"
     cards (NEEDS TU2, TU3b).
