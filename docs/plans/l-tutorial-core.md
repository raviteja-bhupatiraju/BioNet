# Lane L-tutorial-core: tutorial data schemas, shared files, unit 0, checker

Status: plan + implementation record. Spec: docs/plans/tutorial.md §0–§2, §8–§12 and the
coordinator rulings (T-D1..T-D6 accepted; L-lessonfmt and L-harness merged, so lessons may use the
format extensions now). Owned paths: `tutorial/tutorial.json`, `tutorial/glossary.json`,
`tutorial/coverage.json`, `tutorial/figures.json`, `tutorial/schema/**`, `tutorial/u00_welcome/**`,
`crates/bionet-tutorial-check/**`, `docs/NEEDS.md` (my section), this file.

**Sections 1–6 are the author guide for the unit lanes (u12, u3, u47, u56). They are the published
contract; changes are additive.**

---

## 1. What a unit lane writes

```
tutorial/u02_idealized_neurons/
  unit.json                         schema/unit.schema.json — must equal the manifest entry
  core_requests.json                optional, schema/core_requests.schema.json (glossary, coverage, figures, manifest fields)
  t02_07_isi_fi/
    lesson.json                     bionet-lesson schema 1 + L-lessonfmt extensions
    meta.json                       schema/meta.schema.json — tutorial data bionet-lesson lacks
    reader.md                       schema/reader.md
    widgets/w_<name>.json           schema/widgets/<kind>.schema.json
    assets/<name>.svg               original drawings used by diagram widgets
```
- Only the lessons listed in `tutorial/tutorial.json` may exist, in their unit folder, with the
  directory name = short id (`t02_07_isi_fi`). Planned lessons without a folder are fine: the
  checker validates whatever exists. A lesson is "authored" once its folder exists, and from then
  on all four files must be present and pass.
- The JSON Schemas in `tutorial/schema/` document the shapes; the authoritative rules are the serde
  structs (`deny_unknown_fields`) and lints of `crates/bionet-tutorial-check`.

## 2. lesson.json rules (beyond bionet-lesson's own validation)
- `id` = `bionet.tutorial.<short id>`, `schema` 1, `version` "0.1.0" or later.
- Engine: tier `R0` lessons use only the builtins (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`,
  `bionet.exp_cond_stdp`) and omit `engine` (= `any`); they are played on bionet-ref. Tier `R0j`
  lessons set `"engine": "julia"` and use components that exist in `components/*.bn` today; they
  are played on the Julia engine. Tier `needs` lessons say in `meta.json.needs` which lanes they wait
  for; the checker skips (reports, does not fail) a lesson whose components are not in the library
  yet.
- Teaching shape: first step narrative, last step reflection, a prediction before the first
  graded step (manipulation/checkpoint/challenge), `misconception` filled, recap ≥ 3, quiz ≥ 2 with
  `why`, step ids `[a-z0-9_]+`.
- Every manipulation has `solution` (= its `expect_params`) and every challenge has `solution`
  and/or `proj_solution` (the simulated learner and "Show me the answer" use them). Use
  `Lesson::learner_solution` semantics.
- `book` (D-F13) on the lesson: `{"items": [], "figures": [...], "pages": [...]}` — `items` are
  book-gap Appendix-A ids if you know them, otherwise leave empty.
- Poisson: every condition that depends on a `bionet.poisson` population must pass on seeds 1..20
  (or `meta.seed_count`, min 5, with a reason in a step note). The checker runs all of them.
- Use the L-lessonfmt extensions as needed (docs/plans/l-lessonfmt.md §1–§3): `proj_setup`,
  `controls.proj_*`, `protocol`, `extra_conditions`/`extra_observe` (XQuery metrics `trace_at`,
  `crossing_time`, `isi_mean`, ...), `sweep` with curve conditions, `instruments` (with `overlays`
  pointing at `book/reference/out/*.csv`), `equations`, `dt_ms`. Note: bionet-ref cannot apply a
  protocol to a projection (NEEDS LF4); put projection protocols in Julia lessons.
- Fields the tutorial plan §10.3 names that bionet-lesson does not have (`prerequisites`, `tier`,
  step `requires`, `reader_anchor`, `widget`) go in `meta.json`, never in lesson.json
  (`deny_unknown_fields` would reject them). `expected_error` is not expressible yet (NEEDS TC2):
  describe a diverging run in a narrative or prediction step instead.

## 3. meta.json
```json
{"schema": 1, "lesson": "bionet.tutorial.t02_07_isi_fi", "tier": "R0", "needs": [],
 "prerequisites": ["t02_06_reset_refractory"], "requires": [], "labs": ["10_book_ch2"],
 "steps": {"isi_formula": {"plan": ["S2"], "reader_anchor": "isi-formula", "figures": ["2.8"],
                           "widgets": ["w_isi"], "requires": ["instrument:sweep_curve"]}},
 "pins": [{"step": "fi_sweep", "condition": "mean_rate of cell in [200, 1000)", "value": 38.75}]}
```
- `tier`/`needs` must equal the manifest (change them through `core_requests.json` `manifest`).
- `prerequisites`: direct ones (plan §2.3), earlier in the course (t07_* may name t04_*).
- `steps.<id>.plan`: the plan labels (S1, S2, …) this step implements. **This is how coverage.json
  finds your steps**: a coverage row "t02_07 S3–S4" passes once some step lists `S3` and some step
  lists `S4`. Merged or reordered plan steps are fine; just list the labels.
- `requires` tokens: `component:<id>`, `instrument:<kind>`, `widget:<kind>`, `feature:<name>`
  (bionet-lesson Feature, e.g. `feature:sweep`), `lane:<id>`. The app hides a step with an unmet
  requirement ("This part arrives in a later update", T-D5). The checker skips a step whose
  `component:`/`lane:` requirement is unmet (it removes the step before grading) and runs it
  otherwise; `instrument:` and `widget:` are display-only for the checker.
- `pins`: measured values (seed 1 unless `seed`), default tolerance 1e-4; the checker re-measures
  them on the lesson's engine (`tutorial_pinned_values` for R0, `julia_lessons_pass` for Julia).
  Pin the numbers marked (sim)/(pin) in the plan once measured; a pin whose prefix matches no
  condition fails.

## 4. reader.md
See `tutorial/schema/reader.md` (directives, attributes, lints). Essentials: H1 on line 1; `##
Heading {#anchor}` for every `reader_anchor`; display equations `$$ … $$ {eq=2.29}`; `:::quote
page=96 words=21` (≤ 25 words, ≤ 2 per lesson); `:::erratum page=…` for every §12.1 slip in your
lesson; `{{figure 2.8}}`, `{{widget w_x}}`, `{{try step_id}}`, `[[term]]`; paragraphs over 120 words
only inside `:::original`; **end with `:::book pages=X-Y`**. Bibliography sections become a
`:::further` list (author, year, title).

## 5. Widgets
Five kinds (T-D3): `explorer`, `field2d`, `stepper`, `diagram`, `sim_mini`; one file
`widgets/<id>.json` with `"schema": 1, "kind", "id" (= file stem, `w_[a-z0-9_]+`), "title"`.
Reference them from `meta.json` (`steps.<id>.widgets`) and/or the reader (`{{widget id}}`).

### 5.1 Expression grammar (explorer, field2d, stepper `rhs`)
The bionet IR expression language, evaluated by `bionet_analysis::eval` (same semantics as the
Julia codegen):
```
expr    := cond_expr
cond_expr := or_expr ['?' expr ':' expr]           (a comparison chain chooses a branch)
or_expr := and_expr {'||' and_expr}     and_expr := not_expr {'&&' not_expr}
not_expr := '!' not_expr | cmp          cmp := sum [('<'|'<='|'>'|'>=') sum]
sum     := term {('+'|'-') term}        term := unary {('*'|'/') unary}
unary   := '-' unary | power            power := atom ['^' unary]      (right-assoc; -x^2 = -(x^2))
atom    := number | name | name '(' expr {',' expr} ')' | '(' expr ')'
```
Functions: `exp ln sqrt abs min max pow tanh sigmoid heaviside clamp sin cos` (heaviside(0) = 1).
Constant `pi`. A bare comparison (no `?`) is not a value. Names: sliders, consts, earlier outputs,
the plot variable, `x.name`/`y.name` in field2d. Every expression must evaluate to a finite number
at the default values (plot series: at one or more plot points).

### 5.2 Kinds (full shapes in `tutorial/schema/widgets/*.schema.json`)
- `explorer`: `vars` (sliders: name, label, unit, min, max, step, value, optional `log`, `glossary`,
  `bind {pop, name}`), `consts`, `outputs` (name, label, unit, expr, digits), optional `plot`
  (`line`|`bar`, `x {var, from, to, n}` where from/to may be expressions, `series [{label, expr,
  style}]`), optional `questions`.
- `field2d`: `plane` (`state` | `trace_det` — the latter needs params a, b, c, d), `x`/`y` axes,
  `params`, `dx`, `dy`, `vector_field`, `nullclines`, `fixed_points`, `starts`, `integrate {dt,
  t_max}`, optional `region` (trapping region), `questions`.
- `stepper`: `algorithm` + `data` + optional `predictions [{at_step, prompt, answer}]`.
- `diagram`: `svg` (`assets/<name>.svg`, original, no `<image>`), `credit` (contains "Original"),
  `hotspots [{svg_id, label, glossary}]` (ids must exist in the SVG), optional `animation
  {duration_s, keyframes [{t_s, show, hide, caption}], scrub}`, optional `graph` (W-graph), optional
  `explorer` (another widget id).
- `sim_mini`: `example` (dir under `examples/`), `run_ms`, `plot {kind: trace|raster, pop, state}`,
  `changeable` (pops must exist in the example's network).

### 5.3 Stepper `data` keys (required keys checked; all numbers finite)
| algorithm | data |
|---|---|
| `euler_geometry` | `rhs` (expr of `t`, `y`), `y0`, `t0`, `dt`, `n` |
| `izh_step_through` | `params` {a, b, c, d, k, v_r, v_t, c_m, v_peak}, `v0`, `u0`, `i_inj`, `dt`, `n` |
| `stencil` | `nx`, `eta`, `u0` [nx numbers], `n` |
| `matrix_fd` | `nx`, `eta`, `theta` (0 FE, 0.5 CN, 1 BE) |
| `stability_modes` | `nx`, `eta`, `n` |
| `ghost_point` | `nx`, `eta`, `n` |
| `thomas` | `a` (sub, n−1), `b` (diag, n), `c` (super, n−1), `r` (rhs, n) |
| `hines_numbering` | `nodes` [labels], `edges` [[a, b]], `root` |
| `hines_eliminate` | `parent` [n ints, −1 for the root], `diag` [n], `off` [n], `rhs` [n] |
| `leapfrog` | `dt`, `n`, `v0`, `gate0` |
| `interp_crossing` | `t` [..], `v` [..] (same length), `level` |
| `trace_vs_list` | `spikes` [ms], `tau`, `dt`, `t_end` |
| `coin_poisson` | `rate_hz`, `dt_ms`, `n_bins`, `seed` |
| `outer_product_memory` | `patterns` [[±1 …] …] (equal lengths) |

## 6. Shared files and core_requests.json
`tutorial.json` (manifest), `glossary.json`, `coverage.json`, `figures.json` belong to this lane.
A unit lane asks for changes in `tutorial/<unit>/core_requests.json`
(`schema/core_requests.schema.json`):
```json
{"schema": 1, "unit": "u02_idealized_neurons",
 "glossary_add": [{"term": "rheobase", "short": "The smallest steady current that makes a neuron fire.", "unit": "pA", "lessons": ["t02_07_isi_fi"], "pages": [57]}],
 "glossary_link": [{"term": "time constant", "lessons": ["t02_03_rc_discharge"], "pages": [50]}],
 "coverage": [{"row": {"figure": "2.8"}, "op": "add", "targets": [{"lesson": "t02_07_isi_fi", "steps": ["S5"]}]}],
 "figures": [{"figure": "2.8", "csv": ["book/reference/out/fig2_8a.csv"]}],
 "manifest": [{"id": "t02_04_rc_battery", "tier_note": "S6 needs L-ch2"}],
 "notes": "anything else for the core lane"}
```
The checker validates every `core_requests.json` (`core_requests_valid`: schema, terms not
duplicated unless replaced on purpose, rows exist, lessons in the manifest). The core lane merges
with
```
python3 tutorial/schema/tools/merge_core_requests.py [--root DIR] [--check] [unit dirs...]
```
(`--check` = dry run that prints the changes and exits 1 if any). `--root` lets the core lane merge
directly from a unit lane's copy: `--root /mnt/c/code/BioNet-tut-u12` reads that copy's
`tutorial/u*/core_requests.json` and writes into this copy's shared files. All operations are
idempotent.

You do not need a request for coverage step ids: list plan labels in `meta.json` (§3).

## 7. bionet-tutorial-check (tests)
Test-only crate `crates/bionet-tutorial-check`, suite `tests/suite`. Each test checks every
authored lesson (whatever folders exist):

| test | what |
|---|---|
| `schema_files_valid` | every `tutorial/schema/**/*.json` is JSON with `$schema`/`title`; reader.md present |
| `manifest_consistent` | 8 units in book order, dirs and numbers, lesson ids prefix = unit, order, pages inside the unit range, no duplicates; every unit/lesson folder on disk is in the manifest; unit.json equals the manifest; every authored lesson has lesson.json, meta.json, reader.md |
| `lessons_parse_and_validate` | `Lesson::from_json` + `validate_with_components` (builtins for `any`, builtins + compiled `components/*.bn` for `julia`); id; tier rules; meta.json (steps exist, prerequisites earlier, requires syntax, labs exist); teaching shape; solutions |
| `r0_lessons_pass_on_ref` | every `engine: any` lesson played on bionet-ref with `run_plan` and the reference learner, graded with `check_with`; predictions graded with the correct answer; lessons with Poisson input on seeds 1..20 |
| `julia_lessons_pass` | every `engine: julia` lesson on the Julia engine through `bionet-book-check`'s `Session`/`Library` and `run_plan` (protocols, sweeps, proj params, `check_with`), plus its pins. Skips (passes with a message) only when the engine is unavailable (`BIONET_JULIA` unset and no `julia` on PATH) |
| `julia_runner_smoke` | the same runner on `lessons/10_book_ch2` (proves the runner; same skip rule) |
| `tutorial_pinned_values` | pins of `engine: any` lessons at their tolerance |
| `coverage_complete` | every §8.1/§8.3/§8.4/§8.5 row present (counts: 114 figures, 10 tables), targets are manifest lessons, every step reference of an authored lesson resolves; figures.json agrees with coverage; glossary references resolve |
| `writing_level` | mean ≤ 12.5 words per sentence, none > 30, over lesson texts (summary, step texts, recap, quiz), unit.json, widget captions and reader prose |
| `copyright_lint` | reader directives parse; quotes ≤ 25 words (count verified), ≤ 2 per lesson; no paragraph > 120 words outside `:::original`; no images; `:::book` at the end; anchors, figures, widgets, try chips and glossary links resolve |
| `widget_specs_valid` | each widget against its kind (serde, deny_unknown_fields) + expressions parse and evaluate; svg ids; examples exist |
| `glossary_valid`, `figures_valid`, `core_requests_valid` | the shared files and every unit's requests |

Run (rust-builds.md; dn1 only):
```
dn1-build check                                      # from the repository root (syncs)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; cd ~/code/BioNet-tut-core
export CARGO_TARGET_DIR=~/code/targets/BioNet-tut-core-test PATH=$HOME/tools/nextest:$PATH
export BIONET_JULIA=$HOME/.juliaup/bin/julia
cargo build -p bionet-codegen-julia && export BIONET_CODEGEN_JULIA=$CARGO_TARGET_DIR/debug/bionet-codegen-julia
cargo nextest run -p bionet-tutorial-check
EOF
```
Unit lanes: until this lane is merged, copy `crates/bionet-tutorial-check/`, `tutorial/schema/`
and the four shared JSON files from `/mnt/c/code/BioNet-tut-core` into your copy (they are owned
here; do not edit them), then run the suite in your own dn1 directory. Set
`BIONET_TUTORIAL_ONLY=t02_07_isi_fi,t02_08_euler_methods` to check only some lessons. **Folder
case:** main's folder is `Tutorial/`; on dn1 that is not `tutorial/`. Rename it in your copy first
(`mv Tutorial t && mv t tutorial`, NEEDS TC0) or nothing under `tutorial/` reaches dn1.

---

## 8. Decisions
1. **meta.json sidecar.** bionet-lesson has no tutorial fields and keeps `deny_unknown_fields`;
   rather than ask L-lessonfmt for display-only fields, tier/prerequisites/requires/anchors/
   widgets/figures/pins live in a per-lesson `meta.json` owned by the unit lane (NEEDS TC1 offers
   moving them later).
2. **Coverage steps by plan label.** Rows cite `S<k>` as in the plan; `meta.json` maps steps to
   labels, so unit lanes never need a core request for step ids.
3. **Manifest lists all 78 lessons**; authored = folder exists. No status field to keep in sync.
4. **Pins in meta.json**, so each lesson lands with its pins without touching the checker crate.
5. **Julia runner.** `bionet-book-check`'s lesson runner still uses `network_for_step` + `check`
   (NEEDS LF1 unresolved), which ignores protocols, sweeps and projection parameters. The checker
   therefore drives `bionet_book_check::session::Session` (engine, component loading, chunked
   stepping, protocol cuts) with plans from `Lesson::run_plan`, records with `probe_specs` +
   `stamp`, and grades with `check_with`. Engine spawn mirrors `bionet-book-check`'s CLI.
6. **Expression parser.** `bionet-analysis` evaluates IR `Expr` but has no text parser, and
   bionet-dsl's is crate-private. The checker has a small parser for the grammar of §5.1 (NEEDS TC3
   asks for a public one so the app and the checker share it).
7. **Glossary/coverage/figures as wrapped objects** (`{"schema": 1, ...}`) instead of bare arrays.
8. Manifest `pages` are lists of ranges plus `also_pages` (t04_02 has 120–124 and 143; t04_08
   cites p. 69 outside unit 4).

## 9. Results (2026-11-13)
- Schemas: 14 JSON Schemas in `tutorial/schema/` (common, tutorial, unit, meta, glossary, coverage,
  figures, core_requests, widgets/{common, explorer, field2d, stepper, diagram, sim_mini}) plus
  `reader.md` (directives) and `tools/merge_core_requests.py`.
- Shared files: `tutorial.json` (8 units, 78 lessons with sections, page ranges, tier, needs),
  `coverage.json` (154 section rows, 53 equation rows covering all 426 numbered equations, 114 figure
  rows with 63 S / 24 W / 27 D, 10 tables), `figures.json` (114 entries: page from the PDF, original
  summary, kind, mode, 31 with reference CSVs, 17 `csv_planned`, example links), `glossary.json`
  (88 original terms seeded from the index).
- Unit 0: `tutorial/u00_welcome/unit.json`, `t00_01_welcome/{lesson.json, meta.json, reader.md,
  widgets/w_rate_clock.json}` (R0, bionet-ref; passes on seeds 1..20; 4 pins).
- Merge tool: tested on a scratch copy (add/replace glossary, link, coverage add/set, figure fields,
  manifest fields); second run reports "nothing to merge"; output keeps the committed layout.
- `bionet-tutorial-check` on dn1: 23 tests pass (8 unit tests of the parsers/validators, 15 suite
  tests including `checker_rejects_wrong_runs` and `julia_runner_smoke` on the Julia engine with
  `lessons/10_book_ch2`); clippy clean (`--no-deps`).
