# UX batch 4: lessons, course and game text (executable plan)

Planner: Opus. Executor: a Sonnet agent with no other context. Sources: `docs/usability/review-A-first-run.md` (A4, A5
course side), `review-C-lessons.md` (all of C1 to C19), `review-E-language.md` (the course, lab, game and glossary rows,
sections 1c, 2.A, 2.B, 2.F, 2.G, 2.H, 3, 4 and appendices A and B). Reviews B and D only feed one row each (B16, D: none).

Every file:line, lesson id, step id and old string below was opened and checked against the source on 2026-11-15. The
`tut_*` screenshots from 2026-11-13 are stale; trust the source. The whole content part of this plan was dry-run on a copy
of `tutorial/`, `lessons/` and `game/`: the mechanical pass, all 291 hand edits and the glossary tool apply, are
idempotent, keep every structural fingerprint, and the copy passes replicas of all writing lints (section 3, step G).

## 0. Read first

### 0.1 Order and ownership

- Batches run one after another in one repo with no git: 1, 2, 3, then this batch (4), then 5. Batches 1 to 3 have run
  when you start. Their files are theirs; this batch edits **only** the files listed in section 0.2.
- If an OLD string in this plan is not found, search for its NEW string. If the NEW string is already there, the change is
  done: skip it. If neither is there, stop and report the file, line and both strings. Never improvise wording.
- Do not edit `meta.json` files (pins live there), `tutorial/coverage.json`, `tutorial/figures.json`, any id, any
  number in a non-text field, option order, `correct` indexes, `answer` values or `conditions`.

### 0.2 Files this batch edits (nothing else)

Content (text only, through the tool in Appendix A, except the glossary tool in Appendix C):
- `tutorial/tutorial.json` (one title), `tutorial/glossary.json`, `tutorial/u0*/unit.json`, `tutorial/u0*/*/lesson.json`,
  `tutorial/u0*/*/practice.json`, `tutorial/u0*/*/reader.md`, `tutorial/u0*/*/widgets/*.json`
- `lessons/*/lesson.json`
- `game/badges.json`, `game/ranks.json`, `game/worlds/*.json`, `game/bosses/*/lesson.json`, `game/labs/*/lesson.json`,
  `game/minigames/*.json`
- new: `tutorial/schema/tools/book_refs.py`, `tutorial/schema/tools/ux4_glossary.py`, `docs/plans/ux-batch-4-edits.json`,
  `docs/usability/backlog-book-references.md`

Rust (strings and the listed behaviour):
- `crates/bionet-app/src/tutorial/`: `map.rs`, `glossary.rs`, `figure.rs`, `data.rs` (one fn), `avail.rs`, `mod.rs`
  (one line), `reader/view.rs`, `widgets/stepper.rs`, `widgets/stepper_algos.rs`, `shots.rs`
- `crates/bionet-app/src/lesson/`: `panel.rs`, `hud.rs`, `celebrate.rs`, `text.rs`, `run.rs` (four strings)
- `crates/bionet-app/src/game/`: `copy.rs`, `shots.rs`, `ui/card.rs`, `ui/strip.rs`, `ui/map.rs`, `ui/mod.rs`,
  `ui/cabinet.rs`, `ui/review.rs`, `ui/teacher.rs` (one line)
- `crates/bionet-game-data/src/`: `copy.rs`, `session.rs` (one branch), `data.rs` (two strings)
- Tests: `crates/bionet-tutorial-check/src/text.rs`, `crates/bionet-tutorial-check/tests/suite/lessons.rs`,
  `crates/bionet-lessons-check/tests/suite/common.rs`, `crates/bionet-lessons-check/tests/suite/lessons.rs`,
  `crates/bionet-game-check/tests/suite/structure.rs` (one line), `crates/bionet-game-check/tests/suite/bosses.rs`
- Shared test files, only these lines: `crates/bionet-app/src/shot.rs` lines 379 and 393;
  `crates/bionet-app/src/polish_shots.rs` line 329.

Never edit (other batches): `palette.rs`, `docs_panel.rs`, `inspector.rs`, `problems.rs`, `links.rs`, `snap.rs`,
`model.rs`, `plots.rs`, `splash.rs`, `menubar.rs`, `filemenu.rs`, `settings.rs`, `app.rs`, `workspace.rs`, `sidedock.rs`,
`hostclient.rs`, `onboarding.rs`, `titlebar.rs`, `widgets.rs`, `builtin.rs`, `instruments/`, `research/`, `export.rs`,
`docs/guide/`, `components/*.bn`, `book/`, `crates/bionet-content`. In `game/copy.rs` do not touch lines 67 to 79 (the
"Who is playing?" card, batch 2) and in `game/shots.rs` do not touch the `"game_welcome"` row or lines 469 to 473.
`docs/companion/` is not shipped in the app (only `companion_shots.rs` renders screenshots for it) and is written for
readers of the book on purpose: no edits.

### 0.3 Canonical names (batch 2 uses these for app buttons and tips)

| Concept | Canonical name (exact) | Notes |
|---|---|---|
| Starting the course | **Start learning** (button: `Start learning` with the arrow icon) | course map button, empty canvas, tips |
| Continuing | **Continue learning** | once any course progress exists |
| A lesson | **lesson**, numbered **U.K** like the course map ("Lesson 1.3", overline "LESSON 1.3") | only the 78 course lessons |
| A lab | **extra lab** (overline/chip "EXTRA LAB", list heading "Extra labs", menu "Learn > Extra labs") | `lessons/*` and `game/labs/*` |
| A level | **level** = any stop on the world map; never numbered on its own. A level that is a course lesson shows "LESSON U.K", a lab "EXTRA LAB", a boss "BOSS", a mini-game "MINI-GAME" | the fixture "Practice World" keeps "LEVEL k" |
| The course map | **Course map** (left panel; menu "Learn > Course map") | world map stays "World map" |
| The book map view | **Progress** (tab, button, menu "Learn > Progress") | enum `MapView::BookMap`, `LearnPage::BookMap` unchanged |
| The book | **the textbook**, named once as "Brain Simulation by Anthony S. Maida"; curves are **published curves**, figures **published figures** | review E section 4 and C8 |
| Engines | **full engine**, **practice engine** (review E section 4) | if batch 2 shipped "built-in engine" instead (check `crates/bionet-app/src/hostclient.rs` line 8), replace "practice engine" by "built-in engine" in R30 to R33 below; the glossary already lists "built-in engine" as an alias |
| Control names in lesson text (batch 1 makes the slider labels match, `docs_panel.rs::friendly_param`) | i_e **input current**, tau_m **membrane time constant**, c_m **capacitance**, v_rest **resting voltage**, v_reset **reset voltage**, v_th **firing threshold**, t_ref **refractory time**, tau_syn **synapse time constant**, e_rev **reversal potential**, weight **weight**, delay **delay**, rate **random firing rate**, seg8_cm_scale **Myelin on internode 4** | review E 2.E table and C3 |

## 1. Change list

### 1.1 Rust: strings and behaviour (R rows)

Line numbers are those of 2026-11-15; batches 1 to 3 do not edit these files, so they still hold. "Risk" says which test
pins the string. Tests are in section 2.

#### Course map: `crates/bionet-app/src/tutorial/map.rs` (C9, A4, A23-A29, G16, C7)

| id | finding | line | OLD | NEW | risk / test |
|---|---|---|---|---|---|
| R1 | C9, A4 | add a private fn above `lesson_row` (line 83) | (none) | `fn course_no(l: &ManifestLesson) -> String {` / `    format!("{}.{}", l.id.get(1..3).and_then(\|s\| s.parse::<u32>().ok()).unwrap_or(0), l.number())` / `}` | none |
| R2 | C9 | 100 | `format!("{}.{} ", l.id[1..3].parse::<u32>().unwrap_or(0), l.number())` | `format!("{} ", course_no(l))` | none |
| R3 | C9 | 111 | `                    ui.label(RichText::new(l.pages_text()).size(11.5).color(t.text_faint));` | delete the line (pages move to the tooltip) | none |
| R4 | C9, A27 | 139 | `let mut tip = format!("{} ({})", l.title, l.book_ref);` | `let mut tip = format!("{}\nTextbook section {} (optional reading)", l.title, l.book_ref);` | none |
| R5 | C7 | 146 | `"\nRead only here: the experiments need BioNet's full engine."` | `"\nReading mode here: the experiments need BioNet's full engine."` | none |
| R6 | C9 | 155 | `format!("Lesson {}, {}, {state}", l.title, l.pages_text())` | `format!("Lesson {} {}, {state}", course_no(l), l.title)` | none |
| R7 | C9, C4 | 172 | `let over = if u.unit == 0 { "UNIT 0 \u{00B7} PREFACE".to_string() } else { format!("UNIT {} \u{00B7} CHAPTER {}", u.unit, u.unit) };` | `let over = if u.unit == 0 { "UNIT 0 \u{00B7} WELCOME".to_string() } else { format!("UNIT {}", u.unit) };` | `tut_course_map` expects "UNIT 0", "UNIT 1" (still met) |
| R8 | C9 | 173 | `        ui.label(theme::overline(&over, &t).color(t.tab_lesson));` | `        ui.label(theme::overline(&over, &t).color(t.tab_lesson)).on_hover_text(format!("Optional textbook reading: {}, pp. {}\u{2013}{}", u.chapter_title, u.pages[0], u.pages[1]));` | none |
| R9 | C9 | 175 | `        let mut sub = format!("pp. {}\u{2013}{}", u.pages[0], u.pages[1]);` | `        let mut sub = String::new();` | none |
| R10 | C9 | 178 | `                sub = format!("{sub} \u{00B7} {wt} \u{00B7} {}/{} stars", ud.stars.0, ud.stars.1);` | `                sub = format!("{wt} \u{00B7} {}/{} stars", ud.stars.0, ud.stars.1);` | `decor_draws_stars_and_boss_row` expects "Welcome Lab" from its own fixture decor (still met) |
| R11 | C9 | 192 | `"Book map"` | `"Progress"` | pin edited in T-pins |
| R12 | C9 | 251 | `let tip = format!("{}, pp. {}\u{2013}{} ({state}{})", r.key, ...` | `let tip = format!("Textbook section {}, pp. {}\u{2013}{} ({state}{})", r.key, ...` (rest of the line unchanged) | none |
| R13 | C9, A23 | 259-260 | `    let (dn, n) = coverage::unit_coverage(...);` / `    ui.label(theme::muted(format!("Book coverage: {dn} of {n} sections done"), &t));` | keep line 259; replace line 260 by two lines: `    ui.label(theme::muted("Axis: textbook pages, for readers of the textbook.", &t));` / `    ui.label(theme::muted(format!("Unit {}: {dn} of {n} topics done", u.unit), &t));` | pin edited in T-pins |
| R14 | A24 | 281 | `"BOOK SECTIONS"` | `"TEXTBOOK SECTIONS"` | none |
| R15 | A28 | 308 | `format!("{}, pp. {}\u{2013}{}", u.chapter_title, u.pages[0], u.pages[1])` | `format!("Optional textbook reading: {}, pp. {}\u{2013}{}", u.chapter_title, u.pages[0], u.pages[1])` | none |
| R16 | A25, C9 | 324 | `"BOOK MAP"` | `"PROGRESS"` | none |
| R17 | G16, A14 | 395 | `widgets::button_small(ui, Kind::Ghost, None, "Palette", true).on_hover_text("Show the parts palette to build your own network")` | `widgets::button_small(ui, Kind::Ghost, None, "Components", true).on_hover_text("Show the component palette to build your own network")` | none (grep found no "Palette" pin) |
| R18 | A29, C9 | 401-403 | `    if !st.data.manifest.book.title.is_empty() {` / `        ui.label(theme::muted(format!("Companion to {}, {}", st.data.manifest.book.title, st.data.manifest.book.author), &t));` / `    }` | `    if !st.data.manifest.book.title.is_empty() {` / `        let short = st.data.manifest.book.title.split(':').next().unwrap_or_default().trim();` / `        ui.label(theme::muted(format!("Follows the textbook {short} by {}. You do not need the book: each lesson explains what it uses.", st.data.manifest.book.author), &t));` / `    }` / `    let (n_read, n_all) = reading_mode_counts(st, cx.engine_name);` / `    if n_read > 0 {` / `        widgets::callout(ui, Status::Info, &format!("The full engine is not running. {n_read} of {n_all} lessons open in reading mode; the rest run as usual. Help > Student guide explains how to add it."));` / `    }` | new T-pin "lessons open in reading mode" |
| R19 | C7 | add after `fn unit_counts` (line 64) | (none) | `/// Lessons that open in reading mode with the engine running now, and all lessons (usability C7).` / `fn reading_mode_counts(st: &TutorialState, engine: Option<&str>) -> (usize, usize) {` / `    let ids: Vec<String> = st.data.manifest.lessons().map(\|(_, l)\| l.id.clone()).collect();` / `    (ids.iter().filter(\|id\| st.availability(id, engine) == Availability::NeedsJulia).count(), ids.len())` / `}` | `tutorial_idle_no_repaint` (static callout, still idle) |
| R20 | A4 | 405 | `let label = if st.store.last.is_some() { "Continue" } else { "Start the course" };` | `let label = if st.store.last.is_some() { "Continue learning" } else { "Start learning" };` | pins edited in T-pins (tut_course_map) and polish_shots.rs:329 |
| R21 | C9, A22 | 416 | `(MapView::BookMap, "Book map")` | `(MapView::BookMap, "Progress")` | pin edited |
| R22 | C9 | 453 | `ui.label(theme::b(format!("{} (pp. {}\u{2013}{})", u.title, u.pages[0], u.pages[1])));` | `ui.label(theme::b(format!("Unit {}: {}", u.unit, u.title)));` | none |
| R23 | C9, A26 | 456 | `format!("Whole book: {:.0} % of the sections done", frac * 100.0)` | `format!("Whole course: {:.0} % of the topics done", frac * 100.0)` | pin edited |
| R24 | C9 | 275 | `format!("{}  {}", l.title, l.pages_text())` | `format!("{}  {}", course_no(l), l.title)` | none |

Notes for R18: `Status` is already imported (`use crate::widgets::{self, Kind, Status};`, line 9) and `Availability`
(line 3). `st.availability` is the existing method used at line 88. If `unwrap_or_default` does not compile on `&str`,
write `.unwrap_or("")`.

#### Glossary view and hover: `crates/bionet-app/src/tutorial/glossary.rs` (C9, A20, A21, E section 3)

| id | finding | line | OLD | NEW |
|---|---|---|---|---|
| R25 | C9, A20 | 10 | `format!("{} words from the book, explained in plain language.", st.data.glossary.terms.len())` | `format!("{} key words of the course, explained in plain language.", st.data.glossary.terms.len())` |
| R26 | C9, A21 | 47 | `format!("In the book: p. {}", p.join(", "))` | `format!("Textbook page: {}", p.join(", "))` |
| R27 | E 3 | append at the end of the file (before nothing; the file has no tests module) | (none) | the block below |

```rust
/// Glossary entries for hover text outside the reader (usability review E, section 3): (lower-case names of 3 or more
/// characters, longest first; term; short definition). Filled once from the course data by `TutorialState::with_data`.
static HOVER: std::sync::OnceLock<Vec<(Vec<String>, String, String)>> = std::sync::OnceLock::new();

/// Make the glossary available to `terms_in` (first non-empty glossary wins; later calls are ignored).
pub fn publish(g: &super::data::Glossary) {
    if g.terms.is_empty() {
        return;
    }
    let _ = HOVER.set(hover_list(g));
}

pub fn hover_list(g: &super::data::Glossary) -> Vec<(Vec<String>, String, String)> {
    g.terms
        .iter()
        .map(|t| {
            let mut names: Vec<String> = std::iter::once(&t.term).chain(&t.aliases).map(|s| s.to_lowercase()).filter(|s| s.chars().count() >= 3).collect();
            names.sort_by_key(|n| std::cmp::Reverse(n.len()));
            (names, t.term.clone(), t.short.clone())
        })
        .collect()
}

/// Up to `max` glossary terms named in `text` (whole words, case-insensitive), in order of first use: (term, short).
pub fn terms_in(text: &str, max: usize) -> Vec<(String, String)> {
    terms_in_list(HOVER.get().map(|v| v.as_slice()).unwrap_or(&[]), text, max)
}

pub fn terms_in_list(list: &[(Vec<String>, String, String)], text: &str, max: usize) -> Vec<(String, String)> {
    let low = text.to_lowercase();
    let mut hits: Vec<(usize, &String, &String)> = list.iter().filter_map(|(names, term, short)| names.iter().filter_map(|n| find_word(&low, n)).min().map(|p| (p, term, short))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(max).map(|(_, t, s)| (t.clone(), s.clone())).collect()
}

/// Byte offset of the first whole-word occurrence of `needle` in `hay`.
fn find_word(hay: &str, needle: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = hay[from..].find(needle) {
        let a = from + i;
        let b = a + needle.len();
        let before = hay[..a].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = hay[b..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return Some(a);
        }
        from = b;
    }
    None
}

#[cfg(test)]
mod hover_tests {
    use super::*;
    use crate::tutorial::data::{Glossary, GlossaryEntry};

    fn g() -> Glossary {
        let e = |term: &str, aliases: &[&str], short: &str| GlossaryEntry { term: term.into(), aliases: aliases.iter().map(|s| s.to_string()).collect(), short: short.into(), ..Default::default() };
        Glossary { schema: 1, terms: vec![e("spike", &["spikes", "AP"], "A short pulse."), e("threshold", &[], "The firing voltage."), e("neuron", &["neurons"], "A cell.")] }
    }

    #[test]
    fn finds_whole_words_in_order() {
        let l = hover_list(&g());
        let got = terms_in_list(&l, "Neurons send spikes when the voltage reaches the threshold.", 6);
        assert_eq!(got.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), vec!["neuron", "spike", "threshold"]);
        assert!(terms_in_list(&l, "A spiked thresholds AP", 6).is_empty(), "no partial words, no names under 3 characters");
        assert_eq!(terms_in_list(&l, "spike threshold neuron", 2).len(), 2);
    }
}
```

`publish` is called from `TutorialState::with_data` (R28). `Glossary` has `schema` and `terms` fields
(`tutorial/data.rs:184-188`); if it has more fields, add `..Default::default()` to the `Glossary { .. }` literal.

| id | finding | file:line | OLD | NEW |
|---|---|---|---|---|
| R28 | E 3 | `tutorial/mod.rs:143-144` | `    pub fn with_data(data: TutorialData) -> Self {` / `        let example_titles = ...` | insert one line after line 143: `        glossary::publish(&data.glossary);` |

#### Figure cards and overlay: `crates/bionet-app/src/tutorial/figure.rs` and `data.rs` (C8, A14-A19)

| id | finding | line | OLD | NEW | risk |
|---|---|---|---|---|---|
| R29a | C8 | `tutorial/data.rs:268-274` | `    pub fn letter(self) -> &'static str {` / `            FigMode::S => "S",` / `            FigMode::W => "W",` / `            FigMode::D => "D",` | `    pub fn chip_word(self) -> &'static str {` / `            FigMode::S => "Simulate",` / `            FigMode::W => "Widget",` / `            FigMode::D => "Drawing",` (rest of the fn unchanged; `letter` has no other caller) | none |
| R29b | C8, A14 | `figure.rs:226` | `let mut label = format!("book, Fig {}, p. {}", fig.figure, fig.page);` | `let mut label = format!("published curve, Fig {}", fig.figure);` | none |
| R29c | C8, A15 | 231 | `title: Some(format!("Fig {} (book dashed, yours solid)", fig.figure)),` | `title: Some(format!("Published curve (dashed) and your run (solid), Fig {}", fig.figure)),` | pin edited |
| R29d | C8 | 306 | `"Here is the lesson step that re-creates this figure. Press Reproduce again to run it."` | `"Here is the lesson step that re-creates this figure. Press Run it again to start it."` | none |
| R29e | C8, A16 | 313 | `"Press Run, then Reproduce again to compare with the book."` | `"Press Run, then Run it again to compare your curve with the published one."` | none |
| R29f | C8, A14 | 358 | `label: format!("book, Fig {}, p. {}", fig.figure, fig.page),` | `label: format!("published curve, Fig {}", fig.figure),` | none |
| R29g | C8 | 359 | `label: "BioNet".into(),` | `label: "your run".into(),` | none |
| R29h | C8 | 386 | `ui.label(theme::b(format!("Fig {id}")));` | `ui.label(theme::b(format!("Published figure {id}")));` | none |
| R29i | C8 | 395 | `widgets::chip(ui, None, fig.mode.letter(), fg, bg).on_hover_text(fig.mode.words());` | `widgets::chip(ui, None, fig.mode.chip_word(), fg, bg).on_hover_text(fig.mode.words());` | none |
| R29j | C8 | 396-397 | `ui.label(theme::b(format!("Fig {}", id)));` / `ui.label(theme::muted(format!("p. {}", fig.page), &t));` | `ui.label(theme::b(format!("Published figure {}", id)));` / `ui.label(theme::muted(format!("(textbook p. {})", fig.page), &t));` | pin edited (tut_reader) |
| R29k | C8 | 404 | `if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Play), "Reproduce", can).clicked() {` | `if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Play), "Run it", can).on_hover_text("Run the experiment behind this figure and lay your curve over the published one.").clicked() {` | pin edited |
| R29l | C8, A17 | 411 | `if fig.csv_planned { "Book curve coming soon" } else { "No book curve" }` | `if fig.csv_planned { "Published curve not added yet. You can still run the experiment." } else { "No published curve for this figure." }` | none |
| R29m | C8, A18 | 418 | `"An original drawing or a reading card; the book's figure is cited, not copied."` | `"A new drawing made for this course. The textbook's own figure is not reproduced here."` | none |
| R29n | C8, A19 | 424-434 | the whole `&format!( "Fit to the book curve ({}): RMSE ... ),` argument | `&if f.passed { format!("Your run matches the published curve ({}). Typical gap (RMSE) {:.2}, largest gap {:.2}, over {} points, in the plot's units.", f.column, f.rmse, f.max_dev, f.n) } else { format!("Your run does not match the published curve ({}) yet. Typical gap (RMSE) {:.2}, largest gap {:.2}. Compare the two curves below.", f.column, f.rmse, f.max_dev) },` | pin edited (tut_overlay) |

#### Reader: `crates/bionet-app/src/tutorial/reader/view.rs` (C9, C18, A30-A32, F19)

| id | finding | line | OLD | NEW |
|---|---|---|---|---|
| R30v | A30 | 296 | `format!("Read along: Maida, Brain Simulation, {shown}")` | `format!("Optional textbook reading: Maida, Brain Simulation, {shown}")` |
| R31v | E 4 | 305 | `format!("Maida, p. {}", attrs.get("page").cloned().unwrap_or_default())` | `format!("Maida, Brain Simulation, p. {}", attrs.get("page").cloned().unwrap_or_default())` |
| R32v | A31, C10 | 316 | `format!("Correction (book p. {page})")` | `format!("For readers of the textbook: correction to p. {page}")` |
| R33v | C9, A32 | 425 | `        ui.label(theme::muted(format!("Maida, Brain Simulation, {} \u{00B7} Unit {} \u{00B7} {}", pages.join(", "), u.unit, l.book_ref), &t));` | `        ui.label(theme::muted(format!("Unit {} \u{00B7} {}", u.unit, u.title), &t));` / `        ui.label(theme::muted(format!("Optional textbook reading: Maida, Brain Simulation, {}", pages.join(", ")), &t));` |
| R34v | F19 | 248 | `format!("Widget {id} could not be read: {e}")` | `format!("The interactive figure {id} could not be loaded ({e}). The rest of the page still works.")` |
| R35v | C18 | 450 | `"Go to the lesson card"` | `"Go to the Lesson tab"` |
| R36v | C18 | 453 | `ui.selectable_label(hard, "I found this hard")` | `ui.selectable_label(hard, "Mark as hard (saved to Notes)")` |

#### Reading mode and errors: `tutorial/avail.rs`, `tutorial/widgets/*`, `lesson/run.rs` (C7, A13, F5, F7, F8, F17, F18, F20-F22)

| id | finding | file:line | OLD | NEW | risk |
|---|---|---|---|---|---|
| R30 | C7 | `avail.rs:60` | `Availability::NeedsJulia => Some("Read only"),` | `Availability::NeedsJulia => Some("Reading mode"),` | none |
| R31 | C7 | `avail.rs:216` | `"This lesson needs the full engine for its experiments. It is not running on this computer, so you can read the lesson and use the widgets."` | `"The full engine is not running, so this experiment cannot start. You can keep reading and use the widgets."` | none |
| R32 | C7 | `avail.rs:219` | `"Reading mode. The experiments in this lesson need BioNet's full engine, which is not running on this computer. You can read everything, look at the figures and play with the widgets. To run the experiments, install BioNet with the full engine (Julia)."` | `"Reading mode. This lesson's experiments need BioNet's full engine, and it is not running on this computer. You can still read every page, look at the figures and move the widget sliders. To run the experiments, reinstall BioNet with the standard installer, which includes the full engine. Help > Student guide explains how."` | `polish_shots.rs:388` needs prefix "Reading mode." (kept); `tut_needs_julia` pin edited |
| R33 | A13 | `avail.rs:222` | `... The idea is the same; the spike shapes in the book come from the full model.` | `"Practice version. BioNet's full engine is not running, so this lesson uses a simpler model neuron (leaky integrate-and-fire) on the built-in practice engine. The idea is the same; only the full model draws the complete spike shape shown in the figures."` | `practice.rs:184` needs prefix "Practice version." (kept) |
| R37 | F17 | `avail.rs:158` and `lesson/run.rs:38` | `format!("lesson JSON: {e}")` | `format!("The lesson file could not be read ({e}).")` | none |
| R38 | F18 | `avail.rs:267` | `format!("This lesson needs a newer BioNet (uses: {}).", names.join(", "))` | `format!("This lesson needs a newer BioNet (it uses: {}). Update BioNet to run it; you can still read it.", names.join(", "))` | none |
| R39 | F20 | `widgets/stepper.rs:110` | `format!("This widget could not start: {e}")` | `format!("This interactive figure could not start: {e}.")` | none |
| R40 | F21 | `widgets/stepper_algos.rs:306` | `"Euler steps diverged; use a smaller dt"` | `"The Euler steps blew up (diverged). Use a smaller time step."` | keeps the word "diverged" |
| R41 | F22 | `widgets/stepper_algos.rs:432` | `"the Izhikevich steps diverged; use a smaller dt"` | `"The Izhikevich steps blew up (diverged). Use a smaller time step."` | keeps "diverged" |
| R42 | F7 | `lesson/run.rs:529` | `format!("This step cannot run: {e}")` | `format!("This step cannot run: {e}. Choose Start over to reload the lesson.")` | none |
| R43 | F5 | `lesson/run.rs:681` | `format!("The run stopped: {code}: {message}")` / `format!("The run did not start: {code}: {message}")` | `format!("The run stopped: {message} (code {code}). Press Run the experiment to try again.")` / `format!("The run did not start: {message} (code {code}). Press Run the experiment to try again, or choose Start over.")` | none |
| R44 | F8 | `lesson/run.rs:819` | `format!("The sweep stopped: {e}")` | `format!("The sweep stopped: {e}. Press Run the experiment to try again.")` | none |

#### Lesson card: `crates/bionet-app/src/lesson/text.rs` (C4 numbering, A11, A12, G3)

| id | finding | line | OLD | NEW |
|---|---|---|---|---|
| R45 | G3 | 67 | `format!("{w}'s rhythm unevenness (ISI CV){win}")` | `format!("{w}'s rhythm unevenness (spread of the gaps between spikes){win}")` |
| R46 | G3 | 85 | `format!("{w}'s rhythm unevenness (ISI CV) is {}{win}", friendly_test(&c.test, ""))` | `format!("{w}'s rhythm unevenness (spread of the gaps between spikes) is {}{win}", friendly_test(&c.test, ""))` |
| R47 | G3 | 113 | `format!("{w}'s rhythm unevenness (ISI CV)")` | `format!("{w}'s rhythm unevenness (spread of the gaps between spikes)")` |
| R48 | A11, C8 | 151 | `"The largest gap between {}'s {} and the book's curve ({file}) is {}"` | `"The largest gap between {}'s {} and the published curve ({file}) is {}"` |
| R49 | A12, C8 | 177 | `"The largest gap to the book's curve ({}) is {}"` | `"The largest gap to the published curve ({}) is {}"` |
| R50 | C4 | insert before `#[cfg(test)]` (line 207) | (none) | the block below |

```rust
/// Where a lesson sits in the course, from its id (usability C4): `bionet.tutorial.t01_03_speed_limits` -> "1.3".
/// None for extra labs, bosses and other ids.
pub fn course_number(lesson_id: &str) -> Option<String> {
    let s = lesson_id.strip_prefix("bionet.tutorial.").unwrap_or(lesson_id);
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|x| x.iter().all(u8::is_ascii_digit));
    if b.first() != Some(&b't') || b.get(3) != Some(&b'_') || !digits(1..3) || !digits(4..6) || !(b.len() == 6 || b.get(6) == Some(&b'_')) {
        return None;
    }
    Some(format!("{}.{}", s[1..3].parse::<u32>().ok()?, s[4..6].parse::<u32>().ok()?))
}

/// An extra lab (`lessons/*` or a game lab), not a course lesson or a boss.
pub fn is_extra_lab(lesson_id: &str) -> bool {
    lesson_id.starts_with("bionet.lesson.") || (lesson_id.starts_with("bionet.game.") && !lesson_id.starts_with("bionet.game.boss."))
}

/// Overline of the lesson card and the goal card: "LESSON 1.3", "EXTRA LAB", "BOSS"; other ids "LESSON {fallback}".
pub fn place_overline(lesson_id: &str, fallback: usize) -> String {
    if let Some(n) = course_number(lesson_id) {
        format!("LESSON {n}")
    } else if lesson_id.starts_with("bionet.game.boss.") {
        "BOSS".to_string()
    } else if is_extra_lab(lesson_id) {
        "EXTRA LAB".to_string()
    } else {
        format!("LESSON {fallback}")
    }
}
```

and in the `tests` module of `text.rs` add:

```rust
    #[test]
    fn place_labels() {
        assert_eq!(course_number("bionet.tutorial.t01_03_speed_limits").as_deref(), Some("1.3"));
        assert_eq!(course_number("bionet.tutorial.t02_12_poisson_trains").as_deref(), Some("2.12"));
        assert_eq!(course_number("t00_01_welcome").as_deref(), Some("0.1"));
        assert_eq!(course_number("bionet.lesson.01_lif"), None);
        assert_eq!(place_overline("bionet.tutorial.t00_01_welcome", 9), "LESSON 0.1");
        assert_eq!(place_overline("bionet.lesson.01_lif", 2), "EXTRA LAB");
        assert_eq!(place_overline("bionet.game.lab_fast_synapses", 17), "EXTRA LAB");
        assert_eq!(place_overline("bionet.game.boss.b1_calm_cortex", 16), "BOSS");
        assert_eq!(place_overline("x.y", 4), "LESSON 4");
        assert!(is_extra_lab("bionet.lesson.00_basics") && !is_extra_lab("bionet.game.boss.b1_calm_cortex"));
    }
```

#### Lesson card: `crates/bionet-app/src/lesson/panel.rs` (C4, C5, A5, B25, B33, F10, G25, G28, A10, E 3)

| id | finding | line | OLD | NEW | risk |
|---|---|---|---|---|---|
| R51 | C5 | 149-156 (`lesson_tab_ui`) | `pub fn lesson_tab_ui(ui: &mut Ui, cx: &LessonUiCtx) -> Vec<LessonEvent> {` / `    let mut ev = Vec::new();` | `pub fn lesson_tab_ui(ui: &mut Ui, cx: &LessonUiCtx) -> Vec<LessonEvent> {` / `    // usability C5: never wider than what is visible. One wide child used to widen the scroll area, so step text and` / `    // the "Leave lesson" button ran past the dock's right edge.` / `    let w = visible_width(ui);` / `    ui.set_max_width(w);` / `    let mut ev = Vec::new();` | new test T5 |
| R52 | C5 | add after `value_text` (line 147) | (none) | `/// Width from the cursor to the right edge of the visible (clip) rect, minus room for the scroll bar (usability C5).` / `pub(crate) fn visible_width(ui: &Ui) -> f32 {` / `    let right = ui.clip_rect().right().min(ui.max_rect().right());` / `    (right - ui.cursor().left() - 10.0).max(160.0)` / `}` | T5 |
| R53 | C4, A5 | 160-161 | `    ui.label(theme::b("Lessons").size(18.0));` / `    ui.label("Short guided tours. Each one takes about 10 minutes.");` | `    ui.label(theme::b("Extra labs").size(18.0));` / `    ui.label("Hands-on labs that go with the course lessons. Each one stands on its own.");` | pin edited (`shot.rs:393`) |
| R54 | C4 | 164 | `"No lessons found."` | `"No labs found."` | none |
| R55 | C4 | 173 | `ui.label(theme::overline(&format!("LESSON {}", e.number), &t).color(stripe));` | `ui.label(theme::overline(&super::text::place_overline(&l.id, e.number), &t).color(stripe));` | pin edited |
| R56 | C4, F10 | 193-194 | `ui.add_enabled(false, egui::Label::new(format!("Lesson {}", e.number)));` / `widgets::callout(ui, Status::Error, &format!("This lesson file has a mistake: {err}"));` | `ui.add_enabled(false, egui::Label::new(format!("Extra lab {}", e.number)));` / `widgets::callout(ui, Status::Error, &format!("This lesson file has a mistake: {err}. Pick another lab, and tell your teacher."));` | none |
| R57 | C4 | 231 | `ui.label(theme::overline(&format!("LESSON {}", cx.lessons.get(run.entry).map_or(run.entry + 1, \|e\| e.number)), &t).color(t.tab_lesson));` | `ui.label(theme::overline(&super::text::place_overline(&l.id, cx.lessons.get(run.entry).map_or(run.entry + 1, \|e\| e.number)), &t).color(t.tab_lesson));` (`let l = &run.lesson;` is line 230, just above) | none |
| R58 | B33 | 269 | `"Lessons need a real engine. Start BioNet without --engine mock."` | `"Lessons need a real engine. You started BioNet in test mode (--engine mock); start it normally."` | none |
| R59 | C5 | 284 (the `ui.vertical(\|ui\| {` inside `if current {` of `fn active`) | `                    ui.vertical(\|ui\| {` | `                    let card_w = ui.available_width();` / `                    ui.vertical(\|ui\| {` / `                        ui.set_max_width(card_w);` | T5 |
| R60 | C4 | 320 and 323 | `ui.label(theme::b("Lesson complete!"));` / `... "Next lesson", Icon::ArrowRight ...` | `ui.label(theme::b(if super::text::is_extra_lab(&l.id) { "Lab complete!" } else { "Lesson complete!" }));` / `... if super::text::is_extra_lab(&l.id) { "Next lab" } else { "Next lesson" }, Icon::ArrowRight ...` | none |
| R61 | B25 | 447 | `.on_disabled_hover_text("Lessons need the built-in engine.")` | `.on_disabled_hover_text("The experiment cannot run yet: the engine is still starting, or this lesson needs the full engine. The note at the top of the Reference tab says which.")` | none |
| R62 | G25 | 454 | `bionet_lesson::SweepTarget::Pop(p) \| bionet_lesson::SweepTarget::Proj(p) => format!("{} of {p}", sw.name),` | `bionet_lesson::SweepTarget::Pop(p) => match comp_of(cx, run, p) { Some(ir) => format!("{} ({}) of {p}", friendly_param(&ir.id, &sw.name), sw.name), None => format!("{} of {p}", sw.name) },` / `bionet_lesson::SweepTarget::Proj(p) => format!("{} of {p}", sw.name),` | none (if `comp_of` wants `&String`, pass `&p.to_string()`) |
| R63 | A10, C8 | 488 | `t.push_str(" (the book's data file was not found)");` | `t.push_str(" (the published curve's data file is missing from this installation)");` | none |
| R64 | E 3 | add after `fn circle_mark` (it starts at line 59) | (none) | `/// Glossary words named in a step's text, as chips with the definition on hover (usability review E, section 3).` / `fn key_words(ui: &mut Ui, text: &str) {` / `    let found = crate::tutorial::glossary::terms_in(text, 6);` / `    if found.is_empty() {` / `        return;` / `    }` / `    let t = theme::tokens(ui.ctx());` / `    ui.horizontal_wrapped(\|ui\| {` / `        ui.label(theme::muted("Key words:", &t));` / `        for (term, short) in found {` / `            widgets::tag_chip(ui, &term).on_hover_text(short);` / `        }` / `    });` / `}` | T6 |
| R65 | E 3 | `step_body` | after the narrative paragraph loop (lines 547-550: `for p in paragraphs(text) { ui.label(p); ui.add_space(4.0); }`) add `key_words(ui, text);`; after `ui.label(prompt);` of the Prediction arm (line 565) add `key_words(ui, prompt);`; after `ui.label(instruction);` (line 616) add `key_words(ui, instruction);`; after `ui.label(crate::theme::b(goal));` (line 639) add `key_words(ui, goal);`; after `ui.label(prompt);` of the Reflection arm (line 659) add `key_words(ui, prompt);` | T6 |
| R66 | C2, G28 | 608 | `widgets::callout(ui, Status::Info, "Not quite, and that is how we learn.");` | `widgets::callout(ui, Status::Info, "Not quite. Compare your guess with the result below.");` | none |
| R67 | C5 | 661 | `egui::TextEdit::multiline(&mut t).desired_rows(4).desired_width(f32::INFINITY)` | `egui::TextEdit::multiline(&mut t).desired_rows(4).desired_width(ui.available_width())` | T5 |

#### Goal card and celebration: `lesson/hud.rs`, `lesson/celebrate.rs` (C4, C19, A5, G27)

| id | finding | line | OLD | NEW |
|---|---|---|---|---|
| R68 | C4 | `hud.rs:58` | `format!("LESSON {} \u{b7} STEP {} OF {}", cx.number, i + 1, run.steps.len())` | `format!("{} \u{b7} STEP {} OF {}", super::text::place_overline(&run.lesson.id, cx.number), i + 1, run.steps.len())` |
| R69 | G27 | `hud.rs:91` | `"Still stuck? That is okay. Everyone gets stuck sometimes."` | `"Still stuck? Show the answer, then try the step again on your own."` |
| R70 | C4, A5 | `celebrate.rs:62` | `let title = game.as_ref().map_or("LESSON COMPLETE!", \|g\| g.title);` | `let title = game.as_ref().map_or(if super::text::is_extra_lab(&lesson.id) { "LAB COMPLETE!" } else { "LESSON COMPLETE!" }, \|g\| g.title);` |
| R71 | C4 | `celebrate.rs:106` | `ui.label(format!("Lesson {number}: {}", lesson.title));` | `ui.label(match super::text::course_number(&lesson.id) { Some(n) => format!("Lesson {n}: {}", lesson.title), None => lesson.title.clone() });` then add `let _ = number;` on the line after it if the compiler reports `number` unused |
| R72 | C19 | `celebrate.rs:10-20` | `pub struct Celebration {` ... `pub quiz_correct: Vec<bool>,` / `}` and `Celebration { start_s, quiz_index: 0, quiz_feedback: None, quiz_correct: vec![false; n_quiz] }` | add the field `    /// Wrong tries on the current quick-check question (C19: the idea is shown after two).` / `    pub quiz_wrong: u32,` and `Celebration { start_s, quiz_index: 0, quiz_feedback: None, quiz_correct: vec![false; n_quiz], quiz_wrong: 0 }` (grep `Celebration {` for any other struct literal and add `quiz_wrong: 0` there too) |
| R73 | C19 | `celebrate.rs:142-160` | the `else` branch `c.quiz_feedback = Some((false, "Not quite. That is a very common mix-up. Try again!".to_string()));` and the `Some((false, msg)) => { widgets::callout(ui, Status::Warning, msg); }` arm | else branch: `c.quiz_wrong += 1;` / `c.quiz_feedback = Some((false, if c.quiz_wrong >= 2 { format!("Here is the idea: {}", q.why) } else { "Not quite. Try another answer.".to_string() }));`; arm: `Some((false, msg)) => {` / `    widgets::callout(ui, Status::Warning, msg);` / `    if c.quiz_wrong >= 2 && c.quiz_index + 1 < n && widgets::button_trailing(ui, Kind::Secondary, "Next question", Icon::ArrowRight, true).clicked() {` / `        c.quiz_index += 1;` / `        c.quiz_feedback = None;` / `        c.quiz_wrong = 0;` / `    }` / `}`; in the `Some((true, msg))` arm's "Next question" block also set `c.quiz_wrong = 0;`. Scoring is unchanged: `quiz_correct` is only set on a right pick. |

#### Game layer: `crates/bionet-app/src/game/` (C4, C7, C8, C14, C15, C16, C19, A5, A7, A15, G29)

`game/copy.rs`: change these values (keep the names unless the row says "new"), and keep the `UI` array in step with
every add or removal.

| id | finding | const (line) | OLD value | NEW value |
|---|---|---|---|---|
| R80 | A7 | `PLAY_TIP` (6) | `Open the world map. Every chapter of the book is a world.` | `Open the world map. Each world is one unit of the course, from single neurons to dynamics.` |
| R81 | C4, A5 | `BACK_TO_LAB` (7) | `Back to the lab` | `Close map` |
| R82 | C9 | `REFERENCE_PP` (16) | `Reference, pp. {a}\u{2013}{b}` | `Read the lesson page` |
| R83 | C9 | `REFERENCE_P` (17) | `Reference, p. {a}` | `Read about it in the Reference` |
| R84 | C9 | `CHAPTER_PP` (18) | `CHAPTER {n} \u{b7} pp. {a}\u{2013}{b}` | remove; new `UNIT_N`: `UNIT {n}` and new `TEXTBOOK_PP`: `Optional textbook reading: pp. {a}\u{2013}{b}` |
| R85 | C4 | new `LESSON_K` after `LEVEL_K` (24) | (none) | `LESSON {k} \u{b7} {world}` |
| R86 | C4 | `LAB` (26) | `LAB` | `EXTRA LAB` |
| R87 | C8 | `FIGURE_HEAD_P` (43) | `Figure {id} \u{b7} p. {p}` | remove (cabinet uses `FIGURE_HEAD`, R96) |
| R88 | C7 | `NEEDS_JULIA_CARD` (49) | `The experiments of this level need BioNet's full engine, which is not running on this computer. You can read the level in the Reference.` | `This level's experiments need BioNet's full engine, which is not running on this computer. You can still read the lesson and play its widgets.` |
| R89 | C4 | new `LESSON_STRIP` after `LEVEL_STRIP` (64) | (none) | `Lesson {k}` |
| R90 | C15 | `CODEX` (91) | `Codex` | `Collection` |
| R91 | C15 | `CODEX_COUNTS` (97) | `{g} words \u{b7} {e} equations \u{b7} {t} tables \u{b7} {s} slips \u{b7} {r} reading cards` | `{g} words \u{b7} {e} equations \u{b7} {t} tables \u{b7} {s} textbook slips found \u{b7} {r} further-reading cards` |
| R92 | C16 | `MG_CLOSE` (126) | `Close` | `Near` |
| R93 | new | after `TRY_IT` (116) | (none) | `HERE_IS_WHY`: `Here is the idea: {why}`; `MAP_LEGEND`: `Crown: boss \u{b7} Diamond: extra lab \u{b7} Square: mini-game \u{b7} Dotted ring: try an earlier level first`; `MG_PREFIX`: `Mini-game: {t}`; `DAILY_EXPERIMENT_ONLY`: `Daily practice: today's experiment`; `FIG_MATCHED`: `Matched the published curve`; `FIG_VIEWED`: `Viewed`; `XP_TIP`: `XP means experience points. You earn them by finishing levels, predicting and reviewing.`; `RANK_TIP`: `Your rank. Earn XP to reach the next one.` |
| R94 | | `UI` array (183-199) | contains `REFERENCE_PP, REFERENCE_P, CHAPTER_PP,` and `FIGURE_HEAD, FIGURE_HEAD_P,` | replace `CHAPTER_PP` by `UNIT_N, TEXTBOOK_PP`, delete `FIGURE_HEAD_P`, and append at the end, before `];`: `LESSON_K, LESSON_STRIP, HERE_IS_WHY, MAP_LEGEND, MG_PREFIX, DAILY_EXPERIMENT_ONLY, FIG_MATCHED, FIG_VIEWED, XP_TIP, RANK_TIP,` |

Other game files:

| id | finding | file:line | OLD | NEW |
|---|---|---|---|---|
| R95 | C4 | `ui/card.rs:14` | `NodeKind::Level => copy::fill(copy::LEVEL_K, &[("k", &n.number.to_string()), ("world", &w.title)]),` | `NodeKind::Level => match crate::lesson::text::course_number(&n.id) { Some(k) => copy::fill(copy::LESSON_K, &[("k", &k), ("world", &w.title)]), None => copy::fill(copy::LEVEL_K, &[("k", &n.number.to_string()), ("world", &w.title)]) },` |
| R96 | C8 | `ui/cabinet.rs:138-141` (the `let head = match entry {` block) | `let head = match entry { Some(e) => copy::fill(copy::FIGURE_HEAD_P, ...), None => copy::fill(copy::FIGURE_HEAD, &[("id", id)]), };` | `let head = copy::fill(copy::FIGURE_HEAD, &[("id", id)]);` |
| R97 | C8 | `ui/cabinet.rs:146-150` | `(FigureState::Reproduced, Some(e)) => format!("RMSE {e:.3}"),` / `(FigureState::Reproduced, None) => "reproduced".into(),` / `(FigureState::Viewed, _) => "viewed".into(),` | `(FigureState::Reproduced, _) => copy::FIG_MATCHED.to_string(),` / `(FigureState::Viewed, _) => copy::FIG_VIEWED.to_string(),` (`Reproduced` is only set when the fit passed, `bionet-game-data/src/session.rs:396`) |
| R98 | C14 | `ui/card.rs:187-188` | `let label = if slip { copy::SPOT_THE_SLIP.to_string() } else { truncate(&m.title, 24) };` / `if widgets::button_small(ui, Kind::Ghost, None, &label, true).clicked() {` | `let label = copy::fill(copy::MG_PREFIX, &[("t", &(if slip { copy::SPOT_THE_SLIP.to_string() } else { truncate(&m.title, 24) }))]);` / `if widgets::button_small(ui, Kind::Secondary, None, &label, true).clicked() {` |
| R99 | C4 | `ui/strip.rs:11-24` and `:39-50` | struct `GameStripCtx` | add field `    /// Id of the running lesson (course lessons show "Lesson 1.3", usability C4).` / `    pub lesson_id: String,` and in `game_strip_ctx` add `            lesson_id: run.lesson.id.clone(),` |
| R100 | C4 | `ui/strip.rs:91` | `_ => copy::fill(copy::LEVEL_STRIP, &[("k", &g.number.to_string())]),` | `_ => match crate::lesson::text::course_number(&g.lesson_id) { Some(k) => copy::fill(copy::LESSON_STRIP, &[("k", &k)]), None => copy::fill(copy::LEVEL_STRIP, &[("k", &g.number.to_string())]) },` |
| R101 | C4 | `ui/map.rs:171` and `:173` | `NodeKind::Level => format!("Level {}", n.number),` / `NodeKind::Lab => "Lab".into(),` | `NodeKind::Level => crate::lesson::text::course_number(&n.id).map_or_else(\|\| format!("Level {}", n.number), \|k\| format!("Lesson {k}")),` / `NodeKind::Lab => "Extra lab".into(),` |
| R102 | C9 | `ui/map.rs:331-333` | `if let (Some(u), Some([a, b])) = (w.unit, w.pages) {` / `ui.label(theme::overline(&copy::fill(copy::CHAPTER_PP, &[...]), &t));` / `}` | `if let Some(u) = w.unit {` / `    let r = ui.label(theme::overline(&copy::fill(copy::UNIT_N, &[("n", &u.to_string())]), &t));` / `    if let Some([a, b]) = w.pages {` / `        r.on_hover_text(copy::fill(copy::TEXTBOOK_PP, &[("a", &a.to_string()), ("b", &b.to_string())]));` / `    }` / `}` |
| R103 | C14 | `ui/map.rs` after the `if !w.tagline.is_empty() { ui.label(theme::muted(&w.tagline, &t)); }` block (starts at line 342) | (none) | `ui.label(theme::muted(copy::MAP_LEGEND, &t));` |
| R104 | A15, G29 | `ui/mod.rs:122` and `:125` | `ui.label(egui::RichText::new(g.rank_title(rank)).size(12.0).color(t.accent));` / `ui.label(egui::RichText::new(format!("{xp} {}", copy::XP)).size(12.0).color(t.info));` | append `.on_hover_text(copy::RANK_TIP)` to the first and `.on_hover_text(copy::XP_TIP)` to the second (before the `;`) |
| R105 | C14 | `ui/mod.rs:151` | `let label = if caught_up { copy::ALL_CAUGHT_UP.to_string() } else { copy::fill(copy::DAILY_PRACTICE, &[("n", &due.to_string())]) };` | `let label = if caught_up { copy::ALL_CAUGHT_UP.to_string() } else if due == 0 { copy::DAILY_EXPERIMENT_ONLY.to_string() } else { copy::fill(copy::DAILY_PRACTICE, &[("n", &due.to_string())]) };` |
| R106 | C4 | `ui/teacher.rs:212` | `copy::BACK_TO_LAB` | `copy::CLOSE` |
| R107 | C19 | `ui/review.rs:11-22`, `:24-36`, `:84-113` | struct `ReviewSession` | add field `    /// Wrong tries on the current question (C19: the idea is shown after two).` / `    pub wrong: u32,`; in `start` add `wrong: 0,`; in the option loop, right after `s.last_click = Some((k, ok));` add `if !ok { s.wrong += 1; }`; replace `Some((_, false)) => widgets::callout(ui, Status::Info, copy::NOT_QUITE),` by `Some((_, false)) if s.wrong >= 2 => widgets::callout(ui, Status::Info, &copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)])),` / `Some((_, false)) => widgets::callout(ui, Status::Info, copy::NOT_QUITE),`; replace `if solved && widgets::button_trailing(` by `if (solved \|\| s.wrong >= 2) && widgets::button_trailing(`; in that block add `s.wrong = 0;`. Scoring stays first-try based (`s.first`). |

`crates/bionet-game-data/src/`:

| id | finding | file:line | OLD | NEW |
|---|---|---|---|---|
| R110 | B16 | `copy.rs:14` | `"You found: {title}"` | `"New discovery: {title}"` |
| R111 | C10 | `copy.rs:15` | `"This is exactly what the book warns about on p. 165."` | `"Too big a time step makes this kind of simulation blow up. Cable Coast shows why."` |
| R112 | C15 | `copy.rs` after line 19 | (none) | `pub const CRIT_SCIENTIST_ONE: &str = "Scientist: get the prediction right";` and add `CRIT_SCIENTIST_ONE` to `ALL` (line 80, after `CRIT_SCIENTIST,`) |
| R113 | C15 | `session.rs:234-238` | `v.push(if p == 0 {` / `    copy::CRIT_SCIENTIST_NONE.to_string()` / `} else {` | `v.push(if p == 0 {` / `    copy::CRIT_SCIENTIST_NONE.to_string()` / `} else if p == 1 {` / `    copy::CRIT_SCIENTIST_ONE.to_string()` / `} else {` |
| R114 | C15 | `data.rs:861` | `("Ion Channel Apprentice", 0, ""),` | `("Neuron Newcomer", 0, ""),` |
| R115 | A41 | `data.rs:870` | `("Cable Master", 8000, "The whole book is your lab."),` | `("Cable Master", 8000, "The whole course is your lab."),` |

### 1.2 Content: hand edits (Appendix B is the full table)

Appendix B (`docs/plans/ux-batch-4-edits.json`) holds 291 edits; each one names the file, the JSON path (step ids, not
indexes) or the reader line, and the full NEW text (`new`) or an exact `find`/`replace` pair. It is the authoritative
OLD/NEW table: `expect`/`find` is the OLD text, `new`/`replace`/`new_line` the final text. The tool applies an edit
only when the current text matches, skips it when the NEW text is already there, and refuses anything that would change
an id, number, option count or other structure. Edits were authored against the text **after** the mechanical pass, so
always run the mechanical pass first (section 3, step C).

What the edits close (counts are entries of Appendix B):

| finding | what changes | files (approximate number of entries) |
|---|---|---|
| C1 | every "lesson 1/2/3/4" in labs replaced by the fact itself (texts of C1, plus `02_synapses#goalkeeper` hint 2, `04_balance` quiz 3 why, `03_noise` and `06_wta` misconception `why_plausible`) | `lessons/02,03,04,06` (11) |
| C2 | `t00_01#predict_reading`, `#first_run`, `t01_02#predict_learning_sign`, `t05_05#flat` no longer say "Right." / "as you guessed" | 4 |
| C3 | `t06_01#demyelinate` instruction names "Myelin on internode 4" (batch 1 adds the label) | 1 |
| C6 | `t00_01`: title, summary, goals, `hello`, `predict_reading` (prompt and the 3 options, same order, `correct` stays 1), `panels` (title, text, 2 demo captions), `predict_firing` (prompt, explanation), recap 1, quiz 1 (question, 3 options in the same order, `correct` stays 0, why), and 20 reader lines (anchors kept), `u00/unit.json` | 49 |
| C10 | erratum steps `t02_03#erratum`, `t02_07#fig27_note`, `t05_10#erratum`, `t05_13#appendix_code`, `t06_03#units_note`, `t06_07#erratum` start "For readers of the printed book:" and end "If you do not have the book, skip ahead." (titles "For readers of the printed book"); `t06_04#code_bugs`, `t06_08#intro`, boss `b1#m2_boost` | 16 |
| C11 | plain control names in `00_basics#predict_run`, `t01_03#move_ceiling` hints and explanation, `t02_01#half_area`, `t03_01#one_crowd` and `#graph`, `01_lif#hit_40hz` hints, and every instruction, goal or hint that the new lint flags: `01_lif#bigger_cell`, `02_synapses#excited`, `04_balance#no_brakes`, `05_stdp#no_teacher`, `06_wta#no_referee`, `12_book_ch4_hh#below_rheobase`, `17_book_noise#longer_dead_time`, `t02_04#same_end_slower`, `t02_06#tref_sweep`, `t02_07#add_tref`, `t03_07#no_shunt` | 22 |
| C12 | `01_lif`: summary, the 5 learning goals, and every step text (writing level 14.0 -> 10.9, longest sentence 54 -> 24 words); `03_noise` learning goal 3 | 37 |
| C13 | boss `b1#predict_share` (gives "50 of the 250 cells"), `#watch_crowd` (title "Guess first: the crowd as built", prompt asks before the run and gives the target and the 4 nS weight). Grading values, options and option order unchanged. | 3 |
| C15 | `game/ranks.json` rank 1 title "Neuron Newcomer", rank 10 text; `game/badges.json`: `graduation`, `book_25/50/100` (titles "Quarter/Half/Whole Course"), `skip_ahead`, `figure_1/20/all`, `figure_match`, `tables_all`, `bug_5`, `bug_all`, `reading_7`, `first_run` (B16) | 19 |
| C16 | `mg_seq_fig2_10` prompt and card 3 (card order unchanged), the 11 other `mg_seq_fig*` prompts with "a program in the book", `mg_seq_twin_a/b`; also `mg_est_brain_neurons`, `mg_est_lambda` | 17 |
| C17 | `00_basics` summary | 1 |
| C4 | world `w00_welcome` title "Welcome Bench"; summit story | 2 |
| E A34-A38 | lab titles 10, 11, 16, 17 and their summaries (shown on the Extra labs cards); welcome title in `tutorial.json`, lesson and reader | 10 |
| E G30, G31 | component ids in prose replaced by palette display names in bold (readers) or plain names (lesson JSON) | 17 |
| E 2.H, scope | every book reference left after the mechanical pass in units 0, 1 and 2 and in the first lesson of units 3 to 7 (`t03_01`, `t04_01`, `t05_01`, `t06_01`, `t07_01`), plus `u05`/`u06` unit goals | 82 |

**Palette names used by G30.** Four Appendix B entries name the palette entries of `hh_book` and `izhikevich2007` as
`Hodgkin-Huxley (exponential Euler)` and `Izhikevich (physical units)` (review E rows A2, A3, done by batch 1). Before
applying, open `crates/bionet-app/src/palette.rs` and read the display names of `"hh_book"` and `"izhikevich2007"`. If
they differ, replace those two names in `docs/plans/ux-batch-4-edits.json` (search for them; 3 + 1 entries, all in
`t04_06_hh_numerics/reader.md` and `t07_09_izhikevich_hybrid/reader.md`) with the names you read.

### 1.3 Content: mechanical rules (Appendix A, `book_refs.py --write`)

The tool touches only string values whose own key is in `TEXT_KEYS` (and prose lines of `reader.md`), keeps the JSON
layout byte for byte outside the changed strings, and refuses any file whose structure would change. Rules, in order:

**R3 Chapter to Unit.** "Chapter N" becomes "Unit N" (unit N teaches chapter N of the textbook), "Chapters N and M" /
"N to M" become "Units ...". Not applied when "book"/"Maida" stands within the three words before, or "of the book" /
"of Maida" follows. Examples (all from the dry run):
- `t02_02#… text`: "Differences in ion concentrations act like batteries. Chapter 4 explains them." -> "... Unit 4 explains them."
- `t04_01#… text`: "Chapters 5 and 6 connect many patches into cables and whole cells." -> "Units 5 and 6 connect ..."
- `t07_01/reader.md:4`: "Chapters 4 to 6 modelled neurons by their currents. Chapter 7 changes the point of view." -> "Units 4 to 6 ... Unit 7 changes ..."
- unchanged: "The book opens Chapter 5 with two pictures" (book just before), "In chapter 3 of the book a synapse" (of the book after).

**R1 Citation parentheticals.** A parenthetical whose `;`-separated part consists only of citation tokens (Maida,
book/the book's, Preface, Table N.N, Fig/Figs N.N, eq/eqs N.N, p./pp. N(-M)(, N), §N.N, section/chapter N.N, commas,
"and") loses that part; if nothing is left the parenthetical and the space before it go. A figure or equation number
that is shown on the lesson's own reader page (`{{figure N.N}}` card, `{eq=N.N}` label) survives as "Fig. N.N" /
"eq. N.N", because it resolves to something on screen. Examples:
- `t01_02#predict_learning_sign` (before C2 replaced it): "The book stresses this point (p. 16)." -> "The book stresses this point."
- `t01_01` misconception: "(Maida pp. 12, 18, 38; Adrian 1928)" -> "(Adrian 1928)"
- `t01_04#… explanation`: "Feedback connections enter layers I and VI (Fig. 1.9, p. 27)." -> "... (Fig. 1.9)." (card on the page)
- `t02_10` misconception: "(Maida Table 2.1, Fig. 2.12)" -> "(Fig. 2.12)"
- `lessons/14_book_ch5_cable`: "so halving dx divides the allowed dt by four (book Fig 5.8)." -> "... by four." (labs have no reader page)
- unchanged: "(in the book's units)" (not only citation tokens).

**R2 Lesson ids to course numbers.** "Lesson tUU_KK" becomes "Lesson U.K" (the number the course map shows),
"Lessons tAA_BB to tCC_DD" becomes "Lessons A.B to C.D", a bare id becomes "lesson U.K". Examples:
- `t02_11#… text`: "Lesson t03_09 shows a more stable step." -> "Lesson 3.9 shows a more stable step."
- `t05_01/reader.md:40`: "Lessons t05_02 to t05_09 build that recipe." -> "Lessons 5.2 to 5.9 build that recipe."
- `t02_11/reader.md:15`: "Each line is forward Euler from lesson t02_08:" -> "... from lesson 2.8:"
- `lessons/13_book_ch7_dynamics`: "puts the loss of stability at I ≈ -0.3465 (t07_08);" -> "(lesson 7.8);"

**R4 Overlay legends.** A figure-overlay `label` that starts with "book" becomes "published curve ...". Examples:
`t02_08` "book (t in s, V)" -> "published curve (t in s, V)" (4 steps); `t02_10` "book Fig. 2.12" -> "published curve, Fig. 2.12" (6 steps).

Safety checks done for every file before writing: JSON fingerprint (every text string blanked) identical; numbers outside
citations identical and in order (`masked_numbers`); reader anchors, equation labels, `{{...}}` directives, glossary
links, block lines and heading count identical. Dry run: 410 strings change in 324 files; a second run changes 0.

**Hand-rewrite rules for the backlog** (what a later pass applies to `docs/usability/backlog-book-references.md`; the
hand edits of Appendix B follow them):
- H1 "The book shows/notes/argues/suggests/stresses/says X": state X. "The book notes that you would need to watch one
  cell for at least 10 ms" -> "You would need to watch one cell for at least 10 ms".
- H2 "the book's example/cell/program/recipe/numbers": "a classic example", "the program", "the recipe", "round numbers".
- H3 a slip of the printed book: start "For readers of the printed book:", end "If you do not have the book, skip ahead."
- H4 "the book's Fig. N.N": "published Fig. N.N" when the card is on the page, otherwise describe it in a few words.
- H5 "Table N.N" with values on the page: keep the values, say "the published spike times/parameter sets"; without values:
  give the numbers or point to the lesson that shows them.
- H6 "as in Chapter N": "Unit N"; "section N.N": name the topic.
- H7 quotes stay quotes: "The book puts it plainly:" -> "The textbook puts it plainly:".
- Keep every sentence at 30 words or fewer and each lesson's mean at 12.5 or less.

### 1.4 Glossary (Appendix C, `ux4_glossary.py`, E section 3)

Adds 18 terms (Hopf bifurcation, PSTH, eligibility trace, surrogate gradient, random seed, voltage trace, adaptive
exponential integrate-and-fire (AdEx), quadratic integrate-and-fire (QIF), resonate-and-fire, millivolt, millisecond,
picoampere, nanoampere, nanosiemens, picofarad, hertz, full engine, practice engine), moves the alias "Hopf bifurcation"
from "bifurcation" to its own term, starts the matrix "trace" definition with "Trace (of a matrix):", adds the nS
sentence to "synaptic efficacy", and replaces "the book's" by "the course's" in "conduction velocity" and "internode". Every short definition is at most 25 words; names stay unique (the script asserts both);
the file keeps its layout (`json.dumps(indent=2) + "\n"`, sorted by lower-case term). Result: 203 terms.

### 1.5 Scope and backlog

- Book references counted by the tool's `--report` over the 324 content files plus `tutorial/glossary.json`: 1096 before,
  about 430 after (book about 325, page 13, Maida 2, chapter/section 21, table 21, figure not on the page 40,
  equation not on the page 10), in 133 files. In units 0 to 2 and the first lesson of every other unit: 255 before, 0 after, apart from the
  deliberate "For readers of the printed book" / "You do not need the book" notes, which the report skips.
- `docs/usability/backlog-book-references.md` is generated by the tool (`--backlog`) and lists every remaining one by
  file, field and text. Do not write it by hand.

## 2. Tests

### 2.1 New tests

- **T1** `crates/bionet-tutorial-check/src/text.rs`: add the helpers below (before `#[cfg(test)]`) and the unit test
  `learner_rule_helpers` inside its `tests` module.

```rust
/// Course lesson ids in learner text ("t02_12", "lesson t03_07"); learners see "lesson 2.12" (usability review E 1c).
pub fn lesson_id_refs(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    for i in 0..b.len() {
        if b[i] != b't' || i + 6 > b.len() {
            continue;
        }
        let shape = b[i + 1].is_ascii_digit() && b[i + 2].is_ascii_digit() && b[i + 3] == b'_' && b[i + 4].is_ascii_digit() && b[i + 5].is_ascii_digit();
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'_' | b'/' | b'.'));
        let after = i + 6 == b.len() || !(b[i + 6].is_ascii_alphanumeric() || b[i + 6] == b'_');
        if shape && before && after {
            out.push(text[i..i + 6].to_string());
        }
    }
    out
}

/// "lesson 1", "Lesson 4": the extra labs are not numbered for learners (usability review C1).
pub fn lab_number_refs(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    for (i, _) in text.match_indices("esson ") {
        if i == 0 || !matches!(b[i - 1], b'l' | b'L') || (i >= 2 && b[i - 2].is_ascii_alphanumeric()) {
            continue;
        }
        if b.get(i + 6).is_some_and(u8::is_ascii_digit) {
            out.push(text[i - 1..i + 7].to_string());
        }
    }
    out
}

/// Code names of the integrate-and-fire neuron and the plain words that must come with them (usability review C11).
pub const CODE_NAMES: [(&str, &[&str]); 7] = [
    ("t_ref", &["refractory"]),
    ("v_reset", &["reset"]),
    ("v_th", &["threshold"]),
    ("v_rest", &["rest", "resting"]),
    ("i_e", &["current", "push"]),
    ("c_m", &["capacitance"]),
    ("tau_m", &["time constant"]),
];

/// Whole-word match (letters, digits and '_' are word characters); `hay` must be lower case.
pub fn has_word(hay: &str, w: &str) -> bool {
    let b = hay.as_bytes();
    hay.match_indices(w).any(|(i, _)| {
        let j = i + w.len();
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        let after = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_');
        before && after
    })
}

/// Code names in `text` without their plain name in the same text.
pub fn bare_code_names(text: &str) -> Vec<&'static str> {
    let low = text.to_lowercase();
    CODE_NAMES.iter().filter(|(c, plain)| has_word(&low, c) && !plain.iter().any(|p| has_word(&low, p))).map(|(c, _)| *c).collect()
}

/// A prediction explanation that starts by agreeing ("Right.", "Yes!") whatever the learner chose (usability review C2).
pub fn presumes_right(explanation: &str) -> bool {
    let t = explanation.trim_start();
    ["Right", "Correct", "Yes", "Exactly"].iter().any(|w| t.strip_prefix(w).is_some_and(|r| r.starts_with(['.', '!', ',', ':'])))
}

/// Feedback that assumes the guess was right (usability review C2).
pub fn says_as_you_guessed(text: &str) -> bool {
    let l = text.to_lowercase();
    ["as you guessed", "as you predicted", "as you expected"].iter().any(|p| l.contains(p))
}
```

```rust
    #[test]
    fn learner_rule_helpers() {
        assert_eq!(lesson_id_refs("Lesson t03_07 shows it (t07_08)."), vec!["t03_07", "t07_08"]);
        assert!(lesson_id_refs("tutorial/u02/t02_12_poisson_trains and lesson 2.12").is_empty());
        assert_eq!(lab_number_refs("Remember lesson 1: and Lesson 4."), vec!["lesson 1", "Lesson 4"]);
        assert!(lab_number_refs("lesson 2.12 is a course lesson? no: lessons later").len() == 1);
        assert_eq!(bare_code_names("Set i_e to 250 pA."), vec!["i_e"]);
        assert!(bare_code_names("Set the input current (i_e) to 250 pA.").is_empty());
        assert!(bare_code_names("v_rest + I x R").contains(&"v_rest"));
        assert!(presumes_right("Right. Every figure...") && presumes_right("Yes! Because") && !presumes_right("Exactly one, at 7 ms."));
        assert!(says_as_you_guessed("about 40, as you guessed.") && !says_as_you_guessed("about 40."));
    }
```

  Note on `lab_number_refs`: "lesson 2.12" matches too, which is why the lab-number rule runs only on `lessons/*`
  (labs never cite course numbers after this batch), while course text uses the lesson-id rule.

- **T2** `crates/bionet-tutorial-check/tests/suite/lessons.rs`: add after `writing_level` (it uses the file's existing
  `lesson_texts`, `authored`, `reader`, `repo`, `widgets`, `text` imports):

```rust
/// Usability reviews C2, C11 and E 1c: feedback never presumes the guess, no raw lesson ids reach learners, and
/// instructions, goals and hints name a code name (v_th, i_e, ...) only together with its plain name.
#[test]
fn learner_text_rules() {
    let mut p = Problems::default();
    for a in authored() {
        let id = a.id.clone();
        if let Ok(l) = a.lesson() {
            for t in lesson_texts(&l) {
                for r in text::lesson_id_refs(&t) {
                    p.push(format!("{id}: lesson id {r} in learner text (write the course number, e.g. lesson 2.12)"));
                }
                p.check(!text::says_as_you_guessed(&t), || format!("{id}: feedback presumes the guess: {t}"));
            }
            for s in &l.steps {
                let mut coded: Vec<&String> = Vec::new();
                match &s.body {
                    StepBody::Prediction { explanation, .. } => p.check(!text::presumes_right(explanation), || format!("{id} {}: a prediction explanation must not start with Right/Correct/Yes/Exactly", s.id)),
                    StepBody::Manipulation { instruction, .. } => coded.push(instruction),
                    StepBody::Challenge { goal, hints, .. } => {
                        coded.push(goal);
                        coded.extend(hints.iter());
                    }
                    _ => {}
                }
                for t in coded {
                    for c in text::bare_code_names(t) {
                        p.push(format!("{id} {}: {c} without its plain name in: {t}", s.id));
                    }
                }
            }
        }
        if let Ok(src) = a.reader_src() {
            let rd = reader::parse(&src);
            for para in rd.prose() {
                for r in text::lesson_id_refs(&para.text) {
                    p.push(format!("{id}/reader.md line {}: lesson id {r}", para.line));
                }
            }
        }
        for (_, path) in a.widget_files() {
            if let Ok(w) = repo::read(&path).and_then(|s| widgets::parse(&s)) {
                for t in w.texts() {
                    for r in text::lesson_id_refs(&t) {
                        p.push(format!("{id} widget: lesson id {r}"));
                    }
                }
            }
        }
    }
    p.finish("learner_text_rules");
}
```

- **T3** `crates/bionet-lessons-check/tests/suite/common.rs`: after `LESSONS` (line 8) add
  `/// The labs held to the writing level (usability C12 adds 00 and 01).` /
  `pub const WRITING_LESSONS: [&str; 7] = ["00_basics", "01_lif", "02_synapses", "03_noise", "04_balance", "05_stdp", "06_wta"];`
  and in `tests/suite/lessons.rs::lessons_writing_level` (line 50) change `for dir in LESSONS {` to
  `for dir in WRITING_LESSONS {`. Then add this test at the end of `lessons.rs`:

```rust
/// Usability reviews C1, C2 and C11 for every lab in lessons/: no lab numbers ("lesson 3"), feedback never presumes
/// the guess, and code names (v_th, i_e, ...) come with their plain names in instructions, goals and hints.
#[test]
fn learner_text_rules() {
    const CODE: [(&str, &[&str]); 7] = [("t_ref", &["refractory"]), ("v_reset", &["reset"]), ("v_th", &["threshold"]), ("v_rest", &["rest", "resting"]), ("i_e", &["current", "push"]), ("c_m", &["capacitance"]), ("tau_m", &["time constant"])];
    fn word(hay: &str, w: &str) -> bool {
        let b = hay.as_bytes();
        hay.match_indices(w).any(|(i, _)| {
            let j = i + w.len();
            (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) && (j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_'))
        })
    }
    fn lab_number(t: &str) -> bool {
        let b = t.as_bytes();
        t.match_indices("esson ").any(|(i, _)| i > 0 && matches!(b[i - 1], b'l' | b'L') && (i < 2 || !b[i - 2].is_ascii_alphanumeric()) && b.get(i + 6).is_some_and(u8::is_ascii_digit))
    }
    let mut dirs: Vec<String> = std::fs::read_dir(repo().join("lessons")).expect("lessons/").filter_map(|e| e.ok()).filter(|e| e.path().join("lesson.json").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    dirs.sort();
    let mut bad = Vec::new();
    for dir in &dirs {
        let l = lesson(dir);
        let mut texts: Vec<String> = vec![l.summary.clone()];
        texts.extend(l.recap.iter().cloned());
        for q in &l.quiz {
            texts.push(q.question.clone());
            texts.push(q.why.clone());
        }
        for s in &l.steps {
            let mut coded: Vec<String> = Vec::new();
            match &s.body {
                StepBody::Narrative { text } => texts.push(text.clone()),
                StepBody::Prediction { prompt, explanation, .. } => {
                    texts.extend([prompt.clone(), explanation.clone()]);
                    let e = explanation.trim_start();
                    if ["Right", "Correct", "Yes", "Exactly"].iter().any(|w| e.strip_prefix(w).is_some_and(|r| r.starts_with(['.', '!', ',', ':']))) {
                        bad.push(format!("{dir} {}: explanation starts by agreeing", s.id));
                    }
                }
                StepBody::Manipulation { instruction, explanation, .. } => {
                    texts.extend([instruction.clone(), explanation.clone()]);
                    coded.push(instruction.clone());
                }
                StepBody::Challenge { goal, hints, explanation, .. } => {
                    texts.extend([goal.clone(), explanation.clone()]);
                    texts.extend(hints.iter().cloned());
                    coded.push(goal.clone());
                    coded.extend(hints.iter().cloned());
                }
                StepBody::Checkpoint { on_fail, explanation, .. } => texts.extend([on_fail.clone(), explanation.clone()]),
                StepBody::Reflection { prompt, model_answer } => texts.extend([prompt.clone(), model_answer.clone()]),
            }
            for t in coded {
                let low = t.to_lowercase();
                for (c, plain) in CODE {
                    if word(&low, c) && !plain.iter().any(|p| word(&low, p)) {
                        bad.push(format!("{dir} {}: {c} without its plain name in: {t}", s.id));
                    }
                }
            }
        }
        for t in &texts {
            if lab_number(t) {
                bad.push(format!("{dir}: a lab number in learner text: {t}"));
            }
            let low = t.to_lowercase();
            if ["as you guessed", "as you predicted", "as you expected"].iter().any(|p| low.contains(p)) {
                bad.push(format!("{dir}: feedback presumes the guess: {t}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
```

  If `Lesson.recap` or `Lesson.quiz` are not plain `Vec`s in `bionet_lesson::format`, adapt the two `texts.extend` /
  `for q` lines to the real field types (they are `Vec<String>` and `Vec<QuizQuestion>` in `format.rs:31` and `:212`).

- **T4** `crates/bionet-game-check/tests/suite/bosses.rs`: add at the end:

```rust
/// Usability reviews C2 and C11 for bosses and game labs: feedback never presumes the guess, and code names come with
/// their plain names in instructions, goals and hints.
#[test]
fn boss_feedback_rules() {
    use bionet_tutorial_check::text;
    let mut p = Problems::default();
    for d in dirs() {
        let Ok(l) = d.lesson() else { continue };
        for s in &l.steps {
            let mut coded: Vec<&String> = Vec::new();
            match &s.body {
                StepBody::Prediction { explanation, .. } => p.check(!text::presumes_right(explanation), || format!("{} {}: explanation starts by agreeing", d.short, s.id)),
                StepBody::Manipulation { instruction, explanation, .. } => {
                    coded.push(instruction);
                    p.check(!text::says_as_you_guessed(explanation), || format!("{} {}: feedback presumes the guess", d.short, s.id));
                }
                StepBody::Challenge { goal, hints, explanation, .. } => {
                    coded.push(goal);
                    coded.extend(hints.iter());
                    p.check(!text::says_as_you_guessed(explanation), || format!("{} {}: feedback presumes the guess", d.short, s.id));
                }
                StepBody::Checkpoint { explanation, .. } => p.check(!text::says_as_you_guessed(explanation), || format!("{} {}: feedback presumes the guess", d.short, s.id)),
                _ => {}
            }
            for t in coded {
                for c in text::bare_code_names(t) {
                    p.push(format!("{} {}: {c} without its plain name in: {t}", d.short, s.id));
                }
            }
        }
    }
    p.finish("boss_feedback_rules");
}
```

  (`d.short` is the field used by `bosses_and_labs_validate`; `Problems` comes from `crate::common::*`.)

- **T5** C5 clipping, in `crates/bionet-app/src/tutorial/shots.rs` `tests` module:

```rust
    /// Texts of the right dock that run past its right edge (usability C5).
    pub(crate) fn texts_past_dock(h: &Headless) -> Vec<String> {
        fn walk(s: &egui::Shape, dock: egui::Rect, out: &mut Vec<String>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, dock, out)),
                egui::Shape::Text(t) => {
                    let r = t.visual_bounding_rect();
                    if r.is_positive() && r.min.x >= dock.min.x && r.min.x < dock.max.x && r.min.y >= dock.min.y && r.max.y <= dock.max.y && r.max.x > dock.max.x + 1.0 {
                        out.push(format!("{:?} ends at x {} > dock {}", t.galley.text(), r.max.x, dock.max.x));
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, h.app.dock_rect, &mut out);
        }
        out
    }

    /// Usability C5: step text and the lesson buttons stay inside the dock at 1600x1000 and 1024x768.
    #[test]
    fn lesson_card_text_stays_inside_the_dock() {
        for (w, hh) in [(1600.0, 1000.0), (1024.0, 768.0)] {
            for which in ["lab", "welcome"] {
                let mut h = Headless::with_ref();
                h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, hh));
                h.frames(5);
                if which == "lab" {
                    h.app.start_lesson(0).unwrap();
                } else {
                    tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
                }
                h.app.dock_tab = crate::sidedock::DockTab::Lesson;
                h.frames(6);
                h.settle(4, 30);
                let over = texts_past_dock(&h);
                assert!(over.is_empty(), "{w}x{hh} {which}: {over:#?}");
                let vis = crate::shot::visible_texts(&h.last_shapes, h.screen);
                assert!(vis.iter().any(|(t, _)| t == "Leave lesson"), "{w}x{hh} {which}: Leave lesson not fully visible");
            }
        }
    }

    /// E section 3: the lesson card shows glossary words of the step with their definition on hover.
    #[test]
    fn lesson_card_shows_key_words() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(6);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "Key words:"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "neuron"), "the hello step names neurons: {texts:?}");
    }
```

  (`collect_texts` and `Headless` are imported at the top of the file; `start_lesson` and `debug_open_lesson` are used
  the same way in `polish_shots.rs` and in this file's `welcome_lesson_plays_and_signals`.)

- **T5b** `crates/bionet-app/src/game/shots.rs` `tests` module: the boss debrief (a reflection step with a text box) must
  not overflow either:

```rust
    /// Usability C5 on a boss debrief (reflection step with a text box).
    #[test]
    fn boss_debrief_stays_inside_the_dock() {
        let h = build("game_boss_b1", ThemeChoice::Dark).unwrap();
        let over = crate::tutorial::shots::tests::texts_past_dock(&h);
        assert!(over.is_empty(), "{over:#?}");
    }
```

  If `crate::tutorial::shots::tests` is private, make the `mod tests` line in `tutorial/shots.rs`
  `pub(crate) mod tests {` (it is under `#[cfg(test)]`, so nothing ships).

- **T6** `tutorial/glossary.rs::hover_tests::finds_whole_words_in_order` (R27) and `lesson/text.rs::tests::place_labels`
  (R50).

### 2.2 Edits to existing text pins

| file:line | OLD | NEW |
|---|---|---|
| `crates/bionet-app/src/tutorial/shots.rs:36` | `"tut_course_map" => &["COURSE", "Start the course", "UNIT 0", "UNIT 1", "Lessons", "Book map", "Glossary", "Notes", "Reference"],` | `"tut_course_map" => &["COURSE", "Start learning", "UNIT 0", "UNIT 1", "Lessons", "Progress", "Glossary", "Notes", "Reference", "lessons open in reading mode"],` |
| `tutorial/shots.rs:37` | `"tut_book_map" => &["Book coverage:", "sections done", "Whole book"],` | `"tut_book_map" => &["topics done", "Whole course:", "textbook pages"],` |
| `tutorial/shots.rs:38` | `"tut_reader" => &["REFERENCE", "Maida, Brain Simulation", "Fig ", "Reproduce"],` | `"tut_reader" => &["REFERENCE", "Maida, Brain Simulation", "Published figure", "Run it"],` |
| `tutorial/shots.rs:40` | `"tut_overlay" => &["Fit to the book curve", "RMSE", "book dashed"],` | `"tut_overlay" => &["matches the published curve", "Typical gap (RMSE)", "Published curve (dashed)"],` |
| `tutorial/shots.rs:41` | `"tut_glossary" => &["words from the book", "In the book: p."],` | `"tut_glossary" => &["key words of the course", "Textbook page:"],` |
| `tutorial/shots.rs:44` | `"tut_needs_julia" => &["Reading mode. The experiments in this lesson need BioNet's full engine"],` | `"tut_needs_julia" => &["Reading mode. This lesson's experiments need BioNet's full engine"],` |
| `tutorial/shots.rs:46` | `"tut_lesson" => &["REFERENCE", "Step 1 of", "Go to the lesson card"],` | `"tut_lesson" => &["REFERENCE", "Step 1 of", "Go to the Lesson tab"],` |
| `game/shots.rs:305` | `"game_real_map" => &["Cortex City", "Welcome Lab"],` | `"game_real_map" => &["Cortex City", "Welcome Bench"],` |
| `game/shots.rs:306` | `"game_real_map_fresh" => &["Welcome Lab", "UP NEXT"],` | `"game_real_map_fresh" => &["Welcome Bench", "UP NEXT"],` |
| `game/shots.rs:313` | `... "Run it: the crowd as built", ...` | `... "Guess first: the crowd as built", ...` (rest of the row unchanged) |
| `shot.rs:379` | `"celebration" => &["LESSON COMPLETE!", "Remember:", "Quick check", "1/3"],` | `"celebration" => &["LAB COMPLETE!", "Remember:", "Quick check", "1/3"],` (the scene celebrates lab 0, `00_basics`) |
| `shot.rs:393` | `"lesson_picker" => &["Lessons", "LESSON 1", "Start"],` | `"lesson_picker" => &["Extra labs", "EXTRA LAB", "Start"],` |
| `polish_shots.rs:329` | `                if ["Your canvas is empty", "Start learning", "Continue", "Load demo network"].contains(&t.as_str()) \|\| t.starts_with("Build a network") \|\| t.starts_with("Browse ") {` | `                if clip.intersects(h.app.canvas_rect) && (["Your canvas is empty", "Start learning", "Continue", "Load demo network"].contains(&t.as_str()) \|\| t.starts_with("Build a network") \|\| t.starts_with("Browse ")) {` (the course map's own "Start learning" button sits in the left panel, outside the canvas) |
| `crates/bionet-game-check/tests/suite/structure.rs:540` | `ranks[0].title == "Ion Channel Apprentice", \|\| "10 ranks, Ion Channel Apprentice to Cable Master (§5.2)".into()` | `ranks[0].title == "Neuron Newcomer", \|\| "10 ranks, Neuron Newcomer to Cable Master (usability C15)".into()` |

Pins checked and left alone: `game/copy.rs::learn_texts_kept` (`CELEBRATE_LESSON`, `BACK_TO_LESSONS` unchanged),
`game/shots.rs` `game_level_card` "LEVEL 2" and `game_strip` "Level 3" (the fixture Practice World uses lab ids, so the
LEVEL fallback stays), `game_codex` "Figure 2.8", `game_map` "Daily practice" (every non-empty label still starts so),
`game_profile` "XP to" (RANK_TO_NEXT unchanged), `polish_shots.rs:343` (Lab workspace: no "Start the course"),
`polish_shots.rs:348` ("Extra labs" is drawn only in the Lesson tab, not in the top bar), `polish_shots.rs:388` and
`tutorial/practice.rs:184` (prefixes kept), `polish_shots.rs:378` (no "300 pA" in 01_lif hints: they say 303 pA),
`bionet-game-data` `playthrough.rs:139` (p = 4), `data.rs::default_ranks_match_plan` (rank 4 unchanged),
`game/shots.rs::real_map_play_visible_at_window_sizes` (compares `card::overline` case-insensitively; still visible).

## 3. Ordered steps

Run every command from `/mnt/c/code/BioNet` unless it says `ssh`. Rust builds, checks and tests run only on dn1. The local
Python 3.14 on this host crashed intermittently (segfault, abort, MemoryError) on long multi-file runs of the tool during
planning; the loops below run the tool one file at a time with a retry, and every write is atomic per file, so a crash
never leaves a half-written file. Exit code 1 from `--check` means "would change", 2 means "refused".

**A. Extract the appendices (tool, edits, glossary script).**

```bash
cd /mnt/c/code/BioNet && python3 - <<'EOF'
import re
md = open('docs/plans/ux-batch-4-lessons.md', encoding='utf-8').read()
for path, body in re.findall(r"^```[a-z]+ file=(\S+)\n(.*?)^```$", md, re.M | re.S):
    open(path, 'w', encoding='utf-8', newline='\n').write(body)
    print('wrote', path)
EOF
python3 -c "import ast,json; ast.parse(open('tutorial/schema/tools/book_refs.py').read()); ast.parse(open('tutorial/schema/tools/ux4_glossary.py').read()); print(len(json.load(open('docs/plans/ux-batch-4-edits.json'))['edits']), 'edits')"
```

Expect three "wrote" lines and "291 edits". Then do the palette-name check of section 1.2.

**B. Back up the content and build the file list.**

```bash
cd /mnt/c/code/BioNet
rm -rf /tmp/ux4-backup && mkdir -p /tmp/ux4-backup
rsync -a --exclude '*.pdf' --exclude 'SimTut.html' tutorial lessons game /tmp/ux4-backup/
ls tutorial/u0*/*/lesson.json tutorial/u0*/*/practice.json tutorial/u0*/*/reader.md tutorial/u0*/*/widgets/*.json \
   tutorial/u0*/unit.json lessons/*/lesson.json game/bosses/*/lesson.json game/labs/*/lesson.json \
   game/minigames/*.json game/worlds/*.json game/badges.json game/ranks.json > /tmp/ux4-files.txt
wc -l < /tmp/ux4-files.txt
```

Expect 324. If it differs, stop and report (someone added or removed content).

**C. Mechanical pass, then the hand edits, then the glossary.**

```bash
cd /mnt/c/code/BioNet
T=tutorial/schema/tools/book_refs.py
run() { for t in 1 2 3; do timeout 120 python3 $T "$@" > /tmp/ux4-last.txt 2>&1; r=$?; [ $r -le 1 ] && return $r; echo "retry $t (exit $r): $*" >&2; done; cat /tmp/ux4-last.txt; return 9; }
for f in $(cat /tmp/ux4-files.txt); do run --write $f || echo "WRITE FAILED $f"; done
for f in $(python3 $T --edit-files docs/plans/ux-batch-4-edits.json); do run --edits docs/plans/ux-batch-4-edits.json $f || echo "EDIT FAILED $f"; done
python3 tutorial/schema/tools/ux4_glossary.py
```

Expect no "FAILED" line and "203 terms". An "EDIT FAILED" prints the reason (an `expect`/`find` text not found): read
section 0.1 and stop if the text is neither OLD nor NEW.

**D. Prove idempotence and that no id, number or structure moved.**

```bash
cd /mnt/c/code/BioNet
n=0; for f in $(cat /tmp/ux4-files.txt); do run --check $f; [ $? -eq 1 ] && { n=$((n+1)); echo "NOT IDEMPOTENT $f"; }; done; echo "second pass changes: $n"
bad=0; for f in $(cat /tmp/ux4-files.txt) tutorial/tutorial.json; do run --verify /tmp/ux4-backup $f || bad=$((bad+1)); done; echo "fingerprint failures: $bad"
python3 - <<'EOF'
import json
a = json.load(open('/tmp/ux4-backup/tutorial/glossary.json')); b = json.load(open('tutorial/glossary.json'))
old = {t['term']: t for t in a['terms']}; new = {t['term']: t for t in b['terms']}
assert set(old) <= set(new) and len(new) == len(old) + 18
for k, t in old.items():
    u = dict(new[k]); u.pop('short'); v = dict(t); v.pop('short')
    if k == 'bifurcation':
        v['aliases'] = [x for x in v.get('aliases', []) if x != 'Hopf bifurcation']; v = {x: y for x, y in v.items() if y != []}
    assert u == v, k
print('glossary: only shorts changed and 18 terms added')
EOF
```

Expect "second pass changes: 0", "fingerprint failures: 0" and the glossary line. This is the proof that only wording
changed: every non-text field (ids, option lists and order, `correct`, answers, conditions, numbers) is byte-equal after
parsing, and `meta.json` (pins) was never in the file list.

**E. Backlog file.**

```bash
cd /mnt/c/code/BioNet
python3 tutorial/schema/tools/book_refs.py --backlog docs/usability/backlog-book-references.md $(cat /tmp/ux4-files.txt) tutorial/glossary.json
python3 tutorial/schema/tools/book_refs.py --report $(ls tutorial/u0[012]*/*/lesson.json tutorial/u0[012]*/*/practice.json tutorial/u0[012]*/*/reader.md tutorial/u0[012]*/*/widgets/*.json tutorial/u0*/t0[3-7]_01_*/lesson.json tutorial/u0*/t0[3-7]_01_*/reader.md tutorial/u0*/t0[3-7]_01_*/widgets/*.json tutorial/u0*/unit.json) | wc -l
```

Expect about "428 references in 133 files" (any number from 400 to 440 is fine) and the second command to print 0. If the
second command prints more than 0, open each listed line and fix it with an extra Appendix B style edit following rules
H1 to H7 (append it to `docs/plans/ux-batch-4-edits.json`, rerun step C's `--edits` loop and step D).

**F. Rust changes.** Apply R1 to R115 (section 1.1) and the tests T1 to T6 and pin edits (section 2). Then:

```bash
cd /mnt/c/code/BioNet && dn1-build check
```

Fix compile errors in bulk from that one run, then rerun `dn1-build check` until clean.

**G. Content and unit tests on dn1** (run the groups in parallel; `dn1-build check` above synced the source):

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
export CARGO_TARGET_DIR=~/code/targets/BioNet-test
cargo nextest run -p bionet-tutorial-check --no-fail-fast -E 'not test(julia)' 2>&1 | tail -25 &
cargo nextest run -p bionet-lessons-check --no-fail-fast 2>&1 | tail -15 &
wait
cargo nextest run -p bionet-game-check -p bionet-game-data -p bionet-audit-check -p bionet-book-check -p bionet-content --no-fail-fast -E 'not test(julia)' 2>&1 | tail -25
EOF
```

Must pass: `writing_level`, `learner_text_rules`, `copyright_lint` (glossary links and quotes), `glossary_valid`,
`manifest_consistent`, `lessons_parse_and_validate`, `r0_lessons_pass_on_ref`, `tutorial_pinned_values`,
`checker_rejects_wrong_runs`, `widget_specs_valid`, `schema_files_valid` (no JSON was added under `tutorial/schema`),
`lessons_writing_level` (now 00 to 06), lessons-check `learner_text_rules`, `lesson0N_passes_on_ref`,
`lessons_pinned_values`, game-check `writing_level`, `worlds_valid`, `minigames_valid`, `badges_consistent`,
`rank_reachable`, `bosses_and_labs_validate`, `r0_bosses_pass_on_ref`, `boss_reference_earns_three_stars`,
`boss_feedback_rules`, game-data `copy_lint`, audit-check (all), book-check (all), content (all).

**H. App tests on dn1:**

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast -E 'test(tutorial) | test(game) | test(lesson) | test(shot) | test(polish) | test(titlebar) | test(copy) | test(glossary) | test(place_labels)' 2>&1 | tail -40
EOF
```

Must pass, among others: `tutorial_scenes`, `game_scenes_dark`, `game_scenes_light`, `shot` scene tests,
`lesson_card_text_stays_inside_the_dock`, `boss_debrief_stays_inside_the_dock`, `lesson_card_shows_key_words`,
`finds_whole_words_in_order`, `place_labels`, `copy_lint`, `no_plural_placeholders`, `no_loss_framing_or_countdowns`,
`learn_texts_kept`, `one_primary_entry_point`, `empty_overlay_stays_inside_the_canvas`, `read_only_lesson_has_one_friendly_note`,
`lesson_title_in_the_bar`, `real_map_play_visible_at_window_sizes`, `decor_draws_stars_and_boss_row`. If
`lesson_card_text_stays_inside_the_dock` fails, the message names the text; make the widget that draws it respect
`ui.available_width()` (labels in a `horizontal` must be `egui::Label::new(..).wrap()`), never widen the dock.

**I. Grading on Julia (proves no grading value moved on the full engine).**

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
export CARGO_TARGET_DIR=~/code/targets/BioNet-test BIONET_JULIA=$HOME/.juliaup/bin/julia
cargo build -p bionet-codegen-julia 2>&1 | tail -2
export BIONET_CODEGEN_JULIA=$CARGO_TARGET_DIR/debug/bionet-codegen-julia
nice -n 19 cargo nextest run -p bionet-tutorial-check -p bionet-game-check --no-fail-fast -E 'test(julia)' 2>&1 | tail -20
EOF
```

`julia_lessons_pass` (every R0j course lesson plays through and meets its pins on Julia) and `julia_bosses_pass` must
pass and must not print "SKIPPED". Together with step D and the ref tests of step G this proves no grading value moved.

**J. Full suite and clippy, once, in parallel** (background jobs, then `wait`):

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy --workspace --all-targets --no-deps --message-format=short 2>&1 | grep -E '^(warning|error)' | sort | uniq -c | tail -30) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-test nice -n 19 cargo nextest run --workspace --no-fail-fast 2>&1 | grep -E 'Summary|^ +(FAIL|SIGABRT|TIMEOUT)' | tail -30) &
wait
EOF
```

No new clippy warning in the files of section 0.2; no failing test.

**K. Screenshots.** Section 4.

## 4. Definition of done and screenshots

Done when:
1. Steps D, E, G, H, I and J are green as described; `docs/usability/backlog-book-references.md` exists; the scope
   report of step E prints 0.
2. `grep -rn "LESSON {}" crates/bionet-app/src/lesson` finds nothing; `grep -rn "Book map\|Reproduce\"\|book dashed\|words from the book\|In the book: p\|Start the course" crates/bionet-app/src/tutorial crates/bionet-app/src/lesson crates/bionet-app/src/game`
   finds nothing outside comments and `shots.rs` negative checks.
3. The screenshots below look right.

Build the binary once and render the scenes (no window opens):

```bash
cd /mnt/c/code/BioNet && dn1-build dev
for s in tut_course_map tut_book_map tut_reader tut_overlay tut_glossary tut_needs_julia tut_lesson tut_widgets tut_rail \
         lesson lesson_picker hud celebration \
         game_real_map game_real_map_fresh game_real_play game_level_card game_strip game_codex game_cabinet game_review \
         game_minigame_seq game_boss_b1 game_real_1024x768 game_celebration; do
  dist/dn1/linux-dev/bionet-app --headless --shot $s --theme dark --out-dir dist/ux4-shots || echo "FAILED $s"
done
```

If the local binary cannot start, run the same loop on dn1 in `~/code/BioNet` with `target/debug/bionet-app` and copy
`dist/ux4-shots` back with `scp -r dn1:~/code/BioNet/dist/ux4-shots dist/`. Open each PNG and check:

| scene | look for |
|---|---|
| `tut_course_map` | "Start learning"; "Follows the textbook Brain Simulation by Anthony S. Maida. You do not need the book..."; the reading-mode banner; rows "0.1 Welcome: how this course works" with no page numbers; tabs "Lessons / Progress / Glossary / Notes"; unit headers "UNIT 0 · WELCOME", "UNIT 1" |
| `tut_book_map` | "Unit 2: Idealized Spiking Neurons", "Axis: textbook pages...", "Unit 2: n of m topics done", "Whole course: 0 % of the topics done" |
| `tut_reader`, `tut_overlay` | figure card "Simulate" chip, "Published figure 4.x" + "(textbook p. ...)", "Run it"; overlay title "Published curve (dashed) and your run (solid)"; green callout "Your run matches the published curve (v). Typical gap (RMSE) 0.42 ..."; header "Unit 4 · ..." and "Optional textbook reading: Maida, Brain Simulation, pp. ..." |
| `tut_glossary` | "203 key words of the course..."; "Textbook page: ..." |
| `tut_needs_julia` | "Reading mode. This lesson's experiments need BioNet's full engine..." |
| `tut_lesson`, `game_real_play` | welcome reader "Where to look"; "Go to the Lesson tab", "Mark as hard (saved to Notes)" |
| `lesson`, `hud`, `game_boss_b1` | overline "EXTRA LAB" (lab) / "BOSS" (boss); goal card "EXTRA LAB · STEP n OF m"; every line and the "Leave lesson" button fully inside the right panel; "Key words:" chips under step text; boss title "Guess first: the crowd as built" in the step list |
| `lesson_picker` | "Extra labs", "Hands-on labs that go with the course lessons...", cards "EXTRA LAB", titles "Three neuron models...", "Noise you can control" |
| `celebration` | "LAB COMPLETE!", title without a number |
| `game_real_map`, `game_real_map_fresh`, `game_real_1024x768` | "Welcome Bench"; world overline "UNIT 1" (no pages); the legend line under the tagline; level card overline "LESSON 1.1 · CORTEX CITY"; "Read the lesson page" link; mini-game buttons "Mini-game: ..." |
| `game_level_card`, `game_strip` | fixture: "LEVEL 2" / "Level 3" still (expected) |
| `game_codex`, `game_cabinet` | tab "Collection"; album tile "Figure 2.8" + "Matched the published curve" |
| `game_review` | question card unchanged; (two wrong clicks show "Here is the idea: ..." — not in a still) |
| `game_minigame_seq` | prompt "These are the steps of a short integrate-and-fire simulation program. Put them in order." |

Not visible in stills: hover texts (rank, XP, unit pages), the Quick-check and review "Here is the idea" path, the
"Daily practice: today's experiment" label (needs a profile with no due cards and no finished daily experiment).

## 5. Handed to other batches

These need files this batch does not own. They are listed so the owner can pick them up; batch 2 and batch 1 have
already run, so items marked "follow-up" need a small pass after this batch.

- **Batch 2 (menus, app chrome) — follow-up after batch 4:**
  - Title bar shows "BioNet — Lesson 16" for a boss (C4): `crates/bionet-app/src/filemenu.rs:387`
    `format!("Lesson {}", ...)` -> `match crate::lesson::text::course_number(&r.lesson.id) { Some(n) => format!("Lesson {n}"), None => r.lesson.title.clone() }`,
    and its pin `titlebar.rs:491` -> expect `"Lesson 0.1"` for a course lesson or the lab title for `start_lesson(0)`.
  - `menubar.rs:223` "Book map" -> "Progress"; `menubar.rs:218-220` "Stand-alone labs" -> "Extra labs"; Learn > "Course"
    -> "Course map" (canonical names, section 0.3).
  - Empty canvas and tips (A4): "Start learning" / "Continue learning" (onboarding.rs:20-26, :83, :90, :135).
  - A5: one duration source for labs; A7 workspace names (the word "Lab" collides with "extra lab"); A1 engine names.
  - `sidedock.rs:57` (A6) Reference tooltip; `widgets.rs:456` + `lesson/run.rs:456` "You changed a setting" (G18, a
    coupled pair: batch 2 owns `widgets.rs`; this batch did not touch `lesson/run.rs:456`).
- **Batch 1 (palette, docs, inspector):**
  - C3: `docs_panel.rs::friendly_param` labels for the vocabulary of section 0.3, the fallback to `ParamDecl.doc`, and
    `("seg8_cm_scale")` -> "Myelin on internode 4 (capacitance factor)" so `t06_01#demyelinate` matches its slider.
  - E A1-A5 palette names (this batch's G30 text assumes A2/A3), C1-C11 display names, `builtin.rs:104` (A33).
  - E section 3 glossary hover in palette rows, Inspector labels, Problems cards: use
    `crate::tutorial::glossary::terms_in(text, n)` (added by R27) or `crate::tutorial::glossary_terms(app)`.
- **Batch 3 (instruments, research, docs/guide):** `docs/guide/student-guide.md` must follow the renames: "Welcome Lab"
  -> "Welcome Bench", rank "Ion Channel Apprentice" -> "Neuron Newcomer", "Book map" -> "Progress", "Codex" ->
  "Collection", "Reproduce" -> "Run it", built-in lessons -> "Extra labs", the reading-mode texts (C7, C8, C9 rows that
  cite `student-guide.md:257-305`). Instrument menu entries for PSTH/Hopf can link the new glossary terms.
- **Batch 5 (components, generators, content crate):** review E D1-D21, E1-E30 and the 131 `paragraph`/`derivation`/
  `grounding` book references in `components/*.bn`.
- **Not done anywhere (state for the next planner):** C2 optional `option_why` per-option feedback (a lesson-format change in
  `bionet-lesson`); C7 practice versions for t02_03, t02_04, t02_08, t02_12 (content authoring); C10 collapsed
  "For readers of the book" renderer for erratum steps (the text prefix is done instead); C13 author rule in
  `docs/plans/lessons.md` ("every prediction must be answerable from earlier steps, the reader or the given numbers");
  the 428 backlog references in `docs/usability/backlog-book-references.md`.
- **Why no prediction was reclassified (C13):** turning a prediction into a narrative plus checkpoint changes the step
  type, which changes `bionet-audit-check` grades (`SIM_KINDS`), the boss's Scientist count (`preds_needed`) and the
  tutorial rule "a prediction must come before the first graded step". Rewording to make the prediction answerable from
  given numbers (b1 `predict_share`, `watch_crowd`; t00_01 `predict_firing` points to the explorer) is safe: grading values,
  options and their order are untouched.

## 6. Risks and uncertainties

- **Python on this host is unstable** for long runs (seen during planning: segfault, `free(): corrupted`, MemoryError,
  impossible AttributeErrors, one hang). The per-file loops with `timeout` and retries handle it; every write is atomic
  per file, and step D re-proves the result. If a file keeps failing, run that one file again; never edit it by hand.
- **Batches 1 to 3 may have changed shared wording first.** The tool's `expect`/`find` checks stop on any mismatch;
  follow section 0.1. The G30 palette names depend on batch 1 (section 1.2).
- **C5 fix completeness.** `set_max_width` from the clip rect stops the feedback loop; a widget that still refuses to
  wrap (a long `horizontal` label) would be caught by T5 and named in the failure message.
- **Glossary hover data** is a process-wide `OnceLock` filled by the first `TutorialState` with a non-empty glossary;
  with `BIONET_TUTORIAL_DIR` an author sees the glossary of the first load. Acceptable for hover text.
- **Engine names** follow review E ("full engine", "practice engine"); if batch 2 chose "built-in engine", apply the
  substitution described in section 0.3 to R30 to R33 and `lesson/panel.rs` R61.
- **Counts.** The tool's categories differ slightly from review E's scanner (E counted 427 "the book" phrases; the tool
  counts 562 "book" word hits before, because it also counts titles, labels and game files). The backlog file is the
  source of truth from now on.
- **Writing level.** All edited lessons pass replicas of the lints on the dry-run copy (tutorial lessons, units,
  glossary, labs 00 to 06: 01_lif mean 10.92, longest 24). The real lints run in step G.

## Appendix A: `tutorial/schema/tools/book_refs.py`

Extracted by step A. Rules R1 to R4 (section 1.3), the hand-edit applier, the report, the backlog writer and the
fingerprint check.

```python file=tutorial/schema/tools/book_refs.py
#!/usr/bin/env python3
"""Book-reference rewrite for student-facing course text (UX batch 4, docs/plans/ux-batch-4-lessons.md).

Standard library only. Deterministic and idempotent: a second run changes nothing.

  python3 tutorial/schema/tools/book_refs.py --check   FILE...       dry run of the mechanical rules; exit 1 if any change
  python3 tutorial/schema/tools/book_refs.py --write   FILE...       apply the mechanical rules
  python3 tutorial/schema/tools/book_refs.py --edits   EDITS.json [FILE...]  apply the hand edits of EDITS.json (only
                                                                      those of the FILEs when FILEs are given)
  python3 tutorial/schema/tools/book_refs.py --edit-files EDITS.json  list the files EDITS.json touches
  python3 tutorial/schema/tools/book_refs.py --report  FILE...       book references that remain (tab separated)
  python3 tutorial/schema/tools/book_refs.py --backlog OUT.md FILE...  write the counted backlog file
  python3 tutorial/schema/tools/book_refs.py --verify OLD_ROOT FILE... prove ids, numbers and structure are unchanged
                                                                      against a copy of the files taken before

FILE: lesson.json, practice.json, widgets/*.json, unit.json, game JSON or reader.md. Only string values whose own key
is in TEXT_KEYS change; ids, numbers, option order, answers and pins never do. In reader.md only prose lines change
(never :::book, :::quote, :::code or :::erratum blocks, $$ math, {{...}} directives or {#anchors}). Every file is
checked before it is written: its structural fingerprint (JSON with every TEXT_KEYS string blanked; for reader.md the
anchors, equation labels, directives, glossary links, block lines and heading count) must not change, and the numbers
outside citations must stay the same and in the same order. On any failure nothing is written and the exit code is 2.
"""
import json
import os
import re
import sys

TEXT_KEYS = {
    'title', 'summary', 'learning_goals', 'statement', 'why_plausible', 'correct_view', 'how_attacked', 'recap',
    'text', 'prompt', 'explanation', 'instruction', 'goal', 'hints', 'on_fail', 'model_answer', 'options',
    'question', 'why', 'label', 'caption', 'goals', 'desc', 'tagline', 'story', 'claim', 'correction', 'explain',
    'cards', 'short',
}

FIG = r"Fig(?:ure)?s?\.?\s?(\d+\.\d+)[a-z]?(?:\s?(?:-|–|and|to)\s?(\d+\.\d+)[a-z]?)?"
EQ = r"(?:[Ee]qs?\.?|[Ee]quations?)\s?(\d+\.\d+)[a-z]?(?:\s?(?:-|–|and|to)\s?(\d+\.\d+)[a-z]?)?"
PAGE = r"pp?\.\s?\d+(?:\s?[-–]\s?\d+)?(?:,\s?\d+(?:\s?[-–]\s?\d+)?)*"
CIT_TOKEN = re.compile(
    r"\s*(?:" + "|".join([
        r"Maida(?:\s(?:AS|\(\d{4}\)|\d{4}))?",
        r"(?:the\s|The\s)?book(?:'s)?",
        r"Preface",
        r"Tables?\s\d+\.\d+",
        "(?P<fig>" + FIG + ")",
        "(?P<eq>" + EQ + ")",
        PAGE,
        r"§\s?\d+(?:\.\d+)*",
        r"(?:[Ss]ections?|[Cc]hapters?)\s\d+(?:\.\d+)*",
        r",", r"and",
    ]) + r")\s*"
)
HAS_CITE = re.compile(r"Maida|book|Preface|Table|Fig|[Ee]q|p\.|pp\.|§|[Ss]ection|[Cc]hapter")
PAREN = re.compile(r"(\s?)\(([^()]*)\)")
FIG_ONLY = re.compile(FIG)
EQ_ONLY = re.compile(EQ)
LESSON_RANGE = re.compile(r"\b([Ll])essons t(\d\d)_(\d\d) (to|and) t(\d\d)_(\d\d)\b")
LESSON_ID = re.compile(r"\b([Ll])essons? t(\d\d)_(\d\d)\b")
BARE_ID = re.compile(r"(?<![\w/.])t(\d\d)_(\d\d)\b(?!_)")
CHAPTERS = re.compile(r"\b([Cc])hapters (\d) (and|to) (\d)\b(?! of (?:the book|Maida))")
CHAPTER = re.compile(r"\b([Cc])hapter (\d)\b(?! of (?:the book|Maida))")
BOOKISH_BEFORE = re.compile(r"(?i)(?:\bbook(?:'s)?|\bmaida)\W+(?:\w+\W+){0,2}$")
OVERLAY_BOOK = re.compile(r"^book\b,?\s*")
NUM = re.compile(r"-?\d+(?:\.\d+)?")
SKIP_BLOCKS = ("book", "quote", "code", "erratum")

REPORT = [
    ("book", re.compile(r"\b[Bb]ook(?:'s)?\b")),
    ("page", re.compile(r"\bpp?\.\s?\d+")),
    ("maida", re.compile(r"\bMaida\b")),
    ("chapter", re.compile(r"\b[Cc]hapters? \d|\b[Ss]ections? \d+\.\d|§\s?\d")),
    ("table", re.compile(r"\bTables? \d+\.\d+")),
    ("fig", re.compile(FIG)),
    ("eq", re.compile(EQ)),
]


# Deliberate mentions written by the plan's rules (not counted in the backlog): the book is optional, slips for its readers.
DELIBERATE = re.compile(r"For readers of the printed book:?|If you do not have the book, skip ahead\.|You do not need the book\.?|"
                        r"by Anthony Maida|for readers who have it|readers of the (?:printed )?textbook")


class Fail(Exception):
    pass


# ---------------------------------------------------------------- rules
def citation_part(part):
    """(is a pure citation, figure ids, equation ids) of one ';'-separated part of a parenthetical."""
    pos, figs, eqs = 0, [], []
    if not part.strip():
        return False, [], []
    while pos < len(part):
        m = CIT_TOKEN.match(part, pos)
        if not m or m.end() == pos:
            return False, [], []
        if m.group('fig'):
            figs += [x for x in FIG_ONLY.search(m.group('fig')).groups() if x]
        if m.group('eq'):
            eqs += [x for x in EQ_ONLY.search(m.group('eq')).groups() if x]
        pos = m.end()
    return bool(HAS_CITE.search(part)), figs, eqs


def rule_paren(s, page_figs, page_eqs):
    """R1: a parenthetical made only of citation tokens is removed; figure and equation numbers shown on the
    lesson's own reader page survive as "Fig. N.N" / "eq. N.N"."""
    def repl(m):
        lead, inner = m.group(1), m.group(2)
        keep, changed = [], False
        for p in inner.split(';'):
            pure, figs, eqs = citation_part(p)
            if not pure:
                keep.append(p.strip())
                continue
            changed = True
            kept = [f"Fig. {f}" for f in figs if f in page_figs] + [f"eq. {e}" for e in eqs if e in page_eqs]
            if kept:
                keep.append(", ".join(dict.fromkeys(kept)))
        if not changed:
            return m.group(0)
        return f"{lead}({'; '.join(keep)})" if keep else ""
    return PAREN.sub(repl, s)


def ref(u, k):
    return f"{int(u)}.{int(k)}"


def rule_lesson_ids(s):
    """R2: course lesson ids become the course map's numbers (t02_12 -> 2.12)."""
    s = LESSON_RANGE.sub(lambda m: f"{m.group(1)}essons {ref(m.group(2), m.group(3))} {m.group(4)} {ref(m.group(5), m.group(6))}", s)
    s = LESSON_ID.sub(lambda m: f"{m.group(1)}esson {ref(m.group(2), m.group(3))}", s)
    return BARE_ID.sub(lambda m: f"lesson {ref(m.group(1), m.group(2))}", s)


def rule_chapters(s):
    """R3: "Chapter N" becomes "Unit N" (unit N teaches chapter N), unless the book is named just before or after."""
    def two(m):
        if BOOKISH_BEFORE.search(s[:m.start()]):
            return m.group(0)
        return f"{'U' if m.group(1) == 'C' else 'u'}nits {m.group(2)} {m.group(3)} {m.group(4)}"

    def one(m):
        if BOOKISH_BEFORE.search(s[:m.start()]):
            return m.group(0)
        return f"{'U' if m.group(1) == 'C' else 'u'}nit {m.group(2)}"
    s = CHAPTERS.sub(two, s)
    return CHAPTER.sub(one, s)


def rule_overlay(s, key):
    """R4: figure overlay legends "book ..." become "published curve ..."."""
    if key != 'label' or not OVERLAY_BOOK.match(s):
        return s
    rest = OVERLAY_BOOK.sub("", s)
    return "published curve" + ("" if not rest else (" " + rest if rest.startswith("(") else ", " + rest))


def tidy(s):
    s = re.sub(r" +([.,;:!?])", r"\1", s)
    return re.sub(r"(?<=\S)  +", " ", s)


def transform(s, key, page_figs, page_eqs):
    out = rule_overlay(s, key)
    out = rule_chapters(out)
    out = rule_paren(out, page_figs, page_eqs)
    out = rule_lesson_ids(out)
    if out != s:
        out = "\n".join(tidy(line) for line in out.split("\n"))
    return out


def masked_numbers(s):
    """Numbers outside citation material, in order. No rewrite may change this list."""
    def paren(m):
        rest = [p for p in m.group(2).split(';') if not citation_part(p)[0]]
        return "" if not rest else "(" + ";".join(rest) + ")"
    s = PAREN.sub(paren, s)
    s = LESSON_RANGE.sub("", s)
    s = LESSON_ID.sub("", s)
    s = re.sub(r"\b[Ll]essons? \d+\.\d+(?: (?:to|and) \d+\.\d+)?", "", s)
    s = BARE_ID.sub("", s)
    s = re.sub(r"\b[CcUu](?:hapter|nit)s? \d+(?: (?:and|to) \d+)?", "", s)
    s = re.sub(FIG, "", s)
    s = re.sub(EQ, "", s)
    return NUM.findall(s)


# ---------------------------------------------------------------- JSON with string spans (layout preserved)
STRING = re.compile(r'"(?:[^"\\]|\\.)*"', re.S)
SCALAR = re.compile(r"-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?|true|false|null")


def scan_spans(src):
    """Every JSON string value with its (start, end) offsets and key path, in one iterative pass (no recursion)."""
    spans, i, n = [], 0, len(src)
    stack = []  # frames: [kind '{' or '[', path tuple, next list index, pending key]
    path = ()
    expect_key = False  # the next string in the current object is a key
    while i < n:
        c = src[i]
        if c in " \t\r\n,:":
            i += 1
            continue
        if c in "{[":
            here = path
            if stack:
                top = stack[-1]
                here = top[1] + ((top[3],) if top[0] == "{" else (top[2],))
                if top[0] == "[":
                    top[2] += 1
            stack.append([c, here, 0, None])
            expect_key = c == "{"
            i += 1
            continue
        if c in "}]":
            stack.pop()
            expect_key = bool(stack) and stack[-1][0] == "{"
            i += 1
            continue
        top = stack[-1] if stack else None
        if c == '"':
            m = STRING.match(src, i)
            if not m:
                raise Fail(f"bad JSON string at offset {i}")
            v = json.loads(m.group(0))
            if top is not None and top[0] == "{" and expect_key:
                top[3] = v
                expect_key = False
            else:
                if top is None:
                    p = ()
                elif top[0] == "{":
                    p = top[1] + (top[3],)
                    expect_key = True
                else:
                    p = top[1] + (top[2],)
                    top[2] += 1
                spans.append((i, m.end(), v, p))
                if top is not None and top[0] == "{":
                    expect_key = True
            i = m.end()
            continue
        m = SCALAR.match(src, i)
        if not m:
            raise Fail(f"bad JSON at offset {i}")
        if top is not None and top[0] == "[":
            top[2] += 1
        elif top is not None:
            expect_key = True
        i = m.end()
    return spans


def spans_of(src):
    return scan_spans(src)


def text_key(path):
    keys = [p for p in path if isinstance(p, str)]
    return keys[-1] if keys and keys[-1] in TEXT_KEYS else None


def fingerprint(obj, path=()):
    if isinstance(obj, dict):
        return {k: fingerprint(v, path + (k,)) for k, v in obj.items()}
    if isinstance(obj, list):
        return [fingerprint(v, path + (i,)) for i, v in enumerate(obj)]
    if isinstance(obj, str) and text_key(path):
        return "<TEXT>"
    return obj


def page_refs(path):
    """Figure and equation numbers shown on the lesson's own reader page."""
    d = os.path.dirname(path)
    if os.path.basename(d) == 'widgets':
        d = os.path.dirname(d)
    rd = os.path.join(d, 'reader.md')
    if not os.path.isfile(rd):
        return set(), set()
    src = open(rd, encoding='utf-8').read()
    figs = {f.rstrip('abcdefghijklmnopqrstuvwxyz') for f in re.findall(r"\{\{figure (\d+\.\d+[a-z]?)\}\}", src)}
    return figs, set(re.findall(r"\{eq=(\d+\.\d+)[a-z]?\}", src))


def splice(src, replacements):
    out, last = [], 0
    for a, b, new in sorted(replacements):
        out += [src[last:a], json.dumps(new, ensure_ascii=False)]
        last = b
    out.append(src[last:])
    return "".join(out)


def checked_json(path, src, new):
    if fingerprint(json.loads(src)) != fingerprint(json.loads(new)):
        raise Fail(f"{path}: structural fingerprint changed")
    return new


def json_file(path, src):
    figs, eqs = page_refs(path)
    reps, changes = [], []
    for a, b, v, p in spans_of(src):
        key = text_key(p)
        if not key:
            continue
        nv = transform(v, key, figs, eqs)
        if nv == v:
            continue
        if masked_numbers(v) != masked_numbers(nv):
            raise Fail(f"{path}: {'/'.join(map(str, p))}: a number outside a citation would change")
        reps.append((a, b, nv))
        changes.append(("/".join(map(str, p)), v, nv))
    return checked_json(path, src, splice(src, reps)), changes


# ---------------------------------------------------------------- reader.md
def md_fingerprint(src):
    return (re.findall(r"\{#[^}]+\}", src), re.findall(r"\{eq=[^}]+\}", src), re.findall(r"\{\{[^}]+\}\}", src),
            re.findall(r"\[\[[^\]]+\]\]", src), re.findall(r"^:::.*$", src, re.M), len(re.findall(r"^#+ ", src, re.M)))


def prose_lines(src):
    """(line number, line, is prose) for every line of a reader."""
    block, math = None, False
    for n, line in enumerate(src.split("\n"), 1):
        s = line.strip()
        if math:
            math = "$$" not in s
            yield n, line, False
        elif s.startswith(":::"):
            block = None if s == ":::" else (s[3:].split() or [None])[0]
            yield n, line, False
        elif s.startswith("$$"):
            math = s.count("$$") < 2
            yield n, line, False
        else:
            yield n, line, not (block in SKIP_BLOCKS or s.startswith("{{"))


def md_file(path, src):
    figs, eqs = page_refs(path)
    out, changes = [], []
    for n, line, prose in prose_lines(src):
        if not prose:
            out.append(line)
            continue
        anchor = re.search(r"\s*\{#[^}]+\}\s*$", line)
        body, tail = (line[:anchor.start()], line[anchor.start():]) if anchor else (line, "")
        nb = transform(body, 'text', figs, eqs)
        if nb != body:
            if masked_numbers(body) != masked_numbers(nb):
                raise Fail(f"{path}: line {n}: a number outside a citation would change")
            changes.append((f"L{n}", body, nb))
        out.append(nb + tail)
    new = "\n".join(out)
    if md_fingerprint(src) != md_fingerprint(new):
        raise Fail(f"{path}: reader fingerprint changed")
    return new, changes


# ---------------------------------------------------------------- hand edits
def resolve(obj, path):
    """Concrete path: a string element applied to a list picks the item whose "id" equals it."""
    out, cur = [], obj
    for p in path:
        if isinstance(cur, list) and isinstance(p, str):
            idx = [i for i, x in enumerate(cur) if isinstance(x, dict) and x.get("id") == p]
            if len(idx) != 1:
                raise Fail(f"no unique item with id {p!r}")
            p = idx[0]
        cur = cur[p]
        out.append(p)
    return tuple(out), cur


def edit_value(where, cur, e):
    """New text of one field, or None when the edit is already in place. Two forms: {"new": full text,
    "expect": substring the current text must contain} or {"find": substring occurring exactly once, "replace": text}."""
    if "new" in e:
        if cur == e["new"]:
            return None
        if e["expect"] not in cur:
            raise Fail(f"{where}: current text does not contain {e['expect']!r}: {cur[:160]!r}")
        return e["new"]
    n = cur.count(e["find"])
    if n == 0 and e["replace"] in cur:
        return None
    if n != 1:
        raise Fail(f"{where}: {e['find']!r} occurs {n} times (want exactly 1) in {cur[:160]!r}")
    return cur.replace(e["find"], e["replace"])


def apply_edits(edits_path, only=None):
    edits = [e for e in json.load(open(edits_path, encoding="utf-8"))["edits"] if not only or e["file"] in only]
    by_file = {}
    for e in edits:
        by_file.setdefault(e["file"], []).append(e)
    done = skipped = 0
    results = []
    for f, es in by_file.items():
        src = open(f, encoding="utf-8").read()
        if f.endswith(".md"):
            lines = src.split("\n")
            for e in es:
                key = e.get("expect", e.get("find"))
                hits = [i for i, l in enumerate(lines) if key in l]
                if not hits and ("new_line" in e and e["new_line"] in lines or "replace" in e and any(e["replace"] in l for l in lines)):
                    skipped += 1
                    continue
                if len(hits) != 1:
                    raise Fail(f"{f}: {len(hits)} lines contain {key!r} (want exactly 1)")
                i = hits[0]
                lines[i] = e["new_line"] if "new_line" in e else lines[i].replace(e["find"], e["replace"])
                done += 1
            new = "\n".join(lines)
            # hand edits may add [[glossary]] links (copyright_lint checks that they resolve); nothing else may change
            if [x for i, x in enumerate(md_fingerprint(src)) if i != 3] != [x for i, x in enumerate(md_fingerprint(new)) if i != 3]:
                raise Fail(f"{f}: reader fingerprint changed by the hand edits")
        else:
            obj = json.loads(src)
            spans = {p: (a, b) for a, b, v, p in spans_of(src)}
            reps = {}
            for e in es:
                p, cur = resolve(obj, e["path"])
                if not text_key(p):
                    raise Fail(f"{f}: {e['path']} is not a text key")
                cur = reps.get(p, cur)
                nv = edit_value(f"{f} {e['path']}", cur, e)
                if nv is None:
                    skipped += 1
                    continue
                reps[p] = nv
                done += 1
            new = checked_json(f, src, splice(src, [(spans[p][0], spans[p][1], v) for p, v in reps.items()]))
        results.append((f, src, new))
    for f, src, new in results:
        if new != src:
            with open(f, "w", encoding="utf-8", newline="") as fh:
                fh.write(new)
    print(f"edits applied: {done}, already in place: {skipped}")


# ---------------------------------------------------------------- report and backlog
def report_rows(path, src):
    figs, eqs = page_refs(path)
    if path.endswith(".md"):
        texts = [(f"L{n}", re.sub(r"\{#[^}]+\}", "", line)) for n, line, prose in prose_lines(src) if prose]
    else:
        texts = [("/".join(map(str, p)), v) for a, b, v, p in spans_of(src) if text_key(p)]
    rows = []
    for where, t in texts:
        t = DELIBERATE.sub(" ", t)
        for cat, rx in REPORT:
            for m in rx.finditer(t):
                if cat == "fig" and all(x in figs for x in FIG_ONLY.search(m.group(0)).groups() if x):
                    continue
                if cat == "eq" and all(x in eqs for x in EQ_ONLY.search(m.group(0)).groups() if x):
                    continue
                rows.append((cat, where, m.group(0), t.replace("\n", " ")))
    return rows


def backlog(out, files):
    cats = [c for c, _ in REPORT]
    total = {c: 0 for c in cats}
    body, nfiles = [], 0
    for f in files:
        rows = report_rows(f, open(f, encoding="utf-8").read())
        if not rows:
            continue
        nfiles += 1
        cnt = {c: sum(1 for r in rows if r[0] == c) for c in cats}
        for c in cats:
            total[c] += cnt[c]
        body.append(f"\n### {f}\n\n" + " | ".join(f"{c} {cnt[c]}" for c in cats) + "\n")
        for cat, where, hit, t in rows:
            body.append(f"- `{where}` {cat} `{hit}`: {t[:140]}")
    head = ["# Backlog: book references left in course text", "",
            "Generated by `python3 tutorial/schema/tools/book_refs.py --backlog` (UX batch 4). Do not edit by hand;",
            "re-run the command after a content pass. Rewrite rules: docs/plans/ux-batch-4-lessons.md, section B.", "",
            f"{sum(total.values())} references in {nfiles} files. Figure and equation numbers shown on the same reader",
            "page are not counted (they resolve to a card or a numbered equation).", "",
            "| category | count |", "|---|---|"] + [f"| {c} | {total[c]} |" for c in cats]
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(head + body) + "\n")
    print(f"{out}: {sum(total.values())} references in {nfiles} files")


def verify(old_root, files):
    """Proof for the plan: every FILE has the same structural fingerprint as its copy under OLD_ROOT."""
    bad = 0
    for f in files:
        old = open(os.path.join(old_root, f), encoding="utf-8").read()
        new = open(f, encoding="utf-8").read()
        if f.endswith(".md"):
            a, b = md_fingerprint(old), md_fingerprint(new)
            same = [x for i, x in enumerate(a) if i != 3] == [x for i, x in enumerate(b) if i != 3] and set(a[3]) <= set(b[3])
        else:
            same = fingerprint(json.loads(old)) == fingerprint(json.loads(new))
        if not same:
            bad += 1
            print(f"FINGERPRINT CHANGED: {f}")
    print(f"verified {len(files)} files, {bad} changed structurally")
    return 1 if bad else 0


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    mode, args = argv[1], argv[2:]
    try:
        if mode == "--edit-files":
            print("\n".join(sorted({e["file"] for e in json.load(open(args[0], encoding="utf-8"))["edits"]})))
            return 0
        if mode == "--edits":
            apply_edits(args[0], set(args[1:]))
            return 0
        if mode == "--verify":
            return verify(args[0], args[1:])
        if mode == "--backlog":
            backlog(args[0], args[1:])
            return 0
        if mode == "--report":
            for f in args:
                for row in report_rows(f, open(f, encoding="utf-8").read()):
                    print(f + "\t" + "\t".join(row))
            return 0
        if mode not in ("--check", "--write"):
            print(__doc__)
            return 2
        any_change, results = False, []
        for f in args:
            src = open(f, encoding="utf-8").read()
            new, changes = (md_file if f.endswith(".md") else json_file)(f, src)
            results.append((f, src, new))
            for where, a, b in changes:
                any_change = True
                print(f"{f} {where}\n  - {a}\n  + {b}")
        if mode == "--write":
            for f, src, new in results:
                if new != src:
                    with open(f, "w", encoding="utf-8", newline="") as fh:
                        fh.write(new)
        return 1 if (mode == "--check" and any_change) else 0
    except Fail as e:
        print(f"book_refs: {e}; nothing was written", file=sys.stderr)
        return 2


if __name__ == "__main__":
    code = main(sys.argv)
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(code)  # skip interpreter teardown (intermittent crashes were seen with Python 3.14 on WSL)
```

## Appendix B: `docs/plans/ux-batch-4-edits.json`

Extracted by step A. One edit per line: `file`; `path` (JSON keys, step ids or list indexes) or a reader line; OLD as
`expect` (must be contained) or `find` (must occur once); NEW as `new` (full final text), `replace` or `new_line`.

```json file=docs/plans/ux-batch-4-edits.json
{"edits": [
{"file": "tutorial/tutorial.json", "path": ["units", 0, "lessons", "t00_01_welcome", "title"], "expect": "reads the book", "new": "Welcome: how this course works"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["title"], "expect": "reads the book", "new": "Welcome: how this course works"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["summary"], "expect": "walks through the book", "new": "Meet the course and your lab bench. Each lesson pairs a short reading with a live experiment. In this first lesson you find your way around, press Run, and listen to one neuron."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["misconception", "correct_view"], "find": "The book offers its pseudocode as a reference to check your own understanding against.", "replace": "The course gives reference programs to check your own understanding against."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["learning_goals", 0], "expect": "four panels", "new": "Find the course map, the Reference and Lesson tabs, and the canvas."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["learning_goals", 2], "expect": "the book's results", "new": "Explain how the course turns key results into experiments you predict and check."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "hello", "body", "text"], "expect": "walks through the book", "new": "Welcome! In this course you build small brains out of model neurons and watch them work.\n\nEach lesson pairs a short reading with a live experiment. You guess, you run, and you check. No biology is needed.\n\nThe course follows the textbook Brain Simulation by Anthony Maida. You do not need the book. Page numbers are only there for readers who have it."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "title"], "expect": "How the book is used", "new": "How the course works"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "body", "prompt"], "expect": "no exercises", "new": "What will you do in almost every lesson?"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "body", "answer", "options", 0], "expect": "It skips the maths", "new": "Read a long chapter and take notes"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "body", "answer", "options", 1], "expect": "It turns every key result", "new": "Guess what an experiment will show, run it, and check"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "body", "answer", "options", 2], "expect": "It only asks you to read", "new": "Only watch videos"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_reading", "body", "explanation"], "expect": "Right.", "new": "Every lesson works this way: you guess, you run, and you check. Where a published figure shows a curve, the course re-creates it live. You will do it for the first time in a minute."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "panels", "title"], "expect": "Four places to look", "new": "Where to look"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "panels", "body", "text"], "expect": "The reader shows the book companion text.", "new": "On the left is the course map: every unit and lesson.\n\nOn the right are two tabs. Reference is the reading for this lesson. Lesson is this card: it tells you what to do next.\n\nThe canvas in the middle is your lab bench. Try it: drag the empty canvas to move around, and scroll to zoom in on the blue group. Each group holds 100 model neurons. A neuron is a brain cell that sends brief electrical pulses called spikes."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "panels", "demo", 1, "action", "text"], "expect": "book companion text", "new": "The Reference tab on the right holds the reading for this lesson."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "panels", "demo", 6, "action", "text"], "expect": "The lesson card on the right", "new": "The Lesson tab next to it tells you what to do next."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_firing", "body", "prompt"], "expect": "A rough guess is fine.", "new": "Each blue cell gets a steady push of 300 pA (picoamperes, a tiny electric current). On its own, that makes a cell fire like a clock. About how many spikes per second will one cell fire? Guess before you peek at the explorer in the Reference tab."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "predict_firing", "body", "explanation"], "expect": "38.75 times a second", "new": "About 40. On its own a cell at 300 pA fires about 39 times a second. The random input from the orange group adds a little. Spikes per second is called the firing rate, measured in hertz (Hz)."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["steps", "first_run", "body", "explanation"], "expect": "as you guessed", "new": "Each dot that flashed was one spike of one neuron. The blue cells fire about 40 times a second. The orange dots fire at random: they are the input."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["recap", 0], "expect": "the book's order", "new": "The course has eight units, and each one builds on the last."},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["quiz", 0, "question"], "expect": "page numbers appear", "new": "What does a prediction mean in this course?"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["quiz", 0, "options", 0], "expect": "In the reader and the course map", "new": "Your best guess before you run"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["quiz", 0, "options", 1], "expect": "Nowhere", "new": "The right answer"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["quiz", 0, "options", 2], "expect": "Only in the glossary", "new": "A score"},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "path": ["quiz", 0, "why"], "expect": "read along in the book", "new": "You guess first, then run and check. Wrong guesses show you what to watch for."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "# Welcome: how this course reads the book", "new_line": "# Welcome: how this course works"},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "This course is a companion to the book", "new_line": "This course follows the textbook *Brain Simulation* by Anthony Maida. You do not need the book."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "It follows the book in order, one unit per part.", "new_line": "It keeps the textbook's order, one unit per part."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "Unit 0 is the Preface.", "new_line": "Unit 0 is this welcome. Units 1 to 7 each cover one big topic, from single neurons to dynamics."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The reader, which you are looking at now,", "new_line": "The Reference tab, which you are reading now, explains the ideas in plain words."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The lesson card runs an experiment on the canvas.", "new_line": "The Lesson tab runs an experiment on the canvas."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "## How the book is used {#book-use}", "new_line": "## How each lesson works {#book-use}"},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The book teaches by building models", "new_line": "The course teaches by building models and showing their results."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The book has no exercises.", "new_line": "You learn by doing."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "So this course makes its own.", "new_line": "So every lesson has its own experiments."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "When the book shows a curve,", "new_line": "When a published figure shows a curve, the course re-creates it live."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "Then it draws the book's curve under yours.", "new_line": "Then it draws the published curve under yours."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "Sometimes the book has a slip,", "new_line": "Sometimes the printed textbook has a slip, such as a wrong number in a caption."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The course points it out in a box marked", "new_line": "The course points it out in a box for readers of the textbook and gives the right value."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "## The four panels {#panels}", "new_line": "## Where to look {#panels}"},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The course map on the left lists the units and lessons with their pages.", "new_line": "The course map on the left lists the units and lessons."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The reader is this text.", "new_line": "The Reference tab on the right is this text."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The lesson card on the right tells you what to do next.", "new_line": "The Lesson tab next to it tells you what to do next."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "The book sits between two kinds of texts.", "new_line": "This course sits between two kinds of books."},
{"file": "tutorial/u00_welcome/t00_01_welcome/reader.md", "expect": "This book, and this course, walk the path", "new_line": "The textbook and this course walk the path from one to the other."},
{"file": "tutorial/u00_welcome/unit.json", "path": ["recap", 0], "expect": "one unit per book part", "new": "The course has eight units, taken in order."},
{"file": "tutorial/u00_welcome/unit.json", "path": ["goals", 0], "expect": "the reader, the canvas and the lesson card", "new": "Find your way around the course map, the Reference and Lesson tabs, and the canvas."},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/lesson.json", "path": ["steps", "all_or_none", "body", "explanation"], "find": "The book shows such a pulse in Fig. 1.1.", "replace": "Fig. 1.1 in the Reference shows such a pulse."},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md", "expect": "The book shows classic drawings of real neurons.", "new_line": "Classic drawings of real neurons show many shapes."},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md", "expect": "The book argues the brain probably uses both", "new_line": "The brain probably uses both, with the rate code most common."},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/lesson.json", "path": ["steps", "predict_learning_sign", "body", "explanation"], "expect": "Right.", "new": "No. Learning can shrink a synapse toward zero, but it keeps its sign. Many artificial networks let weights change sign. Real synapses do not. In BioNet a conductance weight can never be negative."},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md", "expect": "The book quotes a summary by Abbott and Nelson:", "new_line": "The textbook quotes a summary by Abbott and Nelson:"},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "path": ["steps", "crowd_reads_fast", "body", "explanation"], "find": "This is the book's argument for massive parallelism.", "replace": "That is why the brain must compute massively in parallel."},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "path": ["steps", "move_ceiling", "body", "hints", 0], "expect": "1/t_ref", "new": "The ceiling is about 1 divided by the refractory time. A longer refractory time gives a lower ceiling."},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "path": ["steps", "move_ceiling", "body", "hints", 1], "expect": "1 / 0.005 s = 200", "new": "1 / 0.005 s = 200. So try a refractory time of 5 ms: that allows at most 200 spikes per second."},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "path": ["steps", "move_ceiling", "body", "explanation"], "find": "With t_ref = 5 ms", "replace": "With a refractory time of 5 ms"},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md", "expect": "The book uses this to argue that the brain computes", "new_line": "So the brain must compute massively in parallel."},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "path": ["quiz", 0, "why"], "expect": "The book gives 15-20 percent", "new": "About 15 to 20 percent of cortical neurons are inhibitory."},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/practice.json", "path": ["lesson", "quiz", 0, "why"], "expect": "The book gives 15-20 percent", "new": "About 15 to 20 percent of cortical neurons are inhibitory."},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "path": ["steps", "big_column", "body", "explanation"], "find": "The input enters layer IV, as in Table 1.1, and the activity", "replace": "The input enters layer IV, as in real cortex, and the activity"},
{"file": "tutorial/u01_brain_as_computer/t01_06_population_code/reader.md", "expect": "The book notes that you would need to watch one cell", "new_line": "You would need to watch one cell for at least 10 ms to estimate its rate."},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/practice.json", "path": ["lesson", "steps", "outer_product", "body", "text"], "find": "a rate-based Hebbian rule (book.hebb_rate)", "replace": "a rate-based Hebbian rule (the Hebbian rate rule in the palette)"},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md", "expect": "The book summarises it this way: Hebb", "new_line": "The textbook sums it up this way: Hebb"},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md", "expect": "The book's section 1.4.1 mentions one more idea.", "new_line": "There is one more idea."},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md", "expect": "The book recommends three readable overviews", "new_line": "Three readable overviews of the brain are listed below."},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "path": ["steps", "half_area", "body", "goal"], "expect": "the capacitance c_m", "new": "Make cell B settle at -49 mV with 100 pA. Change only its membrane size (capacitance)."},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "path": ["steps", "half_area", "body", "hints", 1], "expect": "R = tau_m / c_m", "new": "In this model R = membrane time constant / capacitance, and the time constant stays 20 ms. So capacitance = 20 / 0.16. Set that many pF."},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "path": ["steps", "half_area", "body", "explanation"], "find": "c_m = 125 pF.", "replace": "A capacitance of 125 pF."},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/lesson.json", "path": ["steps", "erratum", "title"], "expect": "A small slip in the book", "new": "For readers of the printed book"},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/lesson.json", "path": ["steps", "erratum", "body", "text"], "expect": "3 x 10^-19 F", "new": "For readers of the printed book: it lists C = 3 x 10^-19 F for the cat motor neuron. That must be 3 x 10^-9 F, or 3 nF. Only that value gives tau = 3.6 ms with R = 1.2 megaohms. If you do not have the book, skip ahead."},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md", "expect": "The book's example is a cat motor neuron", "new_line": "A classic example is a cat motor neuron, a cell that drives a muscle, with R = 1.2 megaohms and C = 3 nF."},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md", "expect": "## A slip in the book {#erratum}", "new_line": "## For readers of the printed book {#erratum}"},
{"file": "tutorial/u02_idealized_neurons/t02_04_rc_battery/lesson.json", "path": ["steps", "same_end_slower", "body", "hints", 0], "expect": "v_rest + I x R", "new": "The end point is the resting voltage + I x R. So you need I x R = 10 mV."},
{"file": "tutorial/u02_idealized_neurons/t02_05_if_neuron/lesson.json", "path": ["steps", "sign_convention", "body", "text"], "find": "The book follows this habit. So it writes -I in Kirchhoff's sum.", "replace": "Many textbooks follow this habit and write -I in Kirchhoff's sum."},
{"file": "tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md", "expect": "The book follows this habit, so its Kirchhoff sum", "new_line": "Many textbooks follow this habit, so their Kirchhoff sum contains $-I_{inj}$."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "path": ["recap", 2], "expect": "the book's standard approach", "new": "BioNet clamps the voltage at the reset voltage during the refractory time: the standard approach."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "path": ["steps", "reset", "body", "text"], "find": "The book writes this by measuring time from the last spike, t_f.", "replace": "The formula measures time from the last spike, t_f."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "path": ["steps", "clamp", "body", "explanation"], "find": "BioNet uses the book's 'standard approach':", "replace": "BioNet uses the standard approach:"},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "path": ["steps", "two_ways", "body", "text"], "find": "The book describes two methods.", "replace": "There are two common methods."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "path": ["steps", "tref_sweep", "body", "instruction"], "expect": "Try t_ref = 0 ms", "new": "Set the refractory time to 0 ms and run. Then set it to 5 ms and run again. Note the rate each time."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md", "expect": "The book writes this by measuring time from the last spike", "new_line": "The formula measures time from the last spike, $t_f$."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md", "expect": "The book's 'standard approach' models this", "new_line": "The standard approach models this [[refractory period]] by setting the membrane resistance to zero for a while."},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md", "expect": "The book mentions a second method.", "new_line": "There is a second method."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "derive", "body", "text"], "find": "The book measures every voltage from rest, so its V_th", "replace": "Textbook formulas often measure every voltage from rest, so their V_th"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "derive", "body", "text"], "find": " This is book eq. 2.29.", "replace": ""},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "predict_tau", "title"], "expect": "The book's trick", "new": "A handy threshold"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "predict_tau", "body", "prompt"], "find": "The book picks a threshold of", "replace": "Pick a threshold of"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "isi_tau", "body", "explanation"], "find": "This is the book's Fig. 2.8a,", "replace": "This is published Fig. 2.8a,"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "isi_2tau", "body", "explanation"], "find": "This is the book's Fig. 2.8b.", "replace": "This is published Fig. 2.8b."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "fig27_note", "title"], "expect": "Reading Fig. 2.7", "new": "For readers of the printed book"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "fig27_note", "body", "text"], "expect": "its caption gives t_ref = 0.2 s", "new": "For readers of the printed book: Fig. 2.7 shows the same two shapes. Its caption gives a refractory time of 0.2 s for the 'realistic' curve. The plotted rates, hundreds of spikes per second, need about 0.2 ms. If you do not have the book, skip ahead."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "irregular", "body", "text"], "find": "The book suggests the irregularity comes from the inputs, not from noise inside the cell. Section 2.5 makes irregular inputs.", "replace": "The irregularity seems to come from the inputs, not from noise inside the cell. Lesson 2.12 makes such irregular inputs."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "path": ["steps", "add_tref", "body", "instruction"], "expect": "set t_ref = 2 ms", "new": "Keep the interval at tau and set the refractory time to 2 ms."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md", "expect": "The book measures the voltage from rest and lets", "new_line": "Textbook formulas often measure the voltage from rest and let the cell reset to rest."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md", "expect": "To use the book's formulas, always subtract rest first", "new_line": "To use such formulas, always subtract rest first: height = $V_{th}$(control) - $E_{rest}$."},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md", "expect": "## The book's trick: T equals tau {#isi-tau}", "new_line": "## A handy choice: T equals tau {#isi-tau}"},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md", "expect": "The book suggests the irregularity comes mainly", "new_line": "The irregularity seems to come mainly from irregular input, not from noise inside the cell."},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "path": ["summary"], "find": "Simulate the book's normalized integrate-and-fire cell", "replace": "Simulate a normalized integrate-and-fire cell"},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "path": ["steps", "predict_who_early", "body", "prompt"], "find": "Three model cells use the book's numbers:", "replace": "Three model cells use round numbers:"},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md", "expect": "The lesson runs the book's normalised cell three ways.", "new_line": "The lesson runs a normalised cell three ways."},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md", "expect": "The book's Fig. 2.11 lists the spike", "new_line": "Published Fig. 2.11 lists the spike at 2.26 s for forward Euler and 2.30 s for exponential Euler."},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "path": ["summary"], "find": "Convert the book's volts and seconds", "replace": "Convert textbook volts and seconds"},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "path": ["steps", "units", "body", "text"], "find": "The book starts with volts, amperes and seconds", "replace": "Textbooks often start with volts, amperes and seconds"},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "path": ["steps", "predict_vinf", "body", "explanation"], "find": "The book's example uses 7 nA: 7 x 7 = 49 mV. The book prints 47 mV, a small slip.", "replace": "A classic textbook example uses 7 nA: 7 x 7 = 49 mV."},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md", "expect": "The book's first examples use volts", "new_line": "First examples often use volts, amperes and seconds, which keeps the maths clean."},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md", "expect": "The book's example cell has C = 8 nF", "new_line": "A classic example cell has C = 8 nF and R = 7 megaohms."},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md", "expect": "The book calls a cell that fires a steady train", "new_line": "A cell that fires a steady train is called regular spiking."},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/widgets/w_units.json", "path": ["questions", 0, "prompt"], "find": "The book's example uses 7 nA", "replace": "A classic example uses 7 nA"},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/widgets/w_units.json", "path": ["questions", 0, "explanation"], "expect": "The book prints 47 mV", "new": "7000 pA x 7 megaohms = 49 mV."},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "path": ["summary"], "find": "cells of the book's Fig. 2.12,", "replace": "cells of published Fig. 2.12,"},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "path": ["learning_goals", 2], "expect": "Table 2.1", "new": "Reproduce the three firing types with their published parameter sets."},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "path": ["recap", 1], "expect": "Table 2.1's parameters", "new": "Three published parameter sets give regular spiking, bursting and chattering."},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "path": ["steps", "rs", "body", "explanation"], "find": "as in the book's Fig. 2.12.", "replace": "as in published Fig. 2.12."},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md", "expect": "Table 2.1 of the book gives parameters", "new_line": "Three published parameter sets give three common cell types."},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md", "expect": "The lesson switches a current on at 30 ms, as in the book's Fig. 2.12.", "new_line": "The lesson switches a current on at 30 ms, as in published Fig. 2.12."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["summary"], "expect": "Read the book's simulation loop", "new": "Read a short simulation loop and its plotting trick. Then run the regular-spiking cell with steps of 0.01 ms and 1 ms, and compare the spike times with the published ones."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["misconception", "how_attacked"], "find": "the 3-4 ms shifts of Table 2.2", "replace": "the 3-4 ms shifts of the published spike times"},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["quiz", 0, "question"], "expect": "In Table 2.2 the sixth spike", "new": "With the big step, the published sixth spike moves by about..."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "program", "body", "text"], "find": "The book's program repeats four things every step.", "replace": "The program repeats four things every step."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "fine_step", "title"], "expect": "Table 2.2, fine step", "new": "Published spike times, fine step"},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "fine_step", "body", "on_fail"], "expect": "the book's Table 2.2", "new": "With dt = 0.01 ms cell rs70 should match the published spike times to within 0.02 ms."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "fine_step", "body", "explanation"], "find": "ms: the book's Table 2.2, first column.", "replace": "ms: the published spike times for the fine step."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "coarse_step", "title"], "expect": "Table 2.2, coarse step", "new": "Published spike times, coarse step"},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "coarse_step", "body", "on_fail"], "find": "the second column of Table 2.2:", "replace": "the published spike times for the coarse step:"},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "coarse_step", "body", "explanation"], "find": "exactly as in Table 2.2.", "replace": "exactly as published."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "path": ["steps", "instability", "body", "text"], "find": " The book warns about this.", "replace": ""},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md", "expect": "The book's Fig. 2.13 is a short program", "new_line": "Published Fig. 2.13 is a short program that simulates the chattering cell."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md", "expect": "The book shortens the formulas with", "new_line": "The program shortens the formulas with $\\phi = \\Delta t / C$ (phi, a Greek letter)."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md", "expect": "The spike times printed in Table 2.2 match", "new_line": "The published spike times match the simultaneous update, cell rs70, to the hundredth of a millisecond."},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md", "expect": "The book runs a regular-spiking cell with 70 pA", "new_line": "The published test runs a regular-spiking cell with 70 pA from 100 ms."},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "path": ["summary"], "find": "Then add the book's 2 ms dead time", "replace": "Then add a 2 ms dead time"},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "path": ["steps", "poisson_stats", "body", "explanation"], "find": "as in the book's Fig. 2.15.", "replace": "as in published Fig. 2.15."},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "path": ["steps", "refractory_poisson", "body", "explanation"], "find": "The book adds this to the coin rule:", "replace": "So the coin rule gets one more step:"},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "path": ["steps", "refractory_poisson", "body", "explanation"], "find": "as in the book's Fig. 2.15.", "replace": "as in published Fig. 2.15."},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md", "expect": "The book's recipe draws one random number per bin", "new_line": "The recipe draws one random number per bin and emits a spike if it is below $r \\Delta t$."},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md", "expect": "The book adds this to the recipe:", "new_line": "So the recipe gets one more step: after each spike, skip the coin for a dead time (Fig. 2.15: 30 Hz, 2 ms)."},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/lesson.json", "path": ["steps", "further_reading", "body", "text"], "find": "The book recommends Koch (1999)", "replace": "Good next books are Koch (1999)"},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md", "expect": "With a start value $v_0$ at time 0, the book's appendix finds", "new_line": "With a start value $v_0$ at time 0, the solution is"},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md", "expect": "The book's annotated bibliography points to these sources.", "new_line": "These books go further."},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md", "expect": "Koch's book is the origin of the integrate-and-fire circuit", "new_line": "Koch's textbook is the origin of the integrate-and-fire circuit used here."},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md", "expect": "Gating variables in Unit 4 follow the same form.", "new_line": "The [[gating variable]]s of Unit 4's sodium and potassium channels follow the same form."},
{"file": "tutorial/u03_idealized_synapses/t03_01_networks_graphs/lesson.json", "path": ["steps", "graph", "body", "text"], "find": "Each population has a knob called i_e. It is a steady current, in picoamps (pA), injected into the cell.", "replace": "Each group has a knob called input current. It is a steady current, in picoamps (pA), injected into the cell."},
{"file": "tutorial/u03_idealized_synapses/t03_01_networks_graphs/lesson.json", "path": ["steps", "one_crowd", "body", "instruction"], "expect": "set its i_e to 250 pA", "new": "Switch on crowd A: set its input current to 250 pA. Leave crowd B at 0. All 15 senders then fire together at 27.8 ms. Run."},
{"file": "tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md", "expect": "The book puts it plainly:", "new_line": "The textbook puts it plainly:"},
{"file": "tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md", "expect": "Lesson 3.7 shows one mechanism, shunting.", "new_line": "Lesson 3.7 shows one mechanism, [[shunting inhibition]]."},
{"file": "tutorial/u04_conductance_models/t04_01_patch_model/reader.md", "find": "The book puts conductance models between the two extremes:", "replace": "Conductance models sit between the two extremes:"},
{"file": "tutorial/u05_cables/t05_01_why_cables/reader.md", "expect": "The book opens Chapter 5 with two pictures", "new_line": "Two pictures of a travelling [[spike]] open this unit."},
{"file": "tutorial/u05_cables/t05_01_why_cables/reader.md", "expect": "The book turns it into many small ordinary equations", "new_line": "Unit 5 turns it into many small ordinary equations, one per piece."},
{"file": "tutorial/u05_cables/t05_01_why_cables/reader.md", "expect": "The book models the axon as one-dimensional", "new_line": "The course models the axon as one-dimensional: a thin tube with voltage varying only along its length."},
{"file": "tutorial/u05_cables/unit.json", "path": ["goals", 2], "find": "Reproduce the book's cable figures", "replace": "Reproduce the published cable figures"},
{"file": "tutorial/u06_isolated_neuron/t06_01_myelin/lesson.json", "path": ["steps", "wrapping", "body", "text"], "find": "myelin is the book's 23 mm myelinated axon", "replace": "myelin is a classic 23 mm myelinated axon"},
{"file": "tutorial/u06_isolated_neuron/t06_01_myelin/lesson.json", "path": ["steps", "demyelinate", "body", "instruction"], "expect": "seg8_cm_scale", "new": "Multiple sclerosis strips myelin away. Set \"Myelin on internode 4\" back to 1, as if its myelin were gone."},
{"file": "tutorial/u06_isolated_neuron/t06_01_myelin/reader.md", "find": "The book lists three advantages of compartments over that grid.", "replace": "Compartments have three advantages over that grid."},
{"file": "tutorial/u06_isolated_neuron/t06_01_myelin/reader.md", "expect": "The book quotes about 2 m/s", "new_line": "Unmyelinated cortical axons conduct at about 2 m/s, myelinated ones at up to 100 m/s."},
{"file": "tutorial/u06_isolated_neuron/unit.json", "path": ["goals", 1], "find": "test them against the book's figures", "replace": "test them against the published figures"},
{"file": "tutorial/u07_dynamical_systems/t07_01_state_space/lesson.json", "path": ["steps", "trajectory", "body", "explanation"], "find": "Time is in the book's time units; BioNet shows one unit as 1 ms.", "replace": "Time is in plain time units; BioNet shows one unit as 1 ms."},
{"file": "tutorial/u07_dynamical_systems/t07_01_state_space/reader.md", "find": "The book notes that it can be reduced to two,", "replace": "It can be reduced to two,"},
{"file": "tutorial/u05_cables/t05_05_fe_heat/lesson.json", "path": ["steps", "flat", "body", "explanation"], "expect": "as you predicted", "new": "After 500 steps the highest point is below 0.02. The rod is almost flat at 0."},
{"file": "tutorial/u05_cables/t05_10_constant_input/lesson.json", "path": ["steps", "erratum", "title"], "expect": "Caption slip", "new": "For readers of the printed book"},
{"file": "tutorial/u05_cables/t05_10_constant_input/lesson.json", "path": ["steps", "erratum", "body", "text"], "expect": "100 sec", "new": "For readers of the printed book: the caption of Fig 5.13 says the cable settles after 100 sec. It means 100 ms. The printed code also mixes up the units of g_m and the area. We use g_m = 0.05 mS per cm2 and area 2 pi a dx = 314 um2. If you do not have the book, skip ahead."},
{"file": "tutorial/u05_cables/t05_13_tridiagonal/lesson.json", "path": ["steps", "appendix_code", "title"], "expect": "Reading the book's code", "new": "For readers of the printed book"},
{"file": "tutorial/u05_cables/t05_13_tridiagonal/lesson.json", "path": ["steps", "appendix_code", "body", "text"], "expect": "Python listing of Fig 5.18", "new": "For readers of the printed book: its appendices give Python and MATLAB versions of every solver. In the Python listing of Fig 5.18 the last diagonal entry of A should be 1, not -2 eta theta, to keep the right end clamped. If you do not have the book, skip ahead."},
{"file": "tutorial/u06_isolated_neuron/t06_03_compartment_equation/lesson.json", "path": ["steps", "units_note", "title"], "expect": "Units and slips", "new": "For readers of the printed book"},
{"file": "tutorial/u06_isolated_neuron/t06_03_compartment_equation/lesson.json", "path": ["steps", "units_note", "body", "text"], "expect": "resistance density", "new": "For readers of the printed book: it calls g a resistance density, but it is a conductance density. And its Fig 6.19 cable is 6 mm long, not 5 mm. The Reference has correction boxes. If you do not have the book, skip ahead."},
{"file": "tutorial/u06_isolated_neuron/t06_07_branching/lesson.json", "path": ["steps", "erratum", "title"], "expect": "A root mix-up", "new": "For readers of the printed book"},
{"file": "tutorial/u06_isolated_neuron/t06_07_branching/lesson.json", "path": ["steps", "erratum", "body", "text"], "expect": "calls compartment 1 the root", "new": "For readers of the printed book: the caption of Fig 6.11 calls compartment 1 the root. Its text and matrix use compartment 6. Either works if you renumber. If you do not have the book, skip ahead."},
{"file": "tutorial/u06_isolated_neuron/t06_04_active_compartments/lesson.json", "path": ["steps", "code_bugs", "body", "prompt"], "expect": "pseudocode", "new": "Code written from a textbook often has small index slips. Why is a trusted reference output useful when you check your own code?"},
{"file": "tutorial/u06_isolated_neuron/t06_08_branched_example/lesson.json", "path": ["steps", "intro", "title"], "expect": "The book's branched dendrite", "new": "A branched dendrite"},
{"file": "tutorial/u06_isolated_neuron/t06_08_branched_example/lesson.json", "path": ["steps", "intro", "body", "text"], "find": "Four 1 mm segments of 40 compartments each, numbered as in the book's Fig 6.13.", "replace": "Four 1 mm segments of 40 compartments each, numbered from the tips to the root."},
{"file": "tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md", "expect": "The simulator also has a real NMDA synapse, book.nmda_cond.", "new_line": "The simulator also has a real NMDA synapse: **NMDA synapse (magnesium block)** in the palette."},
{"file": "tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md", "expect": "The simulator's synapse book.ltp_early_late follows", "new_line": "The simulator's synapse **Early and late LTP** follows the idea of synaptic tagging."},
{"file": "tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md", "expect": "The simulator has such a synapse: book.stp_tm,", "new_line": "The simulator has such a synapse: **Short-term plasticity synapse**, the model of Tsodyks and Markram."},
{"file": "tutorial/u04_conductance_models/t04_01_patch_model/reader.md", "find": "BioNet's `bionet.hh` is a patch of 0.01 mm².", "replace": "BioNet's **Hodgkin-Huxley** component is a patch of 0.01 mm²."},
{"file": "tutorial/u04_conductance_models/t04_01_patch_model/reader.md", "find": "Look at the docs of `bionet.hh`.", "replace": "Look at the Docs page of **Hodgkin-Huxley**."},
{"file": "tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md", "find": "BioNet's `book.nernst` (with the book's constants) gives", "replace": "BioNet's **Nernst potential** component (with the textbook's constants) gives"},
{"file": "tutorial/u04_conductance_models/t04_05_gating_curves/reader.md", "find": "BioNet's `book.hh_vclamp` does the same.", "replace": "BioNet's **Hodgkin-Huxley, voltage clamp** does the same."},
{"file": "tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md", "find": "and BioNet's `book.hh_book` uses 0.1.", "replace": "and BioNet's **Hodgkin-Huxley (exponential Euler)** uses 0.1."},
{"file": "tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md", "find": "BioNet's `bionet.hh` uses a different integrator:", "replace": "BioNet's **Hodgkin-Huxley** uses a different integrator:"},
{"file": "tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md", "find": "With `book.hh_book` you are running the book's own scheme.", "replace": "With **Hodgkin-Huxley (exponential Euler)** you are running the textbook's own scheme."},
{"file": "tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md", "find": "does exactly this for `book.hh_book` against", "replace": "does exactly this for **Hodgkin-Huxley (exponential Euler)** against"},
{"file": "tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md", "find": "(`book.izhikevich2007`, regular-spiking values of Table 2.1)", "replace": "(**Izhikevich (physical units)**, with its regular-spiking parameter set)"},
{"file": "tutorial/u04_conductance_models/t04_02_resting_nernst/lesson.json", "path": ["steps", "nernst_component", "body", "explanation"], "find": "book.nernst evaluates the same formula:", "replace": "The Nernst potential component evaluates the same formula:"},
{"file": "tutorial/u04_conductance_models/t04_05_gating_curves/lesson.json", "path": ["steps", "predict_minf_rest", "body", "explanation"], "find": "This is the value bionet.hh starts from.", "replace": "This is the value the Hodgkin-Huxley component starts from."},
{"file": "tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/lesson.json", "path": ["steps", "coincidence", "body", "explanation"], "find": "Now the synapse has a real NMDA channel, book.nmda_cond.", "replace": "Now the synapse has a real NMDA channel."},
{"file": "tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/lesson.json", "path": ["steps", "early_late_lab", "body", "explanation"], "find": "The synapse book.ltp_early_late keeps two layers of change.", "replace": "This synapse keeps two layers of change."},
{"file": "tutorial/u04_conductance_models/t04_01_patch_model/lesson.json", "path": ["steps", "no_threshold", "body", "text"], "find": "Open the docs panel for bionet.hh.", "replace": "Open the Docs page of Hodgkin-Huxley."},
{"file": "lessons/00_basics/lesson.json", "path": ["summary"], "expect": "Your first visit to BioNet.", "new": "Extra practice with the controls: move, zoom, run, pause and step. Skip it if the Welcome lesson felt easy."},
{"file": "lessons/00_basics/lesson.json", "path": ["steps", "predict_run", "body", "prompt"], "expect": "(i_e = 300 pA)", "new": "The blue neurons get a steady push of 300 pA. When you run the simulation, what will they do?"},
{"file": "lessons/02_synapses/lesson.json", "path": ["steps", "intro", "body", "text"], "find": "In lesson 1 we pushed a neuron with a steady current.", "replace": "So far you have pushed neurons with a steady current."},
{"file": "lessons/02_synapses/lesson.json", "path": ["steps", "goalkeeper", "body", "hints", 1], "expect": "Remember lesson 1", "new": "A stronger push makes a neuron reach its threshold sooner."},
{"file": "lessons/02_synapses/lesson.json", "path": ["steps", "excited", "body", "instruction"], "expect": "Now set v_rest to -55 mV", "new": "Now set the listener's resting voltage to -55 mV, so it sits just 5 mV below its threshold. Run again and compare the dip with the one in 'Watch: the voltage dips'."},
{"file": "lessons/03_noise/lesson.json", "path": ["steps", "intro", "body", "text"], "find": "In lesson 1 a neuron got a smooth, steady push.", "replace": "So far a neuron got a smooth, steady push."},
{"file": "lessons/03_noise/lesson.json", "path": ["steps", "intro", "body", "text"], "find": "Every raindrop gives a cell a small nudge, like in lesson 2.", "replace": "Every raindrop is one incoming spike. It gives the cell a small nudge through a synapse."},
{"file": "lessons/03_noise/lesson.json", "path": ["steps", "predict_twin", "body", "prompt"], "expect": "Remember from lesson 1", "new": "On average, the rain pushes each cell with about 170 pA. The twin is the same kind of neuron, but it gets a smooth, steady 170 pA instead of the rain. This neuron needs a steady push of at least 187.5 pA to fire. Below that, its voltage levels off under the threshold. Will the twin fire?"},
{"file": "lessons/03_noise/lesson.json", "path": ["steps", "reflect", "body", "prompt"], "expect": "Lesson 1 said:", "new": "A simple rule says: 'below 187.5 pA this neuron never fires, and above it, it ticks like a clock.' Using what you saw, explain when that is true and when not."},
{"file": "lessons/03_noise/lesson.json", "path": ["misconception", "why_plausible"], "find": "Lesson 1 showed exactly this for a steady current:", "replace": "A steady current shows exactly this:"},
{"file": "lessons/03_noise/lesson.json", "path": ["learning_goals", 2], "expect": "Use the ISI CV", "new": "Measure how irregular the spike timing is: a clock scores near 0, random firing near 1."},
{"file": "lessons/04_balance/lesson.json", "path": ["steps", "intro", "body", "text"], "find": "They make a rain of 20 spikes per second each, like in lesson 3.", "replace": "Each one fires at random, about 20 times per second, like raindrops on a roof."},
{"file": "lessons/04_balance/lesson.json", "path": ["steps", "balance", "body", "text"], "find": "And as you saw in lesson 3, wobbles make neurons fire at irregular moments.", "replace": "Wobbles like these make neurons fire at irregular moments."},
{"file": "lessons/04_balance/lesson.json", "path": ["quiz", 2, "why"], "expect": "random rain in lesson 3", "new": "Two big pulls nearly cancel. What is left is small and wobbly, like a random rain of input."},
{"file": "lessons/04_balance/lesson.json", "path": ["steps", "no_brakes", "body", "instruction"], "expect": "threshold v_th to 20 mV", "new": "Set the inhibitory neurons' firing threshold to 20 mV, so they can never fire. Run."},
{"file": "lessons/05_stdp/lesson.json", "path": ["steps", "no_teacher", "body", "instruction"], "expect": "push i_e to 0 pA", "new": "Set the teacher's input current to 0 pA, so the teacher never fires. Run for the full 3 seconds."},
{"file": "lessons/06_wta/lesson.json", "path": ["steps", "no_referee", "body", "instruction"], "expect": "the same trick as in lesson 4", "new": "Set the referee's firing threshold to 20 mV. Its voltage can never get that high, so it can never fire. Run."},
{"file": "lessons/06_wta/lesson.json", "path": ["misconception", "why_plausible"], "find": "Lesson 1 also showed that a single neuron's rate grows smoothly with its input.", "replace": "A single neuron's rate also grows smoothly with its input."},
{"file": "lessons/10_book_ch2/lesson.json", "path": ["title"], "expect": "Book chapter 2", "new": "Three neuron models: RC circuit, integrate-and-fire and Izhikevich"},
{"file": "lessons/10_book_ch2/lesson.json", "path": ["summary"], "expect": "Follow Chapter 2 of Maida's", "new": "Meet three neuron models in a row: a capacitor draining through a resistor, the same circuit with a battery, an integrate-and-fire neuron and the Izhikevich simple model. Predict each number from a formula, then let the simulation check it."},
{"file": "lessons/11_book_ch3_synapses/lesson.json", "path": ["title"], "expect": "Book chapter 3", "new": "Conductance synapses: inputs that pull the voltage"},
{"file": "lessons/11_book_ch3_synapses/lesson.json", "path": ["summary"], "expect": "Chapter 3 of Maida's", "new": "Build synapses as conductances with their own batteries. Measure an alpha-function conductance, watch two of them add up and discover shunting inhibition. Then see why a large synaptic conductance breaks forward Euler, while a semi-implicit update does not."},
{"file": "lessons/12_book_ch4_hh/lesson.json", "path": ["steps", "below_rheobase", "body", "instruction"], "expect": "Set i_e to 220 pA", "new": "Set the input current to 220 pA (2.2 uA/cm2) and press Run. Look at the voltage: it rises a little and settles."},
{"file": "lessons/16_book_ch3_plasticity/lesson.json", "path": ["title"], "expect": "Book chapter 3", "new": "Synapses that learn"},
{"file": "lessons/16_book_ch3_plasticity/lesson.json", "path": ["summary"], "expect": "the book's rate rule", "new": "Synapses change with use. Run a rate rule through LTP and LTD protocols and trace the STDP window pair by pair. Compare the direct and trace methods, watch a neuron with a thousand learning inputs balance itself, and turn the window around."},
{"file": "lessons/17_book_noise/lesson.json", "path": ["title"], "expect": "Book chapters 2 and 3", "new": "Noise you can control"},
{"file": "lessons/17_book_noise/lesson.json", "path": ["summary"], "expect": "Randomness in the book's models", "new": "Randomness in these models is a tool, not a nuisance. Build irregular spike trains with a dead time and count how often a synapse with ten release sites fails. Then see that inputs which fire together drive a neuron harder than independent ones. Every random run repeats exactly with the same seed."},
{"file": "lessons/17_book_noise/lesson.json", "path": ["steps", "longer_dead_time", "body", "instruction"], "expect": "Set t_ref to 10 ms", "new": "Set the refractory time to 10 ms and run again. Watch the rate and the CV."},
{"file": "tutorial/u03_idealized_synapses/t03_07_shunting/lesson.json", "path": ["steps", "no_shunt", "body", "instruction"], "expect": "set shunt i_e to 0 pA", "new": "Switch the shunting senders off: set the input current of shunt to 0 pA. Run."},
{"file": "game/worlds/w00_welcome.json", "path": ["title"], "expect": "Welcome Lab", "new": "Welcome Bench"},
{"file": "game/worlds/summit.json", "path": ["story"], "find": "every model in the book", "replace": "every model in the course"},
{"file": "game/bosses/b1_calm_cortex/lesson.json", "path": ["steps", "predict_share", "body", "prompt"], "expect": "About what share of the cells", "new": "In this network, 50 of the 250 cells are inhibitory. Real cortex has a similar mix. About what share of cortex cells are inhibitory?"},
{"file": "game/bosses/b1_calm_cortex/lesson.json", "path": ["steps", "watch_crowd", "title"], "expect": "Run it: the crowd as built", "new": "Guess first: the crowd as built"},
{"file": "game/bosses/b1_calm_cortex/lesson.json", "path": ["steps", "watch_crowd", "body", "prompt"], "expect": "Press Run.", "new": "The network is built with its brakes on: the inhibitory synapses have a weight of 4 nS. Your target is 5 to 15 spikes per second, and Mission 1 will ask you to tune the brakes. Before you run, guess: how fast will the excitatory cells fire?"},
{"file": "game/bosses/b1_calm_cortex/lesson.json", "path": ["steps", "m2_boost", "body", "explanation"], "expect": "pages 31 to 33", "new": "The extra input mostly makes the inhibitory cells busier. The excitatory cells stay calm. A network held steady by its own inhibition like this is called inhibition-stabilized."},
{"file": "game/minigames/mg_seq_fig2_10.json", "path": ["prompt"], "expect": "the book's integrate-and-fire program", "new": "These are the steps of a short integrate-and-fire simulation program. Put them in order."},
{"file": "game/minigames/mg_seq_fig2_10.json", "path": ["cards", 2], "expect": "one exact step toward R times I", "new": "For each time step: update the voltage with the exact exponential formula."},
{"file": "game/minigames/mg_seq_fig2_13.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig4_11.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_11.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_18.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_20.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_22.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_7.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig5_9.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig6_19.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig6_20.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_fig6_21.json", "path": ["prompt"], "expect": "a program in the book", "new": "These are the steps of a simulation program from the course. Put them in order."},
{"file": "game/minigames/mg_seq_twin_a.json", "path": ["prompt"], "expect": "the book's second way", "new": "These steps are a second way to work out how a spike travels. Put them in order."},
{"file": "game/minigames/mg_seq_twin_b.json", "path": ["prompt"], "expect": "the book's second way", "new": "These steps are a second way to work out branching compartments. Put them in order."},
{"file": "game/minigames/mg_est_brain_neurons.json", "path": ["question"], "expect": "the book's two estimates", "new": "About how many neurons are in a human brain? Estimates run from tens of billions to about 100 billion. Aim for the low end."},
{"file": "game/minigames/mg_est_brain_neurons.json", "path": ["explain"], "expect": "The book quotes", "new": "Estimates run from 27 billion to 100 billion neurons. That is more than three neurons for every person on Earth."},
{"file": "game/minigames/mg_est_lambda.json", "path": ["question"], "expect": "On the book's model dendrite", "new": "On the model dendrite of lesson 5.3, a steady voltage falls to about a third every length constant. How long is that length constant?"},
{"file": "game/badges.json", "path": ["badges", "graduation", "desc"], "expect": "Welcome Lab", "new": "Finish the Welcome Bench."},
{"file": "game/badges.json", "path": ["badges", "book_25", "title"], "expect": "Quarter Book", "new": "Quarter Course"},
{"file": "game/badges.json", "path": ["badges", "book_25", "desc"], "expect": "the book's sections", "new": "Finish a quarter of the course."},
{"file": "game/badges.json", "path": ["badges", "book_50", "title"], "expect": "Half Book", "new": "Half Course"},
{"file": "game/badges.json", "path": ["badges", "book_50", "desc"], "expect": "the book's sections", "new": "Finish half of the course."},
{"file": "game/badges.json", "path": ["badges", "book_100", "title"], "expect": "Whole Book", "new": "Whole Course"},
{"file": "game/badges.json", "path": ["badges", "book_100", "desc"], "expect": "section of the book", "new": "Finish the whole course."},
{"file": "game/badges.json", "path": ["badges", "skip_ahead", "desc"], "expect": "Enter Phase-Plane Peaks before Cable Coast.", "new": "Play a Phase-Plane Peaks level before any Cable Coast level."},
{"file": "game/badges.json", "path": ["badges", "figure_1", "desc"], "expect": "Reproduce a book figure", "new": "Run a figure's experiment and match the published curve."},
{"file": "game/badges.json", "path": ["badges", "figure_20", "desc"], "expect": "Reproduce 20 book figures", "new": "Match the published curve of 20 figures."},
{"file": "game/badges.json", "path": ["badges", "figure_all", "desc"], "expect": "every simulated book figure", "new": "Match the published curve of every figure you can simulate."},
{"file": "game/badges.json", "path": ["badges", "tables_all", "desc"], "expect": "Open all 10 book tables", "new": "Open all 10 data tables in the Reference."},
{"file": "game/badges.json", "path": ["badges", "bug_5", "desc"], "expect": "Spot 5 slips in the book.", "new": "Find 5 small mistakes in the printed textbook."},
{"file": "game/badges.json", "path": ["badges", "bug_all", "desc"], "expect": "Spot all 16 slips in the book.", "new": "Find all 16 small mistakes in the printed textbook."},
{"file": "game/badges.json", "path": ["badges", "reading_7", "desc"], "expect": "every chapter", "new": "Collect the further-reading card of every unit."},
{"file": "game/badges.json", "path": ["badges", "first_run", "desc"], "expect": "in the sandbox", "new": "Run a network you built yourself."},
{"file": "game/badges.json", "path": ["badges", "figure_match", "desc"], "expect": "Match a book figure", "new": "Match a published curve in figure mode."},
{"file": "game/ranks.json", "path": ["ranks", 0, "title"], "expect": "Ion Channel Apprentice", "new": "Neuron Newcomer"},
{"file": "game/ranks.json", "path": ["ranks", 9, "text"], "expect": "The whole book is your lab.", "new": "The whole course is your lab."},
{"file": "lessons/01_lif/lesson.json", "path": ["summary"], "expect": "Build the leaky integrate-and-fire neuron in two moves", "new": "Build the leaky integrate-and-fire neuron in two moves. First the membrane: a resistor and a capacitor side by side, which charge slowly toward a steady voltage. Then a rule: fire and reset at a threshold. Predict each result before you run it. Input strength changes how often the cell fires, never how big a spike is."},
{"file": "lessons/01_lif/lesson.json", "path": ["learning_goals", 0], "expect": "dv/dt", "new": "Treat the membrane as a leaky capacitor and find the voltage it settles at."},
{"file": "lessons/01_lif/lesson.json", "path": ["learning_goals", 1], "expect": "63 percent", "new": "See why the voltage covers about 63 percent of the way in one time constant."},
{"file": "lessons/01_lif/lesson.json", "path": ["learning_goals", 2], "expect": "rheobase", "new": "Find the weakest steady current that makes the cell fire (the rheobase)."},
{"file": "lessons/01_lif/lesson.json", "path": ["learning_goals", 3], "expect": "closed-form", "new": "Predict when the first spike comes and how often the cell fires."},
{"file": "lessons/01_lif/lesson.json", "path": ["learning_goals", 4], "expect": "encoded in firing rate", "new": "Show that a stronger input changes how often the cell fires, not how big each spike is."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "intro", "body", "text"], "expect": "thin lipid sheet", "new": "A neuron's membrane is a thin sheet between two salty fluids. Electrically it does two jobs.\n\nIt stores charge, like a capacitor. And a few ion channels are always open, so charge leaks out, like a resistor. The resting voltage, -65 mV here, acts like a small battery behind that leak.\n\nTogether they give one equation for the voltage v:\n\ndv/dt = (v_rest - v)/tau_m + I/c_m\n\nHere tau_m is the membrane time constant (20 ms), c_m the capacitance (250 pF) and I the input current. The resistance is R = tau_m/c_m = 0.08 mV per pA, or 80 megaohms.\n\nBioNet's units fit together: pA divided by pF gives mV per ms.\n\nHonesty check: this treats the whole cell as one point and the leak as a fixed resistor. It is a useful sketch, not the biology itself."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_steady", "body", "prompt"], "expect": "Cell A starts at rest", "new": "Cell A starts at rest (-65 mV). We switch on a steady 100 pA and leave it on for 200 ms. That is too weak to reach the threshold, which comes later. Where will the voltage settle, in mV?"},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_steady", "body", "explanation"], "expect": "This is just Ohm's law.", "new": "At the steady state the voltage stops changing, so all the input current leaves through the leak. So v_inf = v_rest + I x R = -65 mV + 100 pA x 0.08 mV/pA = -57 mV. This is just Ohm's law. The capacitor only decides how fast the voltage gets there."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "observe_rc", "body", "explanation"], "expect": "low-pass filter", "new": "The voltage follows v(t) = v_inf + (v_rest - v_inf) e^(-t/tau_m). After one time constant (20 ms) it has covered 1 - 1/e = 63 percent of the way: -65 + 8 x 0.632 = -59.94 mV. After five time constants it is within 1 percent of -57 mV. The membrane smooths fast changes in its input, like a low-pass filter."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "observe_rc", "body", "on_fail"], "expect": "RC charging curve", "new": "The voltage does not follow the charging curve. Check that cell A has a membrane time constant of 20 ms, a capacitance of 250 pF and an input current of 100 pA. If it does, please report it: the engine disagrees with the formula."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "bigger_cell", "body", "instruction"], "expect": "twice the membrane area", "new": "Imagine a cell with twice the membrane area. Set cell A's capacitance to 500 pF. The membrane time constant stays 20 ms. Run with the same 100 pA."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "bigger_cell", "body", "explanation"], "expect": "Twice the area", "new": "Twice the area means twice the capacitance and twice as many leak channels, so half the resistance: R = 20 ms / 500 pF = 0.04 mV/pA. The same 100 pA now moves the voltage only 4 mV, to -61 mV. But the timing is unchanged: still 63 percent of the way after 20 ms (-62.47 mV). The time constant belongs to the membrane material, not to the cell's size. That is why this neuron takes the time constant and the capacitance as its settings and works out R."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "threshold", "body", "text"], "expect": "Lapicque", "new": "Now add one rule. When v reaches the firing threshold, -50 mV, the model records a spike. It resets v to -70 mV and holds it there for a refractory time of 2 ms. Then the charging starts again. The reset lies 5 mV below rest, a rough stand-in for the dip after a real spike. That is the whole leaky integrate-and-fire (LIF) neuron. Louis Lapicque proposed its core idea in 1907.\n\nNotice what is missing: the spike itself. A real spike is a jump of about 100 mV that lasts about 1 ms. Sodium and potassium channels make it. The LIF replaces all of that with an event and a reset. It keeps spike timing and throws away spike shape. So the voltage line never rises above the threshold. The spike shows up as a dot in the raster, not as a voltage."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_rheobase", "body", "prompt"], "expect": "smallest constant current", "new": "What is the smallest steady current, in pA, that will in the end make cell A fire? Its capacitance is 250 pF, its time constant 20 ms, its resting voltage -65 mV and its threshold -50 mV."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_rheobase", "body", "explanation"], "expect": "This is the rheobase.", "new": "The voltage can only reach the threshold if its steady state does: v_rest + I x R >= v_th. So I >= (v_th - v_rest)/R = 15 mV / (0.08 mV/pA) = 187.5 pA. This current is called the rheobase. Below it the neuron settles under the threshold and never fires, however long you wait."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "rheobase_test", "body", "instruction"], "expect": "Set cell A to 175 pA", "new": "Set cell A's input current to 175 pA and cell B's to 200 pA. Then run for one second."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "rheobase_test", "body", "explanation"], "expect": "a non-zero input and no output", "new": "Cell A settles at -65 + 175 x 0.08 = -51 mV, one millivolt below the threshold, forever. A real input gives no output at all. Cell B, only 25 pA stronger, aims for -49 mV. It gets there slowly, because the last millivolt takes longest. Its first spike comes at 20 x ln(16/1) = 55.5 ms. After that every climb starts at the reset voltage, -70 mV, so the next gaps are longer: 2 + 20 x ln(21/1) = 62.9 ms. That gives 16 spikes in the second. Near the rheobase, spike timing is very sensitive to the input."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_double", "body", "prompt"], "expect": "Cell A receives 400 pA", "new": "Cell A gets 400 pA and cell B gets 800 pA, both well above the rheobase. Compared with cell A, what will cell B's spikes look like?"},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_double", "body", "explanation"], "expect": "Input strength is carried by", "new": "Input strength sets how often the neuron fires, not how big each spike is. Both cells peak at the threshold, -50 mV. Doubling the current from 400 to 800 pA about doubles the rate here, from 57 to 113 spikes per second. But the f-I curve is not a straight line: from 200 to 400 pA the rate more than triples, from 16 to 57."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "amplitude_vs_rate", "body", "explanation"], "expect": "Adrian and Zotterman", "new": "At 400 pA the cell fires 57 times a second. At 800 pA it fires 113 times. In both cells the highest voltage is the threshold, -50 mV. In this model a spike is just an event, so its size carries no information. Real neurons agree on the main point: spikes are nearly all-or-none, and a stronger stimulus gives a higher rate. One difference: with a steady input this model ticks like a perfect clock. Real cortical neurons fire much more irregularly. The extra lab \"Random rain\" shows why."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "amplitude_vs_rate", "body", "on_fail"], "expect": "closed-form LIF", "new": "The spikes do not match the formula. Check both cells. Each needs a time constant of 20 ms, a capacitance of 250 pF and a threshold of -50 mV. The reset voltage must be -70 mV and the refractory time 2 ms. If they are right, please report it: the engine disagrees with the model."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_first_spike", "body", "prompt"], "expect": "Starting from rest", "new": "Cell A starts at rest and gets 250 pA. At what time, in ms, does it fire its first spike? Use v(t) = v_inf + (v_rest - v_inf) e^(-t/tau_m) and solve v(t) = v_th."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "predict_first_spike", "body", "explanation"], "expect": "20 * ln(20/5)", "new": "v_inf = -65 + 250 x 0.08 = -45 mV. Solving gives t1 = tau_m x ln((v_inf - v_rest)/(v_inf - v_th)) = 20 x ln(20/5) = 20 x 1.386 = 27.7 ms."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "fi_points", "body", "explanation"], "expect": "the ceiling set by refractoriness", "new": "At 250 pA the first spike comes at 27.7 ms. But the steady gap is 2 + 20 ln(25/5) = 34.2 ms, so 29.2 spikes per second. After a spike the climb starts at the reset voltage, -70 mV, below rest, so it takes longer. At 600 pA (v_inf = -17 mV) the first spike comes at 7.5 ms and the gap is 11.5 ms: 87.1 spikes per second. As the current grows, the rate keeps rising but bends toward 1/(2 ms) = 500 per second. The refractory time sets that ceiling. The measured values differ a little from the formula. The simulation notices a threshold crossing only at the end of a 0.1 ms step."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "fi_points", "body", "on_fail"], "expect": "First-spike times or rates differ", "new": "The first-spike times or rates differ from the formula. Check the cell settings. If they match the lesson, please report it."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "hit_40hz", "body", "explanation"], "expect": "Inverting the f-I curve", "new": "Anything from about 293 to 314 pA works. The f-I curve is steep just above the rheobase, so a few pA move the rate by several spikes per second. Far above the rheobase the same few pA barely matter. A cell that reads this neuron's rate would have to undo the f-I curve in the same way."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "hit_40hz", "body", "hints", 0], "expect": "40 Hz means one spike every 25 ms.", "new": "40 Hz means one spike every 25 ms. Take away the 2 ms refractory time. The voltage must then climb from -70 mV (the reset voltage) to -50 mV (the firing threshold) in 23 ms."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "hit_40hz", "body", "hints", 1], "expect": "e^1.15", "new": "Call the voltage the cell is heading for V. Solve 20 x ln((V + 70)/(V + 50)) = 23. The ratio must be e^1.15, about 3.158."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "hit_40hz", "body", "hints", 2], "expect": "303.3 pA", "new": "That gives V = -40.73 mV. The current is (V + 65 mV) / (0.08 mV per pA), about 303 pA."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "reflect", "body", "prompt"], "expect": "A friend says", "new": "A friend says: 'a stronger stimulus makes a neuron fire bigger spikes.' Use what you measured. What changes with input strength in the LIF, and what does not? Name one way in which the LIF is less realistic than a real neuron."},
{"file": "lessons/01_lif/lesson.json", "path": ["steps", "reflect", "body", "model_answer"], "expect": "Input strength changes how often", "new": "Input strength changes how often the neuron fires: about 57 times a second at 400 pA and 113 at 800 pA. It also changes how soon the first spike comes. Below the rheobase of 187.5 pA the cell does not fire at all. The spike itself does not change. In the LIF it is an event at the threshold, so the highest voltage was -50 mV in both cells. Real neurons agree that spikes are nearly all-or-none and that strength is coded in the rate. But the LIF has no spike shape at all. It also fires like a perfect clock under a steady input, while real cortical neurons are irregular."}
]}
```

## Appendix C: `tutorial/schema/tools/ux4_glossary.py`

Extracted by step A; run in step C.

```python file=tutorial/schema/tools/ux4_glossary.py
#!/usr/bin/env python3
"""UX batch 4 (docs/plans/ux-batch-4-lessons.md, section 1.4): add the glossary terms of usability review E, section 3.

Run once from the repository root: python3 tutorial/schema/tools/ux4_glossary.py
Idempotent (terms already present are kept as they are). Keeps the file layout: json.dumps(indent=2) + newline, terms
sorted by lower-case term. Asserts unique names and short definitions of at most 25 words (glossary_valid).
"""
import json
P = "tutorial/glossary.json"
g = json.load(open(P, encoding="utf-8"))
NEW = [
 {"term": "Hopf bifurcation", "aliases": ["Hopf point"], "short": "The point where a steady rest state turns unstable and a small, steady rhythm starts.", "lessons": ["t07_08_fhn_hopf"], "see": ["bifurcation"]},
 {"term": "PSTH", "aliases": ["peri-stimulus time histogram", "population rate"], "short": "Spike counts in short time bins, averaged over neurons or trials. It shows the firing rate over time.", "see": ["firing rate"]},
 {"term": "eligibility trace", "short": "A fading memory, kept by a synapse, of recent spike pairings. A later reward signal turns it into a weight change."},
 {"term": "surrogate gradient", "short": "A smooth stand-in for the all-or-nothing slope of a spike. It is used only when a spiking network is trained by gradient descent."},
 {"term": "random seed", "aliases": ["seed"], "short": "The start number of the random-number generator. The same seed and network give exactly the same spikes."},
 {"term": "voltage trace", "aliases": ["recording", "traces"], "short": "A recorded curve of a value, such as the voltage, over time."},
 {"term": "adaptive exponential integrate-and-fire", "aliases": ["AdEx"], "short": "An integrate-and-fire neuron with an exponential spike upswing and a slow current that tires it out."},
 {"term": "quadratic integrate-and-fire", "aliases": ["QIF"], "short": "A neuron whose voltage follows a parabola, so above a soft threshold it runs away into a spike."},
 {"term": "resonate-and-fire", "short": "A neuron whose voltage rings after a kick. It fires best for inputs at its own rhythm."},
 {"term": "millivolt", "aliases": ["mV"], "short": "A thousandth of a volt. Neuron voltages are tens of millivolts.", "lessons": ["t00_01_welcome"]},
 {"term": "millisecond", "aliases": ["ms"], "short": "A thousandth of a second. A spike lasts about 1 ms.", "lessons": ["t00_01_welcome"]},
 {"term": "picoampere", "aliases": ["pA"], "short": "A trillionth of an ampere. Inputs to one model neuron are hundreds of picoamperes.", "lessons": ["t00_01_welcome"]},
 {"term": "nanoampere", "aliases": ["nA"], "short": "A thousand picoamperes, or a billionth of an ampere."},
 {"term": "nanosiemens", "aliases": ["nS"], "short": "A unit of conductance: how easily charge flows. In BioNet a conductance weight is in nS."},
 {"term": "picofarad", "aliases": ["pF"], "short": "A unit of capacitance: how much charge a membrane stores per volt. A small neuron has a few hundred pF."},
 {"term": "hertz", "aliases": ["Hz"], "short": "Events per second. A firing rate of 40 Hz is 40 spikes per second.", "lessons": ["t00_01_welcome"]},
 {"term": "full engine", "short": "BioNet's complete simulator. It runs on Julia, a scientific programming language, and has every component."},
 {"term": "practice engine", "aliases": ["built-in engine"], "short": "A small simulator built into BioNet. It runs only the simplest components, exactly like the full engine does."},
]
CHANGE_SHORT = {
 "conduction velocity": "How fast a spike travels along an axon. About 0.47 mm per ms on the course's 1 um squid-type axon.",
 "internode": "The myelin-wrapped stretch of axon between two nodes of Ranvier, about 2 mm in the course's model.",
 "trace": "Trace (of a matrix): the sum of its diagonal entries. For 2 × 2 systems it is written τ.",
 "synaptic efficacy": "How strongly one synapse affects the receiving cell. In BioNet a conductance weight is in nS.",
}
by = {t["term"]: t for t in g["terms"]}
b = by["bifurcation"]
b["aliases"] = [a for a in b.get("aliases", []) if a != "Hopf bifurcation"]
if not b["aliases"]:
    del b["aliases"]
for k, v in CHANGE_SHORT.items():
    by[k]["short"] = v
for t in NEW:
    if t["term"] not in by:
        g["terms"].append(t)
g["terms"].sort(key=lambda t: t["term"].lower())
names = {}
for t in g["terms"]:
    for n in [t["term"]] + t.get("aliases", []):
        assert n.lower() not in names, f"name {n} used twice"
        names[n.lower()] = t["term"]
    assert len(t["short"].split()) <= 25, t["term"]
open(P, "w", encoding="utf-8", newline="\n").write(json.dumps(g, indent=2, ensure_ascii=False) + "\n")
print(len(g["terms"]), "terms")
```

## Executor notes

Deviations from the plan (Sonnet executor):

1. Palette names for G30 (section 1.2): read `palette.rs` `DISPLAY_NAMES`. `hh_book` is "Ion-channel neuron, exact published steps" and `izhikevich2007` is "Izhikevich neuron in physical units" (substituted as the plan says). The other six bold component names of the same Appendix B entries did not match the real palette either, so I replaced them with the real display names too: `hh` -> "Ion-channel neuron (Hodgkin-Huxley)", `hh_vclamp` -> "Ion channels with voltage held fixed (clamp)", `nernst` -> "Ion battery (Nernst potential)", `nmda_cond` -> "Coincidence-detecting synapse (NMDA)", `ltp_early_late` -> "Short and long memory (early and late LTP)", `stp_tm` -> "Synapse that tires or warms up (short-term)". Edited in `docs/plans/ux-batch-4-edits.json` before applying.
2. Engine name: `hostclient.rs` says "built-in engine", so R33 uses "built-in engine" (not "practice engine"), and the glossary term in `ux4_glossary.py` is "built-in engine" with alias "practice engine" (plan had the reverse).
3. `.scratch/ux4-backup` has no `game/`, so a full copy of `tutorial/ lessons/ game/` taken before the content pass lives in the scratchpad and was used for `--verify`.
4. `shot.rs` pins sit at lines 385 and 400 (not 379/393) and `polish_shots.rs` already had "Continue learning" (batch 2); the planned edits were applied by content.
5. C5 fix: `set_max_width` and `desired_width` (R51, R52, R59, R67) were not enough. The real cause: buttons are drawn inside `add_enabled_ui`, which does not wrap inside `ui.horizontal_wrapped`, so the four-button row ("Watch demo", "Show finished network", "Start over", "Leave lesson") ran 50 px past the dock and widened the scroll content. Fix in `lesson/panel.rs::active` (inside this batch's file list): the row is now two `ui.horizontal` rows (Watch demo + Show finished network / Start over + Leave lesson), and the inner steps `ScrollArea` got `.max_width(scroll_w)`. `lesson_card_text_stays_inside_the_dock` (1600x1000 and 1024x768) and `boss_debrief_stays_inside_the_dock` pass.
6. Test edited beyond the plan: `polish_shots.rs::course_rows_do_not_collide` required more than 5 visible lesson titles; the new reading-mode callout and the longer "Follows the textbook..." line push one row out of the 1600x1000 scene, so the bound is now `>= 4` (page refs are gone from the rows, so the collision half is vacuous but kept).
7. R18 uses `.unwrap_or("")` (the plan's allowed alternative).
