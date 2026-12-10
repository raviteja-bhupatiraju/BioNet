# Backlog 3: lesson features (practice versions, per-option "why", one progress picture)

Planner: Opus. Executor: a Sonnet agent with no other context. Background (read only if a step is unclear):
`docs/usability/review-C-lessons.md` (C2, C7, C19), `docs/plans/ux-batch-4-lessons.md` (section 5 "Not done anywhere"
and its Executor notes), `docs/plans/ux-integration.md` (section 0.2, canonical words). The standard for every text is
"a college student who has NOT read the book".

Three items, in this order of execution: **B (per-option why)**, then **A (practice versions)**, then **C (one
progress picture)**. B goes first because the new practice files of A are copied from lesson.json and must inherit
the new `option_why` lines.

---

## 0. Read first

### 0.1 Hard rules (from the user; never break them)

- Never change lesson ids, step ids, option order, answers (`correct`, numeric `value`/`tol`), grading values
  (conditions, tests, windows) or pinned numbers of any **lesson.json**, bosses or extra labs. A practice.json is a
  separate lesson; its own conditions and pins are allowed (that is how the existing mechanism works, section A.1).
- Old saved files must still load (tests T-B1, T-C3 prove it). No storage struct gets a new required field.
- Do NOT edit anything under `docs/` except the two files this plan names: the generated
  `docs/usability/backlog-option-why.md` (step S8) and the "Executor notes" section at the end of this plan.
- Strings the code READS (ids, keys, file names, `"What differs: "` prefix once added) are not renamed.
- Two plans ran before this one on the same repo: `docs/plans/backlog-1-app.md` (settings.rs, titlebar.rs,
  plots/instruments text sizing) and `docs/plans/backlog-2-bookrefs.md` (wording-only edits of lesson text). So:
  **match every OLD text by exact string, never by line number**, and read each file's current content before you edit
  it. Line numbers below are hints only. If an OLD string is not found exactly once, read the surrounding code, apply
  the same change to the current form, and write one line about it in "Executor notes".
- Never start the GUI. Headless shots (`bionet-app --headless --shot ...`) and tests are fine.
- Rust builds, checks and tests run on `dn1`, never locally (see 0.3).

### 0.2 Facts verified while planning (2026-11-15; re-verify the ones marked *)

- The course has **78 lessons** (not 83): 15 tier `R0` and 63 tier `R0j` (`tutorial/tutorial.json`). 3 R0j lessons
  have a `practice.json` (t01_01, t01_05, t01_07), so **60 lessons open in reading mode** without the full engine
  today; after item A it is **56**.
- The lesson picker "Extra labs" lists **15** labs (every `lessons/*/lesson.json`: 00-06 and 10-17), not 7. 8 of them
  (10-17) have `"engine": "julia"`. 4 more game labs (`game/labs/*`, ids `bionet.game.lab_*`) appear only on the
  game's world map.
- The built-in engine (bionet-ref) runs exactly 4 components: `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`,
  `bionet.exp_cond_stdp` (`crates/bionet-ref/src/builtin.rs` `all()`, `crates/bionet-app/src/problems.rs`
  `REF_SUPPORTED`; the Julia engine intercepts the same 4 builtins, `engine-julia/src/build.jl`
  `resolve_builtin_params`). LIF uses `Solver::ExactLinear` (exact for a constant input), its `v` starts at
  `v_rest` (no initial-voltage parameter), all params are live. It cannot record synapse weights and cannot change a
  projection parameter during a run (`tutorial/avail.rs` `full_engine_needs_step`); timed changes of population
  parameters (`protocol` with `pop`) work (t01_05's practice uses them).
- * `option_why` does not exist anywhere yet (`grep -rn option_why crates tutorial lessons game` is empty).
- There is no JSON schema for lesson files under `tutorial/schema/` or `game/schema/` (checked: only common, unit,
  meta, glossary, figures, coverage, widgets, campaign...). The Rust serde types in `crates/bionet-lesson/src/format.rs`
  are the schema; they use `deny_unknown_fields`, so a mistyped key fails to load.
- This folder is **not a git repository**. Step S0 makes a backup copy; `verify` compares against it.
- * The Bash tool's shell is zsh: run every multi-file loop below inside `bash -c '...'` exactly as written.

### 0.3 Environment and commands (use exactly these)

- Repo: `/mnt/c/code/BioNet`. Your scratch folder: the scratchpad directory of your session; below it is called
  `$SCRATCH` (write the real absolute path in each command).
- Local python3 (3.14) crashes at random on long runs. All content edits are done by one tool,
  `tutorial/schema/tools/backlog3.py` (Appendix B), **one file per call**, wrapped in a retry loop; every write is
  atomic. If a call keeps failing on one file, run that call on dn1 instead (`ssh dn1 'cd ~/code/BioNet && python3
  tutorial/schema/tools/backlog3.py ...'`) and then copy that file back with `scp dn1:code/BioNet/<path> <path>`
  **before** the next `dn1-build` (it syncs local to dn1 with `--delete` and would wipe dn1-side edits).
- **CHECK** (after code edits; also syncs the tree to dn1):
  ```
  cd /mnt/c/code/BioNet && dn1-build check
  ```
- **TEST** (run CHECK first so dn1 has the current tree). Template; replace `<crate>` and `<filters>`:
  ```
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
  export CARGO_TARGET_DIR=~/code/targets/BioNet-test
  cargo nextest run -p <crate> <filters> --no-fail-fast 2>&1 | tail -80
  EOF
  ```
  Several filters are allowed (they are OR-ed substrings of test names).
- **JULIA** (the real grading tests; 35 minutes; only in step S9). Without the three variables the test prints
  `SKIPPED` and still passes, so the log must be grepped:
  ```
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
  export CARGO_TARGET_DIR=~/code/targets/BioNet-test
  cargo build -p bionet-codegen-julia 2>&1 | tail -2
  export BIONET_JULIA=$HOME/.juliaup/bin/julia BIONET_ENGINE_DIR=$HOME/code/BioNet/engine-julia BIONET_CODEGEN_JULIA=$CARGO_TARGET_DIR/debug/bionet-codegen-julia
  nice -n 19 cargo nextest run -p bionet-tutorial-check julia_lessons_pass --no-fail-fast --no-capture > ~/code/targets/b3-julia.log 2>&1; echo "exit $?"
  grep -n " SKIPPED" ~/code/targets/b3-julia.log || echo "no SKIPPED line"
  tail -25 ~/code/targets/b3-julia.log
  EOF
  ```
  Done means: `exit 0` **and** `no SKIPPED line`. Run it with the Bash tool's `run_in_background` and do not run
  `dn1-build` while it runs (the sync would change files under the running test).
  `julia_bosses_pass` (bionet-game-check) is not needed: no boss file changes in this plan.
- **SHOTS** (step S7) are in section 4.
- Never run `cargo clean`. Clippy uses its own target dir (step S9).

### 0.4 Backup (step S0 does it)

```
mkdir -p "$SCRATCH/b3-backup" && cd /mnt/c/code/BioNet && cp -r tutorial lessons game "$SCRATCH/b3-backup/" && rm -f "$SCRATCH/b3-backup/tutorial/nnBook2015_main.pdf"
```

---

## B. Per-option "why" feedback (do this first)

### B.1 Findings (evidence)

- Lesson card: a wrong guess shows `"Not quite. Compare your guess with the result below."` and then the step's one
  `explanation` (`crates/bionet-app/src/lesson/panel.rs`, `StepBody::Prediction` arm of `step_body`). Nothing says why
  the picked option is wrong.
- Quick check (end-of-lesson card, `crates/bionet-app/src/lesson/celebrate.rs`): wrong pick gives
  `"Not quite. Try another answer."`, after two wrong picks `"Here is the idea: {why}"` (C19 already shipped).
- Daily review (`crates/bionet-app/src/game/ui/review.rs`): same pattern with `copy::NOT_QUITE` and
  `copy::HERE_IS_WHY`. Its questions come from `crates/bionet-game-data/src/review.rs` `question_for`, which
  **shuffles the options** per day (`arrange`), so any per-option text must be shuffled the same way.
- Format: `StepBody::Prediction { prompt, answer, observe, explanation }` and
  `QuizQuestion { question, options, correct, why }` in `crates/bionet-lesson/src/format.rs`, both
  `deny_unknown_fields`. Validation in `crates/bionet-lesson/src/validate.rs` (quiz: L011; prediction: L319-L322).
  Free codes: **L015** (quiz) and **L347** (prediction).
- Writing lints: `bionet-tutorial-check` `tests/suite/lessons.rs` (`lesson_texts`, `writing_level`,
  `learner_text_rules`, rule in `src/text.rs`: a sentence ends at a word ending in `.`, `!`, `?` or `:`, mean at most
  12.5 words, none over 30); `bionet-lessons-check` `tests/suite/lessons.rs` (`lessons_writing_level`).
- Units 0 to 2 have **62 choice questions**: 18 choice prediction steps and 44 quiz questions (17 more predictions are
  numeric and have no options, so they get no `option_why`). The existing practice copies of t01_01, t01_05, t01_07
  repeat 9 of them; t01_01's practice changed two (its own lines are in Appendix A). Total lines written: 125.
- Outside units 0 to 2: 349 questions with 674 wrong options are left (course units 3-7: 218/362; practice copies:
  5/9; extra labs: 63/167; bosses: 44/96; game labs: 19/40). They go to the generated backlog file (S8).

### B.2 Design (decided)

- New optional field `option_why: Vec<String>` on `StepBody::Prediction` and on `QuizQuestion`, serde
  `default` + `skip_serializing_if = "Vec::is_empty"`. Old files load unchanged and are written back without it.
- Shape (checked at load, L015/L347): empty, or exactly one entry per option in option order, `""` for the right
  option and a non-empty line for every other option. A numeric prediction must have none.
- Writing rule for each line (checked by the checker crates, not at load): mean sentence length at most 12.5 words,
  no sentence over 30; never contains the right option's text as whole words (4+ characters, case ignored, final full
  stop dropped) nor any number of the right option (numbers glued to a letter, like `x3`, do not count); never
  starts with Right/Correct/Yes/Exactly; no "as you guessed"; no lesson ids. Units 0 to 2 must have a line for every
  wrong option of every choice question.
- Shared helpers in a new module `bionet_lesson::option_why` (used by the app, both checker crates and the game data).
- What the student sees after a wrong pick:
  - Lesson card: `"Not quite. {why}"` (the line of the picked option) instead of
    `"Not quite. Compare your guess with the result below."`; the explanation follows as today. Without a line: today's
    text.
  - Quick check: first wrong pick `"Not quite. {why} Try another answer."`; from the second wrong pick
    `"Not quite. {why} Here is the idea: {q.why}"`. Without a line: today's texts.
  - Daily review: the same two texts (game copy `NOT_QUITE_WHY` = `"Not quite. {why}"`, `TRY_ANOTHER` =
    `"Try another answer."`, existing `HERE_IS_WHY`); without a line: today's `NOT_QUITE` / `HERE_IS_WHY`. The lines are
    shuffled with the options (`arrange_why`, same seed as `arrange`).
- Scoring never changes (first answer decides, as today).

### B.3 Change table

Every row: file, OLD (exact current text), NEW. `…` is never used inside OLD; copy OLD from the file.

#### B3.1 `crates/bionet-lesson/src/lib.rs`

OLD:
```rust
pub mod metrics;
pub mod plan;
```
NEW:
```rust
pub mod metrics;
pub mod option_why;
pub mod plan;
```

#### B3.2 New file `crates/bionet-lesson/src/option_why.rs` (full content)

```rust
//! Per-option feedback (`option_why`, backlog 3): for a choice prediction or a quick-check question, one line per
//! option that names the misconception behind each wrong option. The app shows the line of the picked option after a
//! wrong pick; without it the generic "Not quite" text stays. `validate` checks the shape (L015, L347); the checker
//! crates check the writing with `reveals_answer`.
use crate::{Answer, Lesson, StepBody};

/// The line for option `k`, if there is a non-empty one.
pub fn why_for(option_why: &[String], k: usize) -> Option<&str> {
    option_why.get(k).map(|w| w.trim()).filter(|w| !w.is_empty())
}

/// True when `option_why` has one entry per option, an empty one for the right option and a non-empty one for every
/// other option.
pub fn shape_ok(option_why: &[String], n_options: usize, correct: usize) -> bool {
    option_why.len() == n_options && option_why.iter().enumerate().all(|(k, w)| (k == correct) == w.trim().is_empty())
}

/// One choice question of a lesson: a choice prediction step or a quiz question.
#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceItem<'a> {
    /// "step <id>" or "quiz #<i>".
    pub place: String,
    pub options: &'a [String],
    pub correct: usize,
    pub option_why: &'a [String],
}

/// Every choice prediction step and every quiz question of `lesson`, steps first, in file order.
pub fn choice_items(lesson: &Lesson) -> Vec<ChoiceItem<'_>> {
    let mut v = Vec::new();
    for s in &lesson.steps {
        if let StepBody::Prediction { answer: Answer::Choice { options, correct }, option_why, .. } = &s.body {
            v.push(ChoiceItem { place: format!("step {}", s.id), options, correct: *correct, option_why });
        }
    }
    for (i, q) in lesson.quiz.iter().enumerate() {
        v.push(ChoiceItem { place: format!("quiz #{i}"), options: &q.options, correct: q.correct, option_why: &q.option_why });
    }
    v
}

/// Numbers written in `s`: runs of digits with at most one inner '.', not glued to a letter or '_' ("x3", "V0" and
/// "t_ref" hold none; "e^-2" holds "2"; "0.08" is one number).
pub fn numbers(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
        } else if b[i].is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            out.push(&s[start..i]);
        } else {
            i += 1;
        }
    }
    out
}

/// True when `why` gives the right option away: it contains the right option's text as whole words (4 or more
/// characters, case ignored, a final full stop dropped) or one of the right option's numbers.
pub fn reveals_answer(why: &str, correct_option: &str) -> bool {
    let c = correct_option.trim().trim_end_matches('.').to_lowercase();
    let w = why.to_lowercase();
    if c.chars().count() >= 4 {
        let wb = w.as_bytes();
        let mut from = 0;
        while let Some(p) = w[from..].find(&c) {
            let i = from + p;
            let j = i + c.len();
            let before = i == 0 || !(wb[i - 1].is_ascii_alphanumeric() || wb[i - 1] == b'.' || wb[i - 1] == b'_');
            let after = j >= wb.len() || !wb[j].is_ascii_alphanumeric();
            if before && after {
                return true;
            }
            from = i + w[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    let nw = numbers(why);
    numbers(correct_option).iter().any(|n| nw.contains(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_reveals() {
        assert_eq!(numbers("e^-2, about 13.5 percent"), vec!["2", "13.5"]);
        assert_eq!(numbers("x3 and V0 and t_ref at 0.08 mV"), vec!["0.08"]);
        assert!(reveals_answer("It is 500 Hz.", "500 Hz"));
        assert!(!reveals_answer("50 Hz is too low.", "500 Hz"));
        assert!(!reveals_answer("80 megaohms is 0.08 mV per pA.", "8 mV"));
        assert!(reveals_answer("This one is Inhibitory, as you see.", "inhibitory"));
        assert!(!reveals_answer("Layer I is the thin top layer.", "IV"));
        assert!(!reveals_answer("It weakens.", "weak"));
        assert!(reveals_answer("Strength can only weaken.", "weaken"));
        assert!(!reveals_answer("The ring pushes r3 down.", "A small spot on x3"));
    }

    #[test]
    fn why_for_and_shape() {
        let w = vec!["a".to_string(), " ".to_string(), "c".to_string()];
        assert_eq!(why_for(&w, 0), Some("a"));
        assert_eq!(why_for(&w, 1), None);
        assert_eq!(why_for(&w, 7), None);
        assert!(shape_ok(&w, 3, 1));
        assert!(!shape_ok(&w, 3, 0));
        assert!(!shape_ok(&w[..2], 3, 1));
        assert!(!shape_ok(&["a".to_string(), "b".to_string(), "c".to_string()], 3, 1));
    }
}
```

#### B3.3 `crates/bionet-lesson/src/format.rs`

(a) OLD:
```rust
pub struct QuizQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub why: String,
}
```
NEW:
```rust
pub struct QuizQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub why: String,
    /// One line per option, aligned with `options`; the right option's entry is "". Shown after that wrong pick.
    /// Empty = the generic feedback (backlog 3; `crate::option_why`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_why: Vec<String>,
}
```
(b) OLD:
```rust
    Prediction {
        prompt: String,
        answer: Answer,
        #[serde(default)]
        observe: Vec<MetricQuery>,
        explanation: String,
    },
```
NEW:
```rust
    Prediction {
        prompt: String,
        answer: Answer,
        #[serde(default)]
        observe: Vec<MetricQuery>,
        explanation: String,
        /// Choice answers only: one line per option, aligned with `answer.options`; the right option's entry is "".
        /// Shown after that wrong pick ("Not quite. {why}"). Empty = the generic feedback (backlog 3).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        option_why: Vec<String>,
    },
```
(c) Test, append inside `mod tests` after the `fn new_fields_default() { ... }` test (anchor OLD: the line
`    fn task_and_demo_shapes() {` ; insert the new test right before `    #[test]\n    fn task_and_demo_shapes() {`):
```rust
    /// Backlog 3: `option_why` is optional (old files load and are written back without it) and strict (typos fail).
    #[test]
    fn option_why_is_optional() {
        let l = Lesson::from_json(include_str!("../../../lessons/01_lif/lesson.json")).unwrap();
        assert!(l.quiz.iter().all(|q| q.option_why.is_empty()));
        assert!(!l.steps.iter().any(|s| matches!(&s.body, StepBody::Prediction { option_why, .. } if !option_why.is_empty())));
        assert!(!serde_json::to_string(&l).unwrap().contains("option_why"));
        let b: StepBody = serde_json::from_str(r#"{"type":"prediction","prompt":"p","answer":{"kind":"choice","options":["a","b"],"correct":1},"explanation":"e","option_why":["why a",""]}"#).unwrap();
        assert!(matches!(&b, StepBody::Prediction { option_why, .. } if option_why == &vec!["why a".to_string(), String::new()]));
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"prediction","prompt":"p","answer":{"kind":"choice","options":["a","b"],"correct":1},"explanation":"e","option_whys":["x",""]}"#).is_err());
        let q: QuizQuestion = serde_json::from_str(r#"{"question":"q","options":["a","b"],"correct":0,"why":"w","option_why":["","why b"]}"#).unwrap();
        assert_eq!(q.option_why, vec![String::new(), "why b".to_string()]);
        assert!(serde_json::from_str::<QuizQuestion>(r#"{"question":"q","options":["a","b"],"correct":0,"why":"w","whys":[]}"#).is_err());
    }

```

#### B3.4 `crates/bionet-lesson/src/validate.rs`

(a) Quiz loop. OLD:
```rust
        if bad {
            e.push("L011", l, format!("quiz question #{qi} needs a question, a why, at least 2 non-empty options and a valid correct index"));
        }
```
NEW:
```rust
        if bad {
            e.push("L011", l, format!("quiz question #{qi} needs a question, a why, at least 2 non-empty options and a valid correct index"));
        }
        if !q.option_why.is_empty() && !crate::option_why::shape_ok(&q.option_why, q.options.len(), q.correct) {
            e.push("L015", l, format!("quiz question #{qi}: option_why needs one entry per option, \"\" for the right option and a line for every other option"));
        }
```
(b) OLD: `            StepBody::Prediction { prompt, answer, observe, explanation } => {`
NEW: `            StepBody::Prediction { prompt, answer, observe, explanation, option_why } => {`

(c) OLD:
```rust
                        if *correct >= options.len() {
                            e.push("L321", at, "choice answer: correct index out of range");
                        }
                    }
                }
```
NEW:
```rust
                        if *correct >= options.len() {
                            e.push("L321", at, "choice answer: correct index out of range");
                        }
                    }
                }
                match answer {
                    Answer::Choice { options, correct } if !option_why.is_empty() && !crate::option_why::shape_ok(option_why, options.len(), *correct) => {
                        e.push("L347", at, "option_why needs one entry per option, \"\" for the right option and a line for every other option")
                    }
                    Answer::Numeric { .. } if !option_why.is_empty() => e.push("L347", at, "option_why is only for choice answers"),
                    _ => {}
                }
```
(d) Test helper construction. OLD:
```rust
                        observe: vec![q(Metric::VMax)],
                        explanation: "e".into(),
                    },
```
NEW:
```rust
                        observe: vec![q(Metric::VMax)],
                        explanation: "e".into(),
                        option_why: vec![],
                    },
```
(e) The two test literals. OLD (twice, different `correct`): `correct: 1, why: "w".into() }];` and
`correct: 2, why: "w".into() }];` NEW: `correct: 1, why: "w".into(), option_why: vec![] }];` and
`correct: 2, why: "w".into(), option_why: vec![] }];`.

(f) New test, insert right before the line `    #[test]\n    fn l012_layout() {`:
```rust
    #[test]
    fn l015_l347_option_why() {
        let mut l = mini_lesson();
        l.quiz = vec![QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into()], correct: 1, why: "w".into(), option_why: vec!["why a".into(), "".into()] }];
        assert!(!has(&validate(&l), "L015"));
        l.quiz[0].option_why = vec!["why a".into(), "why b".into()];
        assert!(has(&validate(&l), "L015"));
        l.quiz[0].option_why = vec!["why a".into()];
        assert!(has(&validate(&l), "L015"));
        let mut l = mini_lesson();
        let set = |l: &mut Lesson, w: &[&str]| {
            if let StepBody::Prediction { option_why, .. } = &mut l.steps[0].body {
                *option_why = w.iter().map(|s| s.to_string()).collect();
            }
        };
        set(&mut l, &["a"]);
        assert!(has(&validate(&l), "L347"), "numeric answers take no option_why");
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into(), "y".into(), "z".into()], correct: 1 };
        }
        set(&mut l, &["why x", "", "why z"]);
        assert!(!has(&validate(&l), "L347"));
        set(&mut l, &["why x", "", ""]);
        assert!(has(&validate(&l), "L347"));
        set(&mut l, &["why x", "why y", "why z"]);
        assert!(has(&validate(&l), "L347"));
        set(&mut l, &["why x", ""]);
        assert!(has(&validate(&l), "L347"));
    }

```
(`choice_index` in the same file edits `l.steps[0]` as the prediction step, so index 0 is right. If `Lesson` is not in
scope in this test module, write `crate::Lesson`.)

#### B3.5 `crates/bionet-tutorial-check/tests/suite/lessons.rs`

(a) `lesson_texts`. OLD:
```rust
            StepBody::Prediction { prompt, explanation, .. } => t.extend([prompt.clone(), explanation.clone()]),
```
NEW:
```rust
            StepBody::Prediction { prompt, explanation, option_why, .. } => {
                t.extend([prompt.clone(), explanation.clone()]);
                t.extend(option_why.iter().filter(|w| !w.trim().is_empty()).cloned());
            }
```
(b) OLD:
```rust
    for q in &l.quiz {
        t.extend([q.question.clone(), q.why.clone()]);
    }
    t
}
```
NEW:
```rust
    for q in &l.quiz {
        t.extend([q.question.clone(), q.why.clone()]);
        t.extend(q.option_why.iter().filter(|w| !w.trim().is_empty()).cloned());
    }
    t
}
```
(c) New test, insert right before the line `#[test]\nfn copyright_lint() {`:
```rust
/// Backlog 3: per-option feedback. Every `option_why` line passes the writing rule on its own (mean at most 12.5
/// words, none over 30), never gives the right option away, never presumes the guess, and units 0 to 2 have a line for
/// every wrong option of every choice question (the rest: docs/usability/backlog-option-why.md).
#[test]
fn option_why_rules() {
    let mut p = Problems::default();
    let mut covered = 0usize;
    for a in authored() {
        let Ok(l) = a.lesson() else { continue };
        let early = ["t00_", "t01_", "t02_"].iter().any(|u| a.id.starts_with(u));
        for it in option_why::choice_items(&l) {
            if it.option_why.is_empty() {
                p.check(!early, || format!("{} {}: units 0 to 2 need option_why for every wrong option", a.id, it.place));
                continue;
            }
            covered += 1;
            for (k, w) in it.option_why.iter().enumerate() {
                if k == it.correct {
                    continue;
                }
                let lens = text::sentence_lengths(w);
                if let Some(e) = text::lint(&format!("{} {} option_why[{k}]", a.id, it.place), &lens, || w.clone()) {
                    p.push(e);
                }
                p.check(!option_why::reveals_answer(w, &it.options[it.correct]), || format!("{} {} option_why[{k}] gives the right option away: {w}", a.id, it.place));
                p.check(!text::presumes_right(w) && !text::says_as_you_guessed(w), || format!("{} {} option_why[{k}] presumes the guess: {w}", a.id, it.place));
                for r in text::lesson_id_refs(w) {
                    p.push(format!("{} {}: lesson id {r} in option_why", a.id, it.place));
                }
            }
        }
    }
    p.check(covered >= 62, || format!("units 0 to 2 have 62 choice questions with option_why; found {covered}"));
    p.finish("option_why_rules");
}

```

#### B3.6 `crates/bionet-lessons-check/tests/suite/lessons.rs`

(a) In `lessons_writing_level`, OLD:
```rust
                StepBody::Prediction { prompt, explanation, .. } => texts.extend([prompt.as_str(), explanation.as_str()]),
```
NEW:
```rust
                StepBody::Prediction { prompt, explanation, option_why, .. } => {
                    texts.extend([prompt.as_str(), explanation.as_str()]);
                    texts.extend(option_why.iter().map(String::as_str).filter(|w| !w.trim().is_empty()));
                }
```
(b) Append at the end of the file:
```rust

/// Backlog 3: `option_why` lines of the extra labs follow the course rule (at most 30 words per sentence, at most 12.5
/// on average per line, never the right option's text or numbers). No lab has lines yet; this keeps future ones honest.
#[test]
fn lab_option_why_rules() {
    fn lens(t: &str) -> Vec<usize> {
        let mut v = Vec::new();
        for para in t.split('\n') {
            let mut cur = 0usize;
            for w in para.split_whitespace() {
                cur += 1;
                if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                    v.push(cur);
                    cur = 0;
                }
            }
            if cur > 0 {
                v.push(cur);
            }
        }
        v
    }
    let mut dirs: Vec<String> = std::fs::read_dir(repo().join("lessons")).expect("lessons/").filter_map(|e| e.ok()).filter(|e| e.path().join("lesson.json").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    dirs.sort();
    let mut bad = Vec::new();
    for dir in &dirs {
        let l = lesson(dir);
        for it in option_why::choice_items(&l) {
            for (k, w) in it.option_why.iter().enumerate() {
                if k == it.correct {
                    continue;
                }
                let v = lens(w);
                let mean = v.iter().sum::<usize>() as f64 / v.len().max(1) as f64;
                if v.iter().any(|n| *n > 30) || mean > 12.5 {
                    bad.push(format!("{dir} {} option_why[{k}]: sentences {v:?}", it.place));
                }
                if option_why::reveals_answer(w, &it.options[it.correct]) {
                    bad.push(format!("{dir} {} option_why[{k}] gives the right option away", it.place));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
```

#### B3.7 `crates/bionet-game-data/src/review.rs`

(a) Struct. OLD:
```rust
    /// Shown after a right answer ("Yes! {why}").
    pub why: String,
```
NEW:
```rust
    /// Shown after a right answer ("Yes! {why}").
    pub why: String,
    /// The line of each option after a wrong pick, in the shown order (empty = none; backlog 3).
    pub option_why: Vec<String>,
```
(b) After the whole `fn arrange(...) { ... }` (OLD anchor: the line
`    (order.into_iter().map(|i| options[i].clone()).collect(), correct_new)\n}`), append:
```rust

/// `option_why` in the same seeded order that `arrange` gives the options (empty stays empty).
fn arrange_why(item: &str, day: i64, why: &[String]) -> Vec<String> {
    if why.is_empty() {
        return Vec::new();
    }
    shuffled(why.len(), seeded(item, day)).into_iter().map(|i| why[i].clone()).collect()
}
```
(c) Quiz branch. OLD:
```rust
            let (options, correct) = arrange(item, day, q.options.clone(), q.correct);
            Some(ReviewQuestion { item: item.into(), prompt: q.question.clone(), options, correct, why: q.why.clone(), lesson: Some(id.into()), page: first_page(l) })
```
NEW:
```rust
            let (options, correct) = arrange(item, day, q.options.clone(), q.correct);
            let option_why = arrange_why(item, day, &q.option_why);
            Some(ReviewQuestion { item: item.into(), prompt: q.question.clone(), options, correct, why: q.why.clone(), option_why, lesson: Some(id.into()), page: first_page(l) })
```
(d) Misconception branch. OLD:
```rust
                why: l.misconception.correct_view.clone(),
```
NEW:
```rust
                why: l.misconception.correct_view.clone(),
                option_why: Vec::new(),
```
(e) Prediction branch. OLD:
```rust
            let StepBody::Prediction { prompt, answer, explanation, .. } = &step.body else { return None };
            let (opts, correct) = match answer {
                Answer::Choice { options, correct } => (options.clone(), *correct),
```
NEW:
```rust
            let StepBody::Prediction { prompt, answer, explanation, option_why, .. } = &step.body else { return None };
            let (opts, correct, why_lines) = match answer {
                Answer::Choice { options, correct } => (options.clone(), *correct, option_why.clone()),
```
and in the same branch OLD:
```rust
                    o.extend(d.iter().map(|x| format!("{}{u}", fmt_num(*x))));
                    (o, 0)
                }
            };
            let (options, correct) = arrange(item, day, opts, correct);
            let page = step.book.as_ref().and_then(|b| b.pages.first().copied()).or_else(|| first_page(l));
            Some(ReviewQuestion { item: item.into(), prompt: prompt.clone(), options, correct, why: explanation.clone(), lesson: Some(id.into()), page })
```
NEW:
```rust
                    o.extend(d.iter().map(|x| format!("{}{u}", fmt_num(*x))));
                    (o, 0, Vec::new())
                }
            };
            let (options, correct) = arrange(item, day, opts, correct);
            let option_why = arrange_why(item, day, &why_lines);
            let page = step.book.as_ref().and_then(|b| b.pages.first().copied()).or_else(|| first_page(l));
            Some(ReviewQuestion { item: item.into(), prompt: prompt.clone(), options, correct, why: explanation.clone(), option_why, lesson: Some(id.into()), page })
```
(f) Slip and estimate branches: in each `Some(ReviewQuestion { ... })` literal insert `option_why: Vec::new(), ` right
after `why: g.correction.clone(), ` (slip) and after `why: g.explain.clone(), ` (estimate).
(g) Test, append inside `mod tests` (after `fn questions_from_fixture_lessons() { ... }`):
```rust
    /// Backlog 3: per-option lines are shuffled with their options, every day.
    #[test]
    fn option_why_follows_the_shuffle() {
        let mut lessons = crate::level::fixture_lessons();
        {
            let q0 = &mut lessons[0].quiz[0];
            let c = q0.correct;
            let w: Vec<String> = q0.options.iter().enumerate().map(|(k, o)| if k == c { String::new() } else { format!("why {o}") }).collect();
            q0.option_why = w;
        }
        let of = |id: &str| lessons.iter().find(|l| l.id == id);
        let data = GameData::default();
        for day in 0..20 {
            let q = question_for("quiz:bionet.lesson.00_basics:0", &of, &data, day).unwrap();
            assert_eq!(q.option_why.len(), q.options.len());
            for (k, o) in q.options.iter().enumerate() {
                if k == q.correct {
                    assert!(q.option_why[k].is_empty());
                } else {
                    assert_eq!(q.option_why[k], format!("why {o}"));
                }
            }
        }
        assert!(question_for("myth:bionet.lesson.03_noise", &of, &data, 5).unwrap().option_why.is_empty());
    }
```

#### B3.8 `crates/bionet-app/src/lesson/panel.rs` (lesson card)

(a) OLD: `        StepBody::Prediction { prompt, answer, explanation, observe } => {`
NEW: `        StepBody::Prediction { prompt, answer, explanation, observe, option_why } => {`
(b) OLD:
```rust
                        } else {
                            widgets::callout(ui, Status::Info, "Not quite. Compare your guess with the result below.");
                        }
```
NEW:
```rust
                        } else {
                            // backlog 3: the misconception behind the picked option, when the lesson has one
                            let why = match given {
                                LearnerAnswer::Choice(k) => bionet_lesson::option_why::why_for(option_why, *k),
                                _ => None,
                            };
                            match why {
                                Some(w) => widgets::callout(ui, Status::Info, &format!("Not quite. {w}")),
                                None => widgets::callout(ui, Status::Info, "Not quite. Compare your guess with the result below."),
                            }
                        }
```

#### B3.9 `crates/bionet-app/src/lesson/celebrate.rs` (quick check)

(a) OLD:
```rust
                                        c.quiz_wrong += 1;
                                        c.quiz_feedback = Some((false, if c.quiz_wrong >= 2 { format!("Here is the idea: {}", q.why) } else { "Not quite. Try another answer.".to_string() }));
```
NEW:
```rust
                                        c.quiz_wrong += 1;
                                        c.quiz_feedback = Some((false, quiz_wrong_text(q, k, c.quiz_wrong)));
```
(b) Add this function right before `const CARD_W: f32 = 440.0;`:
```rust
/// Feedback after a wrong quick-check pick: the misconception behind option `k` when the lesson has one (backlog 3),
/// and from the second wrong try the idea of the right answer (C19).
pub fn quiz_wrong_text(q: &bionet_lesson::QuizQuestion, k: usize, wrong: u32) -> String {
    match (bionet_lesson::option_why::why_for(&q.option_why, k), wrong >= 2) {
        (Some(w), true) => format!("Not quite. {w} Here is the idea: {}", q.why),
        (Some(w), false) => format!("Not quite. {w} Try another answer."),
        (None, true) => format!("Here is the idea: {}", q.why),
        (None, false) => "Not quite. Try another answer.".to_string(),
    }
}

```
(c) Test: item C adds one test to this file (C3.6) that also covers `quiz_wrong_text`.

#### B3.10 `crates/bionet-app/src/game/copy.rs`

(a) OLD: `pub const HERE_IS_WHY: &str = "Here is the idea: {why}";`
NEW:
```rust
pub const HERE_IS_WHY: &str = "Here is the idea: {why}";
pub const NOT_QUITE_WHY: &str = "Not quite. {why}";
pub const TRY_ANOTHER: &str = "Try another answer.";
```
(b) In `pub const UI: &[&str] = &[ ... ];` OLD (last row):
```rust
    LESSON_K, LESSON_STRIP, HERE_IS_WHY, MAP_LEGEND, MG_PREFIX, DAILY_EXPERIMENT_ONLY, FIG_MATCHED, FIG_VIEWED, XP_TIP, RANK_TIP,
];
```
NEW:
```rust
    LESSON_K, LESSON_STRIP, HERE_IS_WHY, MAP_LEGEND, MG_PREFIX, DAILY_EXPERIMENT_ONLY, FIG_MATCHED, FIG_VIEWED, XP_TIP, RANK_TIP,
    NOT_QUITE_WHY, TRY_ANOTHER, CELEBRATE_LAB,
];
```
(In step S4 write the new row as `    NOT_QUITE_WHY, TRY_ANOTHER,`; step S6 adds the constant `CELEBRATE_LAB` (C3.8) and
appends `CELEBRATE_LAB,` to that row.)

#### B3.11 `crates/bionet-app/src/game/ui/review.rs` (daily review)

(a) OLD:
```rust
            Some((_, false)) if s.wrong >= 2 => widgets::callout(ui, Status::Info, &copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)])),
            Some((_, false)) => widgets::callout(ui, Status::Info, copy::NOT_QUITE),
```
NEW:
```rust
            Some((k, false)) => widgets::callout(ui, Status::Info, &wrong_text(&q, k, s.wrong)),
```
(b) Append at the end of the file (after the closing `}` of `review_modal`):
```rust

/// Feedback after a wrong pick: the misconception behind the picked option when the lesson has one (backlog 3), and
/// from the second wrong try the idea of the right answer (C19). Scoring is unchanged (first answer).
pub fn wrong_text(q: &crate::game::review::ReviewQuestion, k: usize, wrong: u32) -> String {
    let why = q.option_why.get(k).map(|w| w.trim()).filter(|w| !w.is_empty());
    match (why, wrong >= 2) {
        (Some(w), true) => format!("{} {}", copy::fill(copy::NOT_QUITE_WHY, &[("why", w)]), copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)])),
        (Some(w), false) => format!("{} {}", copy::fill(copy::NOT_QUITE_WHY, &[("why", w)]), copy::TRY_ANOTHER),
        (None, true) => copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)]),
        (None, false) => copy::NOT_QUITE.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_text_names_the_misconception() {
        let q = crate::game::review::ReviewQuestion {
            item: "quiz:x:0".into(),
            prompt: "p".into(),
            options: vec!["a".into(), "b".into(), "c".into()],
            correct: 1,
            why: "the idea".into(),
            option_why: vec!["why a".into(), String::new(), String::new()],
            lesson: None,
            page: None,
        };
        assert_eq!(wrong_text(&q, 0, 1), "Not quite. why a Try another answer.");
        assert_eq!(wrong_text(&q, 0, 2), "Not quite. why a Here is the idea: the idea");
        assert_eq!(wrong_text(&q, 2, 1), copy::NOT_QUITE);
        assert_eq!(wrong_text(&q, 2, 2), "Here is the idea: the idea");
    }
}
```
(If `copy::fill` returns `String` and takes `&[(&str, &str)]`, this compiles as written; it is used that way in the
OLD lines above.)

#### B3.12 `crates/bionet-app/src/shot.rs` (screenshot scene for the lesson card)

(a) OLD: `pub const SHOTS: [&str; 30] = [` NEW: `pub const SHOTS: [&str; 31] = [`, and in the same array OLD
`"ws_lab_1180", "ws_research_1180", "titlebar_1180", "titlebar_system", "engine_builtin",` NEW
`"ws_lab_1180", "ws_research_1180", "titlebar_1180", "titlebar_system", "engine_builtin", "lesson_why",`
(b) OLD: `    let ref_scene = matches!(name, "lesson" | "hud" | "experiment" | "celebration" | "lesson_picker");`
NEW: `    let ref_scene = matches!(name, "lesson" | "hud" | "experiment" | "celebration" | "lesson_picker" | "lesson_why");`
(c) OLD: `        "lesson_picker" => h.app.dock_tab = crate::sidedock::DockTab::Lesson,`
NEW:
```rust
        "lesson_picker" => h.app.dock_tab = crate::sidedock::DockTab::Lesson,
        "lesson_why" => {
            // backlog 3: a wrong guess in the welcome lesson shows the line of the picked option
            crate::tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
            let i = h.app.lesson.as_ref().ok_or("t00_01_welcome did not start")?.lesson.steps.iter().position(|s| s.id == "predict_reading").ok_or("no predict_reading step")?;
            h.app.debug_mark_done_until(i);
            h.app.lesson_goto(i);
            h.app.apply_lesson_event(crate::lesson::LessonEvent::Choose(2));
            h.app.apply_lesson_event(crate::lesson::LessonEvent::LockGuess);
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
```
(d) In `expected_texts`, OLD: `        "lesson_picker" => &["Extra labs", "EXTRA LAB", "Start"],`
NEW (the C pins are added in C3.10; for now):
```rust
        "lesson_picker" => &["Extra labs", "EXTRA LAB", "Start"],
        "lesson_why" => &["Not quite. There are no videos here."],
```

#### B3.13 `crates/bionet-app/src/tutorial/shots.rs` (headless test)

Append inside `pub(crate) mod tests` (before its last `}`):
```rust
    /// Backlog 3: a wrong guess shows the line of the picked option on the lesson card.
    #[test]
    fn wrong_guess_shows_its_why() {
        let mut h = Headless::with_ref();
        h.frames(5);
        tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        let i = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "predict_reading").unwrap();
        h.app.debug_mark_done_until(i);
        h.app.lesson_goto(i);
        h.app.apply_lesson_event(crate::lesson::LessonEvent::Choose(2));
        h.app.apply_lesson_event(crate::lesson::LessonEvent::LockGuess);
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(6);
        let why = match &h.app.lesson.as_ref().unwrap().lesson.steps[i].body {
            bionet_lesson::StepBody::Prediction { option_why, .. } => option_why[2].clone(),
            _ => unreachable!(),
        };
        assert!(!why.is_empty());
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("Not quite.") && t.contains(why.as_str())), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("Compare your guess with the result below")), "{texts:?}");
    }
```

### B.4 Content: the 125 lines (data, never hand-edited into JSON)

- Appendix A is the complete data file `tutorial/schema/tools/backlog3_option_why.json`: 64 entries (62 lesson.json
  questions of units 0 to 2 plus 2 changed questions of t01_01's practice.json). Each entry: `file`, `kind`
  (`step`/`quiz`), `step` or `quiz` (index), `options` (count), `correct`, `option_texts` (the option texts at planning
  time), `option_why` (aligned, `""` at `correct`).
- The tool copies a lesson.json line into a practice.json automatically when the practice question has identical
  options and answer (t01_05: 4 questions, t01_07: 3, t01_01: quiz 0).
- All 125 lines were checked while planning with a replica of the Rust rules: max sentence 16 words, mean 9.0,
  no line reveals its right option, no book references.
- If `backlog3.py whys` prints `WORDING CHANGED` for an item (backlog-2 reworded an option), read the new option text
  and the line: if the line still names the misconception of that option, continue; if not, edit only that line in
  `backlog3_option_why.json` (same rules) and note it in Executor notes. Never edit `options`/`correct`.
- For readers of this plan, the lines per question (index: line; `*` = right option, no line):

| File / question | Lines (option index: text) |
|---|---|
| t00_01 `predict_reading` | 0: Reading matters, but here each short reading comes with a live experiment. You learn most by testing your own guess. · 1*: - · 2: There are no videos here. You build and run small models yourself, so you see each idea happen. |
| t00_01 `predict_firing` | 0: Four spikes a second would mean a long wait between spikes. A steady 300 pA push charges the cell much faster than that. · 2: That would leave only 2.5 ms per spike. Each cell needs time to charge up again after every spike. |
| t00_01 quiz 0 | 1: A prediction is made before you know the result. It can be wrong, and that is useful. · 2: A guess is not a grade. It tells you what to watch for when you run. |
| t00_01 quiz 1 | 1: Voltage is drawn as a line in the trace plot. A raster only marks when spikes happen. · 2: Synapses are the links between cells, and a raster does not draw them. It only marks spike times. |
| t00_01 quiz 2 | 0: A steady push keeps adding charge. So the voltage cannot stay at rest. · 2: It would, without a limit. But at the threshold the cell fires and its voltage drops back. |
| (all other questions) | see Appendix A; same format |

### B.5 Tests (concrete inputs and expected outputs)

| Id | Test | Input | Expected |
|---|---|---|---|
| T-B1 | `bionet-lesson` `format::tests::option_why_is_optional` | lessons/01_lif (old file); JSON snippets | loads with empty lines, serializes without the key; `option_whys`/`whys` typos fail |
| T-B2 | `bionet-lesson` `validate::tests::l015_l347_option_why` | mini lesson with good and bad shapes | L015/L347 exactly for the bad shapes and for a numeric answer |
| T-B3 | `bionet-lesson` `option_why::tests::*` | strings in the test | as asserted (e.g. `"0.08 mV"` does not reveal `"8 mV"`) |
| T-B4 | `bionet-tutorial-check` `option_why_rules` | every authored lesson | 0 problems; `covered >= 62` |
| T-B5 | `bionet-tutorial-check` `writing_level`, `learner_text_rules`, `copyright_lint`, `lessons_parse_and_validate`, `r0_lessons_pass_on_ref`, `tutorial_pinned_values` | all lessons | pass (lines are now part of the texts) |
| T-B6 | `bionet-lessons-check` `lessons_writing_level`, `lab_option_why_rules` | lessons/* | pass |
| T-B7 | `bionet-game-data` `review::tests::option_why_follows_the_shuffle` | fixture 00_basics quiz 0, days 0..20 | each line stays with its option; right option's line empty; myth items have none |
| T-B8 | `bionet-app` `game::ui::review::tests::wrong_text_names_the_misconception` | hand-made question | the four strings in the test |
| T-B9 | `bionet-app` `tutorial::shots::tests::wrong_guess_shows_its_why` | t00_01, predict_reading, pick option 2 | a callout with "Not quite." and the option-2 line; no "Compare your guess" |
| T-B10 | `bionet-app` `shot::tests::all_scenes` (and `glyph::scenes_text_covered`) | scene `lesson_why` | text "Not quite. There are no videos here." present |
| T-B11 | JULIA `julia_lessons_pass` | every course lesson on Julia | pass, no SKIPPED (data of units 0-2 changed; grading did not) |

### B.6 Risks

- A future option rewording can make a line wrong without failing a test: the tool warns (`WORDING CHANGED`), the
  lints catch only reveals and length. Accepted.
- `reveals_answer` only sees literal text and numbers; a line could still hint at the answer in other words. The
  lines in Appendix A were written to name the misconception, not the answer.

---

## A. Practice versions for more lessons

### A.1 How the existing mechanism works (evidence)

- `tutorial/<unit>/<lesson>/practice.json` = `{"about": "...", "lesson": <a full lesson>, "pins": [...]}`. It is embedded
  by `crates/bionet-app/build.rs` and loaded into `TutorialData.practice` (short id -> text,
  `crates/bionet-app/src/tutorial/data.rs`).
- `TutorialState` gates every lesson with `avail::with_practice(avail::gate(f, &env), practice, f, &env)`
  (`tutorial/mod.rs`). `with_practice` (`tutorial/avail.rs`) swaps in the practice lesson only when the full engine is
  not running, the authored lesson needs Julia, and the practice lesson has the same id, `engine` any, only catalog
  components and no full-engine needs; it sets `Gated.practice = true`.
- The practice lesson is a separate lesson: its own network, conditions, tolerances and numeric answers are allowed
  (t01_01's practice changes the currents, all conditions and the answer texts). The Julia lesson.json is untouched,
  so Julia grading and meta.json pins stay exactly as they are.
- The reader shows `avail::PRACTICE_CALLOUT` for any practice lesson (`tutorial/reader/view.rs`); it claims "uses a
  simpler model neuron (leaky integrate-and-fire)", which is wrong for a lesson whose difference is something else.
  The **lesson card shows nothing**. There is no per-lesson "what differs" text.
- Tests: `tutorial::practice::tests::practice_variants_play_on_ref` (every practice.json: gated in place of the Julia
  lesson only without Julia, same step ids, builtin components only, the reference learner passes every graded step on
  bionet-ref, measured values match `pins`), `first_content_lesson_is_playable_without_julia`.

### A.2 Which lessons could run on the built-in engine (all 60 reading-mode lessons)

Columns: components outside the 4 builtins (`b.` = bionet., `k.` = book.); graded steps that touch them / all graded
steps; records synapse weights (needs the full engine); per-step features. Verdict follows the table.

| Lesson | Non-builtin components | Blocked graded steps | Weights | Features |
|---|---|---|---|---|
| t02_03_rc_discharge | k.rc_circuit | 5/5 |  |  |
| **t02_04_rc_battery** | k.rc_circuit | 2/5 |  |  |
| t02_08_euler_methods | k.lif_analytic, k.lif_norm_euler, k.lif_norm_exact | 4/4 |  | dt_ms |
| **t02_09_units_limits** | b.izhikevich | 2/5 |  |  |
| t02_10_izhikevich_model | b.single_spike, k.izhikevich2007, k.stim_step | 6/6 |  |  |
| t02_11_izh_program_stepsize | b.single_spike, k.izhikevich2007, k.izhikevich2007_gs, k.stim_step | 3/3 |  | dt_ms |
| **t02_12_poisson_trains** | k.poisson_inhom, k.poisson_ref | 2/4 |  |  |
| t03_03_alpha_conductance | b.single_spike, k.alpha_cond, k.dual_exp_cond, k.exp_cond_gen, k.lif_cond | 4/4 |  |  |
| t03_05_temporal_summation | b.single_spike, k.alpha_cond, k.exp_cond_gen, k.lif_cond, k.poisson_ref | 5/5 |  |  |
| t03_06_conductance_traces | k.alpha_direct, k.exp_cond_gen, k.exp_trace_euler, k.lif_cond | 2/2 |  | dt_ms |
| t03_08_rs_with_synapses | b.single_spike, k.alpha_direct, k.izh2007_cond, k.stim_sine | 3/3 |  |  |
| t03_09_stable_integration | b.single_spike, k.alpha_cond_inh, k.alpha_direct, k.izh2007_cond, k.izh2007_cond_si, k.stim_sine | 4/4 |  |  |
| **t03_10_hebb_ltp** | - | 0/3 | yes |  |
| t03_11_plasticity_types | b.burst_input, k.lif_cond, k.stp_tm | 2/4 | yes |  |
| t03_12_stdp_rule | b.single_spike, k.exp_cond_gen, k.lif_cond, k.stdp_mult_alpha | 2/2 | yes | sweep |
| t03_13_stdp_implementation | b.regular_input, k.exp_cond_gen, k.lif_cond, k.stdp_mult_alpha, k.stdp_mult_direct | 2/2 | yes |  |
| t03_14_stdp_many_inputs | - | 0/2 | yes |  |
| t03_15_nmda_plasticity | b.cable_hh, b.regular_input, b.single_spike, k.alpha_cond, k.alpha_cond_inh_site, k.alpha_cond_site, k.lif_cond, k.ltp_early_late, k.nmda_cond | 5/6 | yes | dt_ms |
| t03_16_quantal_release | b.lif_curr, b.perfect_if, b.regular_input, k.quantal_syn | 3/3 |  |  |
| t03_17_efficacy_sites | b.perfect_if, b.regular_input, k.quantal_syn | 2/2 |  |  |
| t04_01 .. t04_08 (8 lessons) | b.hh (all), k.nernst, k.hh_book, k.hh_vclamp, k.stim_* | all but 2 of t04_07's 6 | | sweep in 03/05/07 |
| t05_01 .. t05_13 (13 lessons) | b.cable_passive or b.cable_hh | all | | dt_ms in 7 |
| t06_01 .. t06_10 (10 lessons) | b.cable_passive or b.cable_hh | all | | dt_ms in 03 |
| t07_01 .. t07_09 (9 lessons) | k.linear_osc, k.damped_spring, k.vanderpol, k.fhn, k.lorenz, k.lotka_volterra, k.izhikevich2007 | all | | sweep in 08 |

Verdict (small change = the lesson's main idea still runs on the 4 builtins, no prediction is lost):

- **Chosen (4):**
  - **t02_04_rc_battery**: only the last pair (predict_above, start_above) uses the RC circuit; a LIF cell with its
    threshold out of reach (20 mV) is an exact RC circuit (ExactLinear). It cannot start at 2E, so it starts at rest
    (-65 mV) and a negative current pulls it to -75 mV: still "start above the target, cover 63 percent of the gap per
    tau". Exact values: v(3.6 ms) = -75 + 10 e^-1 = -71.321 mV, v(18 ms) = -74.933 mV.
  - **t02_09_units_limits**: the first half (tau = 56 ms, settle at -30 mV) is already a LIF cell. The Izhikevich teaser
    (3 cells) becomes: the prediction keeps its question without a run; the teaser checkpoint runs the LIF cell with its
    threshold at -50 mV and shows its clock-like firing (7 equal gaps in 300 ms: first spike 31.3 ms, period 40.8 ms;
    the limit the lesson is about).
  - **t02_12_poisson_trains**: the main train (20 x 25 Hz, CV about 1) is `bionet.poisson`; the dead-time and
    changing-rate checkpoints become narratives with the full engine's results.
  - **t03_10_hebb_ltp**: all builtins; only the lesson-wide weight probes make it Julia-only. Drop the probes; the step
    that plots the weights becomes a narrative; the LTP voltage check, both predictions and the runaway manipulation
    (projection knob set before the run: allowed) still run.
- **Not chosen, with reason:** t02_03 (its main control is the initial voltage V0, the LIF always starts at rest);
  t02_08 (the lesson compares integration methods; the builtin has one exact method); t02_10/t02_11/t03_08/t03_09
  (Izhikevich and alpha currents are the subject); t03_03/t03_05/t03_06 (alpha and conductance-LIF shapes are the
  subject; a rebuild with exp_cond is a new lesson, not a small change); t03_11/t03_12/t03_13/t03_15 (short-term
  plasticity, pair-sweep STDP rules, NMDA: not builtin, and weights are graded); t03_14 (builtins only, but 300 s of
  simulated time with 2,400 inputs is far too slow on the built-in engine, and the weights are graded); t03_16/t03_17
  (quantal synapses); all of units 4 to 7 (Hodgkin-Huxley, cables, phase-plane systems).

### A.3 Design (decided)

- New top-level key in every practice.json: `"note"`: one line that starts with `"What differs: "`, at most 30
  words per sentence and at most 12.5 words per sentence on average. All 7 practice files get one (texts in
  Appendix B, `NOTES`).
- `Gated` gets `practice_note: Option<String>`, filled by `with_practice` from the file.
- Lesson card (`panel.rs` `active`): right under the lesson title an Info callout
  `"Practice version. " + note`, e.g. **"Practice version. What differs: the trains with a dead time or a changing rate
  are described, not run. The built-in engine has only the plain random source."**
- Reader: `"Practice version. BioNet's full engine is not running, so this lesson runs a simpler copy on the built-in
  engine. " + note`; without a note, today's `PRACTICE_CALLOUT`.
- The 4 new practice.json files are generated by `backlog3.py practice <id>` from the current lesson.json (so they
  inherit the backlog-2 wording and the B lines); every change is in Appendix B (`p_t02_04`, `p_t02_09`, `p_t02_12`,
  `p_t03_10`). Same step ids, same step order, every prediction stays a prediction with the same options and answer
  index (t02_04's numeric `predict_above` gets its own value, -71.32 mV, tol 0.3, because its network differs; that is
  the practice file's own answer, as in t01_01's practice).
- Pins: generated from the test's printed measurements by `backlog3.py pins LOG` (tol 0.001), as for the existing files.
- The test that checks practice files no longer stops at the first file without pins; it lists every problem at once.

### A.4 Change table

#### A4.1 `crates/bionet-app/src/tutorial/avail.rs`

(a) OLD:
```rust
    /// The playable lesson is the practice version (`practice.json`) of a full-engine lesson (P1-3).
    pub practice: bool,
}
```
NEW:
```rust
    /// The playable lesson is the practice version (`practice.json`) of a full-engine lesson (P1-3).
    pub practice: bool,
    /// The practice file's `note` (what differs from the full lesson), for the lesson card and the reader (backlog 3).
    pub practice_note: Option<String>,
}
```
(b) OLD: `    let mut g = Gated { lesson: None, hidden: Vec::new(), total_steps: 0, julia: false, error: None, unmet: Vec::new(), practice: false };`
NEW: `    let mut g = Gated { lesson: None, hidden: Vec::new(), total_steps: 0, julia: false, error: None, unmet: Vec::new(), practice: false, practice_note: None };`
(c) OLD:
```rust
/// Reader callout of a practice version (P1-3).
pub const PRACTICE_CALLOUT: &str = "Practice version. BioNet's full engine is not running, so this lesson uses a simpler model neuron (leaky integrate-and-fire) on the built-in engine. The idea is the same; only the full model draws the complete spike shape shown in the figures.";
```
NEW (the const stays as it is; add after it):
```rust
/// Reader callout of a practice version (P1-3).
pub const PRACTICE_CALLOUT: &str = "Practice version. BioNet's full engine is not running, so this lesson uses a simpler model neuron (leaky integrate-and-fire) on the built-in engine. The idea is the same; only the full model draws the complete spike shape shown in the figures.";

/// Lead of the reader callout of a practice version that has a `note` (backlog 3).
pub const PRACTICE_NOTE_LEAD: &str = "Practice version. BioNet's full engine is not running, so this lesson runs a simpler copy on the built-in engine.";

/// Prefix of the practice note on the lesson card (backlog 3).
pub const PRACTICE_CARD_PREFIX: &str = "Practice version. ";

/// The `note` of a `practice.json`: one line on what the practice version does differently (backlog 3).
pub fn practice_note_of(practice: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(practice).ok()?;
    v.get("note")?.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

/// Reader callout of a practice version: the lead and the file's note, or `PRACTICE_CALLOUT` without a note.
pub fn practice_callout(note: Option<&str>) -> String {
    match note {
        Some(n) => format!("{PRACTICE_NOTE_LEAD} {n}"),
        None => PRACTICE_CALLOUT.to_string(),
    }
}
```
(Match the OLD of the const by its first line `/// Reader callout of a practice version (P1-3).` plus the
`pub const PRACTICE_CALLOUT` line as it is now; if backlog plans changed its text, keep their text.)
(d) OLD:
```rust
        Some(l) if same_id && !g.julia && l.engine == Engine::Any && full_engine_needs(l).is_empty() => {
            g.practice = true;
            g
        }
```
NEW:
```rust
        Some(l) if same_id && !g.julia && l.engine == Engine::Any && full_engine_needs(l).is_empty() => {
            g.practice = true;
            g.practice_note = practice_note_of(src);
            g
        }
```
(e) Test, append inside `mod tests` (before its last `}`):
```rust
    #[test]
    fn practice_note_is_read() {
        assert_eq!(practice_note_of(r#"{"note": " What differs: x. ", "lesson": {}}"#).as_deref(), Some("What differs: x."));
        assert_eq!(practice_note_of(r#"{"lesson": {}}"#), None);
        assert!(practice_callout(Some("What differs: x.")).starts_with("Practice version. BioNet's full engine is not running"));
        assert_eq!(practice_callout(None), PRACTICE_CALLOUT);
    }
```

#### A4.2 `crates/bionet-app/src/tutorial/reader/view.rs`

OLD:
```rust
        Availability::Available if st.gated.get(&short).is_some_and(|g| g.practice) => widgets::callout(ui, Status::Info, crate::tutorial::avail::PRACTICE_CALLOUT),
```
NEW:
```rust
        Availability::Available if st.gated.get(&short).is_some_and(|g| g.practice) => widgets::callout(ui, Status::Info, &crate::tutorial::avail::practice_callout(st.gated.get(&short).and_then(|g| g.practice_note.as_deref()))),
```

#### A4.3 `crates/bionet-app/src/tutorial/mod.rs`

OLD:
```rust
pub fn running_tutorial(app: &BioNetApp) -> Option<String> {
    let run = app.lesson.as_ref()?;
    run.lesson.id.strip_prefix("bionet.tutorial.").map(String::from)
}
```
NEW:
```rust
pub fn running_tutorial(app: &BioNetApp) -> Option<String> {
    let run = app.lesson.as_ref()?;
    run.lesson.id.strip_prefix("bionet.tutorial.").map(String::from)
}

/// The `note` of the practice version the running lesson plays, if it plays one (backlog 3).
pub fn practice_note(app: &BioNetApp) -> Option<String> {
    let id = running_tutorial(app)?;
    app.tutorial.gated.get(&id).filter(|g| g.practice).and_then(|g| g.practice_note.clone())
}
```

#### A4.4 `crates/bionet-app/src/lesson/panel.rs`

(a) In `pub struct LessonUiCtx<'a>`, OLD:
```rust
    /// Game level strip (None = not a campaign level or the game layer is off).
    pub game: Option<&'a crate::game::ui::strip::GameStripCtx>,
}
```
NEW:
```rust
    /// Game level strip (None = not a campaign level or the game layer is off).
    pub game: Option<&'a crate::game::ui::strip::GameStripCtx>,
    /// What the running practice version does differently (None = not a practice version; backlog 3).
    pub practice_note: Option<&'a str>,
}
```
(b) In `fn active`, OLD: `    ui.label(theme::b(&l.title).size(20.0));`
NEW:
```rust
    ui.label(theme::b(&l.title).size(20.0));
    if let Some(n) = cx.practice_note {
        widgets::callout(ui, Status::Info, &format!("{}{n}", crate::tutorial::avail::PRACTICE_CARD_PREFIX));
    }
```

#### A4.5 `crates/bionet-app/src/app.rs`

(a) OLD: `        let is_mock = self.engine_name.as_deref() == Some("mock");`
NEW:
```rust
        let is_mock = self.engine_name.as_deref() == Some("mock");
        let practice_note = crate::tutorial::practice_note(self);
```
(b) In the `LessonUiCtx { ... }` literal, OLD:
```rust
                    game: game_strip.as_ref(),
                    engine_is_mock: is_mock,
```
NEW:
```rust
                    game: game_strip.as_ref(),
                    engine_is_mock: is_mock,
                    practice_note: practice_note.as_deref(),
```

#### A4.6 `crates/bionet-app/src/tutorial/practice.rs` (tests)

(a) OLD:
```rust
        let ids: Vec<String> = app.tutorial.data.practice.keys().cloned().collect();
        assert!(ids.contains(&"t01_01_computing_element".to_string()), "{ids:?}");
```
NEW:
```rust
        let ids: Vec<String> = app.tutorial.data.practice.keys().cloned().collect();
        for want in ["t01_01_computing_element", "t01_05_columns_maps", "t01_07_learning_memory", "t02_04_rc_battery", "t02_09_units_limits", "t02_12_poisson_trains", "t03_10_hebb_ltp"] {
            assert!(ids.contains(&want.to_string()), "{want} has no practice.json: {ids:?}");
        }
```
(b) OLD:
```rust
            let src = app.tutorial.data.practice[&id].clone();
```
NEW:
```rust
            let src = app.tutorial.data.practice[&id].clone();
            // backlog 3: every practice file says what differs, in one short line
            match crate::tutorial::avail::practice_note_of(&src) {
                None => problems.push(format!("{id}: practice.json has no \"note\" (what differs)")),
                Some(n) => {
                    if !n.starts_with("What differs: ") {
                        problems.push(format!("{id}: the note must start with \"What differs: \""));
                    }
                    let lens = sentence_lens(&n);
                    let mean = lens.iter().sum::<usize>() as f64 / lens.len().max(1) as f64;
                    if lens.iter().any(|w| *w > 30) || mean > 12.5 {
                        problems.push(format!("{id}: note sentences {lens:?} (at most 30 words, mean at most 12.5)"));
                    }
                }
            }
```
(c) OLD:
```rust
            assert!(g.practice, "{id}: practice version not used: {:?}", g.error);
```
NEW:
```rust
            assert!(g.practice, "{id}: practice version not used: {:?}", g.error);
            assert_eq!(g.practice_note, crate::tutorial::avail::practice_note_of(&src), "{id}");
```
(d) OLD:
```rust
            let want = pins(&src).unwrap();
            assert!(!want.is_empty(), "{id}: practice.json has no pins (values above)");
```
NEW:
```rust
            let want = pins(&src).unwrap();
            if want.is_empty() {
                problems.push(format!("{id}: practice.json has no pins (values above)"));
            }
```
(e) Add this helper inside `mod tests`, right after the line `    use bionet_lesson::{Answer, Engine, Outcome, StepBody};`:
```rust

    /// Words per sentence (the writing rule of bionet-tutorial-check: a sentence ends at . ! ? or :).
    fn sentence_lens(t: &str) -> Vec<usize> {
        let mut v = Vec::new();
        let mut cur = 0usize;
        for w in t.split_whitespace() {
            cur += 1;
            if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                v.push(cur);
                cur = 0;
            }
        }
        if cur > 0 {
            v.push(cur);
        }
        v
    }
```
(f) In `first_content_lesson_is_playable_without_julia`, OLD:
```rust
        for id in ["t01_02_synapse_dale", "t01_03_speed_limits"] {
            assert_eq!(crate::tutorial::lesson_availability(&h.app, id), Availability::Available, "{id}");
        }
```
NEW:
```rust
        for id in ["t01_02_synapse_dale", "t01_03_speed_limits", "t02_04_rc_battery", "t02_09_units_limits", "t02_12_poisson_trains", "t03_10_hebb_ltp"] {
            assert_eq!(crate::tutorial::lesson_availability(&h.app, id), Availability::Available, "{id}");
        }
```
and at the end of that test, before its closing `}`, add:
```rust
        // backlog 3: the lesson card of a practice version says what differs
        h.app.leave_lesson();
        crate::tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(4);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.starts_with("Practice version. What differs: ")), "{texts:?}");
```

#### A4.7 `crates/bionet-app/src/tutorial/shots.rs`

(a) Scene list. OLD: `pub const SCENES: [&str; 12] = [` NEW: `pub const SCENES: [&str; 13] = [`, and OLD
`    "tut_rail",\n];` NEW `    "tut_rail",\n    "tut_practice",\n];`
(b) Expected texts. OLD: `        "tut_rail" => &["Reference"],` NEW:
```rust
        "tut_rail" => &["Reference"],
        "tut_practice" => &["Practice version. What differs: "],
```
(c) Scene. OLD:
```rust
        "tut_rail" => {
            h.set_width(1000.0);
            tutorial::debug_open_tutorial(&mut h.app);
        }
```
NEW:
```rust
        "tut_rail" => {
            h.set_width(1000.0);
            tutorial::debug_open_tutorial(&mut h.app);
        }
        "tut_practice" => {
            tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
            if h.app.lesson.is_none() {
                return Err("t02_12_poisson_trains did not start on the built-in engine".into());
            }
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
```
(d) In `lesson_card_text_stays_inside_the_dock`, OLD:
```rust
            for which in ["lab", "welcome"] {
```
NEW: `            for which in ["lab", "welcome", "practice"] {`; and OLD:
```rust
                if which == "lab" {
                    h.app.start_lesson(0).unwrap();
                } else {
                    tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
                }
```
NEW:
```rust
                if which == "lab" {
                    h.app.start_lesson(0).unwrap();
                } else if which == "practice" {
                    tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
                } else {
                    tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
                }
```

#### A4.8 Data (generated, never hand-written)

- `tutorial/u01_brain_as_computer/t01_01_computing_element/practice.json`, `.../t01_05_columns_maps/practice.json`,
  `.../t01_07_learning_memory/practice.json`: `"note"` added after `"about"` (`backlog3.py note FILE`).
- New: `tutorial/u02_idealized_neurons/t02_04_rc_battery/practice.json`,
  `tutorial/u02_idealized_neurons/t02_09_units_limits/practice.json`,
  `tutorial/u02_idealized_neurons/t02_12_poisson_trains/practice.json`,
  `tutorial/u03_idealized_synapses/t03_10_hebb_ltp/practice.json` (`backlog3.py practice ID`), then their `pins`
  (`backlog3.py pins LOG`).
- No lesson.json, meta.json or reader.md changes for item A.

### A.5 Tests

| Id | Test | Expected |
|---|---|---|
| T-A1 | `bionet-app` `practice_variants_play_on_ref` | 7 practice files; each has a valid note; gated only without Julia; same step ids; every graded step passes on bionet-ref; pins match |
| T-A2 | `bionet-app` `first_content_lesson_is_playable_without_julia` | t02_04, t02_09, t02_12, t03_10 Available on the built-in engine; the t02_12 lesson card shows "Practice version. What differs: ..." |
| T-A3 | `bionet-app` `practice_note_is_read` | as asserted |
| T-A4 | `bionet-app` `tutorial_scenes` (scene `tut_practice`), `lesson_card_text_stays_inside_the_dock` | text present; the note callout stays inside the dock at 1600x1000 and 1024x768 |
| T-A5 | `bionet-app` `julia_lesson_refuses_ref_fallback`, `tut_needs_julia` scene, `projection_probes_are_refused_on_the_practice_engine`, `runplan_makes_hidden_steps_visible`, `every_practice_tutorial_lesson_plays_on_ref` | still pass (they use `gate` on lesson.json or pick another Julia lesson: t02_03 is still reading mode) |
| T-A6 | JULIA `julia_lessons_pass` | unchanged lesson.json grading passes (practice files are not used by Julia) |

### A.6 Rule if a practice condition fails on bionet-ref (decided in advance)

The builtins are bit-exact between both engines, so the copied conditions are expected to pass. If T-A1 reports a
failed condition of a **new** practice file anyway:
1. Change only that condition, only in the matching `p_<id>` function of `backlog3.py` (for example
   `S["tetanus"]["body"]["conditions"][0]["test"]["value"] = 12.0`), never lesson.json.
2. New bound from the measured value m printed in the failure: `ge`/`gt`: 0.8 x m rounded down to 1 decimal (counts:
   rounded down to an integer); `le`/`lt`: 1.2 x m rounded up; `between`: move only the violated bound to m minus or
   plus 10 percent of |m|, rounded outward to 1 decimal; `approx`: value = m rounded to 3 decimals, tol unchanged.
3. If the step's explanation text states the old number and m differs from it by more than 30 percent, replace that
   number in the text (in the same `p_<id>` function) by m rounded like the text's number.
4. Delete that practice.json, run `practice ID` again, then `pins` again. Write each change in Executor notes.

### A.7 Risks

- `t02_09` practice: `predict_patterns` keeps its question but shows its answer without a run (the full engine's
  three cells are described). The Scientist star still counts it (same answer index).
- Figure "Run it" buttons (meta.json `figures`) on a step that became a narrative in a practice file
  (t02_12 `refractory_poisson`, `inhomogeneous`; t03_10 `tetanus_weights`) do nothing on the built-in engine, as for
  t01_05's `big_column` today.
- Runtime: t02_12 runs 10 s of simulated time twice and t03_10 5 s three times on bionet-ref in debug; expect the
  practice test to take a few minutes.

---

## C. Two lesson systems: one progress picture

### C.1 Findings (evidence)

- Progress is stored once, in `<config>/progress.json` (`crates/bionet-app/src/storage.rs` `Progress { lessons:
  BTreeMap<full lesson id, LessonProgress { completed, steps_done, steps_total }> }`), for course lessons
  (`bionet.tutorial.t..`) and extra labs (`bionet.lesson.NN_..`) alike. The tutorial store `tutorial.json`
  (`tutorial/progress.rs`) adds course-only facts. Nothing needs a storage change: the two systems already share one
  file, they are only shown apart.
- Course map (`tutorial/map.rs`): unit cards count only course lessons (`unit_counts` -> `"{d}/{n}"`, e.g. "0/1" for
  Unit 0). The Progress view (`MapView::BookMap`, tab "Progress") shows the textbook-page strip, "Whole course: N % of
  the topics done" and the unit's course lesson rows. Extra labs appear nowhere in the course map.
- Lesson picker (`lesson/panel.rs` `picker`): header "Extra labs", subtitle "Hands-on labs that go with the course
  lessons. Each one stands on its own.", cards with overline "EXTRA LAB", title, summary, "Done" chip. Nothing says
  which course lesson a lab goes with. Same subtitle in `menubar.rs` (Learn > Extra labs).
- Celebration (`lesson/celebrate.rs`): title "LAB COMPLETE!" for an extra lab, "LESSON COMPLETE!" otherwise; then the
  title line. In game mode the game's title is used and an extra lab gets "LESSON COMPLETE!" (`game/ui/celebrate.rs`
  `title_of`), a third wording.
- Which course lesson each lab goes with already exists as data: the game worlds' lab nodes (`attach_to`,
  `game/worlds/*.json`) for 14 of the 15 `lessons/*` labs and all 4 game labs; `16_book_ch3_plasticity` is not on the
  map; meta.json `labs` lists it under t01_07, t03_12, t03_14. The decided table (C3.1) follows the worlds and puts
  16 with t03_12 (Unit 3, "Synapses that learn").

### C.2 Design (decided: smallest change that gives one picture, no storage change)

1. One table `EXTRA_LAB_COURSE` (lab id -> course lesson short id, 19 rows) in `lesson/text.rs`, tested against the
   game worlds, the course manifest and meta.json.
2. Lesson picker: subtitle **"Hands-on labs that go with the course. Each card names the course lesson it goes with.
   Labs keep their own progress, apart from the course."** (same text in Learn > Extra labs); each card gets a muted
   line **"Goes with course lesson 2.5 (Unit 2)"**.
3. Celebration: an extra lab's card says **"EXTRA LAB COMPLETE!"** (also in game mode, new game copy
   `CELEBRATE_LAB`), then **"Extra lab: {title}"**, then muted **"Goes with course lesson 0.1 (Unit 0). The course map
   counts it under Extra labs, apart from the course lessons."**. Course lessons and bosses are unchanged.
4. Course map unit card: unchanged layout on a fresh profile (no height change, so the 1600x1000 course map keeps
   its rows); when at least one extra lab of that unit is done, a muted line **"Extra labs: {d} of {n} done"** under
   the bar (hover: what extra labs are). The `{d}/{n}` count gets the hover text **"Course lessons done in this unit.
   Extra labs are counted on their own."**
5. Progress view: after "Whole course: N % of the topics done" a muted line **"Extra labs: {d} of {n} done in all
   units"**; then a section **"EXTRA LABS"** with an intro line and one row per lab of the selected unit: done/started
   mark, title, **"goes with lesson 2.12"**, and a small button **"Open"** / **"Play again"** that starts the lab
   (new `TutAction::StartExtraLab(index)` -> `PendingAction::StartLesson`). Then the course lesson rows as today.
6. Old files: nothing new is stored; an old progress.json shows its lab records in the new places (T-C3).

### C.3 Change table

#### C3.1 `crates/bionet-app/src/lesson/text.rs`

(a) Add right after the whole `pub fn place_label(...) { ... }` function (before `#[cfg(test)]`):
```rust

/// The course lesson (short id) each extra lab goes with: the game worlds' `attach_to`; 16_book_ch3_plasticity is
/// not on the world map and goes with its unit-3 entry in meta.json `labs` (backlog 3: one progress picture).
pub const EXTRA_LAB_COURSE: [(&str, &str); 19] = [
    ("bionet.lesson.00_basics", "t00_01_welcome"),
    ("bionet.lesson.01_lif", "t02_05_if_neuron"),
    ("bionet.lesson.02_synapses", "t03_07_shunting"),
    ("bionet.lesson.03_noise", "t02_12_poisson_trains"),
    ("bionet.lesson.04_balance", "t01_05_columns_maps"),
    ("bionet.lesson.05_stdp", "t03_12_stdp_rule"),
    ("bionet.lesson.06_wta", "t01_06_population_code"),
    ("bionet.lesson.10_book_ch2", "t02_11_izh_program_stepsize"),
    ("bionet.lesson.11_book_ch3_synapses", "t03_09_stable_integration"),
    ("bionet.lesson.12_book_ch4_hh", "t04_07_fi_type2"),
    ("bionet.lesson.13_book_ch7_dynamics", "t07_08_fhn_hopf"),
    ("bionet.lesson.14_book_ch5_cable", "t05_12_ap_propagation"),
    ("bionet.lesson.15_book_ch6_compartments", "t06_06_myelinated_axon"),
    ("bionet.lesson.16_book_ch3_plasticity", "t03_12_stdp_rule"),
    ("bionet.lesson.17_book_noise", "t02_12_poisson_trains"),
    ("bionet.game.lab_fast_synapses", "t01_07_learning_memory"),
    ("bionet.game.lab_circuit_detective", "t03_17_efficacy_sites"),
    ("bionet.game.lab_shrink_cable", "t05_04_superposition"),
    ("bionet.game.lab_myelin_wrap", "t06_06_myelinated_axon"),
];

/// The course lesson (short id) an extra lab goes with.
pub fn extra_lab_course(lab_id: &str) -> Option<&'static str> {
    EXTRA_LAB_COURSE.iter().find(|(l, _)| *l == lab_id).map(|(_, c)| *c)
}

/// Unit of a course lesson id ("t02_05_if_neuron" or "bionet.tutorial.t02_05_if_neuron" -> 2).
pub fn course_unit(lesson_id: &str) -> Option<u32> {
    course_number(lesson_id)?.split('.').next()?.parse().ok()
}

/// The line under an extra lab's title: "Goes with course lesson 2.5 (Unit 2)"; None for other lessons.
pub fn extra_lab_link(lab_id: &str) -> Option<String> {
    let c = extra_lab_course(lab_id)?;
    Some(format!("Goes with course lesson {} (Unit {})", course_number(c)?, course_unit(c)?))
}
```
(b) Test: OLD (end of the tests module):
```rust
        assert_eq!(place_label("x.y", 4), "Lesson 4");
    }
}
```
NEW:
```rust
        assert_eq!(place_label("x.y", 4), "Lesson 4");
    }

    /// Backlog 3: every extra lab goes with a course lesson; the table agrees with the game worlds (`attach_to`), the
    /// course manifest and the units that meta.json `labs` names.
    #[test]
    fn extra_labs_go_with_course_lessons() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        for (dir, prefix) in [("lessons", "bionet.lesson."), ("game/labs", "bionet.game.")] {
            for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
                if e.path().join("lesson.json").is_file() {
                    let id = format!("{prefix}{}", e.file_name().to_string_lossy());
                    assert!(extra_lab_course(&id).is_some(), "{id} goes with no course lesson");
                }
            }
        }
        for e in std::fs::read_dir(root.join("game/worlds")).unwrap().flatten() {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(e.path()).unwrap()).unwrap();
            for n in v["nodes"].as_array().into_iter().flatten() {
                if n["kind"] == "lab" {
                    let (id, to) = (n["id"].as_str().unwrap(), n["attach_to"].as_str().unwrap());
                    assert_eq!(extra_lab_course(id).map(|c| format!("bionet.tutorial.{c}")).as_deref(), Some(to), "{id}");
                }
            }
        }
        let d = crate::tutorial::data::TutorialData::load();
        for (lab, course) in EXTRA_LAB_COURSE {
            assert!(d.manifest.lesson(course).is_some(), "{lab}: {course} is not a course lesson");
            let dir = lab.rsplit('.').next().unwrap();
            let units: Vec<u32> = d.lessons.keys().filter(|k| d.meta(k).is_some_and(|m| m.labs.iter().any(|x| x == dir))).filter_map(|k| course_unit(k)).collect();
            assert!(units.is_empty() || units.contains(&course_unit(course).unwrap()), "{lab}: unit {:?} not in {units:?}", course_unit(course));
        }
        assert_eq!(extra_lab_link("bionet.lesson.01_lif").as_deref(), Some("Goes with course lesson 2.5 (Unit 2)"));
        assert_eq!(extra_lab_link("bionet.tutorial.t02_05_if_neuron"), None);
        assert_eq!(course_unit("bionet.tutorial.t03_12_stdp_rule"), Some(3));
    }
}
```
(If `d.meta(k)` wants `&str`, pass `k.as_str()`; if `TutorialData::load()` is gated behind a feature, use
`crate::tutorial::data::TutorialData::from_files(&crate::embedded::TUTORIAL_FILES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect::<Vec<_>>())`
as `avail.rs` tests do.)

#### C3.2 `crates/bionet-app/src/tutorial/map.rs`

(a) `MapCtx`. OLD:
```rust
pub struct MapCtx<'a> {
    pub progress: &'a Progress,
```
NEW:
```rust
pub struct MapCtx<'a> {
    pub progress: &'a Progress,
    /// The extra labs with their unit and progress (backlog 3); see `lab_rows`.
    pub labs: &'a [LabRow],
```
(b) Add right before `/// Gradient progress bar (ui-polish §11.2 style), exact width.`:
```rust
/// One extra lab as the course map shows it (backlog 3: one progress picture for course lessons and extra labs).
#[derive(Clone, Debug, PartialEq)]
pub struct LabRow {
    /// Index in `app.lessons` (for `TutAction::StartExtraLab`).
    pub entry: usize,
    pub title: String,
    pub unit: u32,
    /// Course number of the lesson it goes with, "2.12".
    pub course_no: String,
    pub done: bool,
    pub started: bool,
}

/// Hover text of the extra-lab counts.
pub const EXTRA_LABS_TIP: &str = "Extra labs are hands-on labs that go with the course. They keep their own progress, so they do not change the course numbers.";

/// The extra labs among `lessons` (the built-in entries of `app.lessons`) with unit and progress, from the same
/// progress file as the course. Labs with a file error or without a course lesson are left out.
pub fn lab_rows(lessons: &[crate::lesson::LessonEntry], progress: &Progress) -> Vec<LabRow> {
    lessons
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let l = e.lesson.as_ref().ok()?;
            let course = crate::lesson::text::extra_lab_course(&l.id)?;
            let p = progress.lessons.get(&l.id);
            Some(LabRow {
                entry: i,
                title: l.title.clone(),
                unit: crate::lesson::text::course_unit(course)?,
                course_no: crate::lesson::text::course_number(course)?,
                done: p.is_some_and(|p| p.completed),
                started: p.is_some_and(|p| p.steps_done > 0),
            })
        })
        .collect()
}

/// (done, all) extra labs of one unit, or of all units with `None`.
pub fn lab_counts(labs: &[LabRow], unit: Option<u32>) -> (usize, usize) {
    let v: Vec<&LabRow> = labs.iter().filter(|r| unit.is_none_or(|u| r.unit == u)).collect();
    (v.iter().filter(|r| r.done).count(), v.len())
}

/// The extra labs of one unit in the Progress view: mark, title, the course lesson it goes with, and a button that
/// starts it.
fn extra_labs_section(ui: &mut Ui, cx: &MapCtx, unit: u32, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    widgets::section(ui, "EXTRA LABS");
    let mut rows: Vec<&LabRow> = cx.labs.iter().filter(|r| r.unit == unit).collect();
    if rows.is_empty() {
        ui.label(theme::muted("No extra labs for this unit.", &t));
        return;
    }
    rows.sort_by_key(|r| (r.course_no.split('.').nth(1).and_then(|k| k.parse::<u32>().ok()).unwrap_or(0), r.entry));
    ui.add(egui::Label::new(theme::muted("Hands-on labs that go with this unit. They keep their own progress, so they do not change the course numbers above.", &t)).wrap());
    for r in rows {
        ui.horizontal(|ui| {
            status_mark(ui, r.done, false, r.started);
            ui.add(egui::Label::new(RichText::new(&r.title).size(13.0)).wrap());
        });
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            ui.label(theme::muted(format!("goes with lesson {}", r.course_no), &t));
            let label = if r.done { "Play again" } else { "Open" };
            if widgets::button_small(ui, Kind::Ghost, None, label, !cx.lesson_active).clicked() {
                out.push(TutAction::StartExtraLab(r.entry));
            }
        });
    }
}

```
(c) `unit_header`. OLD:
```rust
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(theme::muted(format!("{d}/{n}"), &t)));
        });
        let w = ui.available_width();
        progress_bar(ui, w, if n == 0 { 0.0 } else { d as f32 / n as f32 });
    });
```
NEW:
```rust
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(theme::muted(format!("{d}/{n}"), &t)).on_hover_text("Course lessons done in this unit. Extra labs are counted on their own."));
        });
        let w = ui.available_width();
        progress_bar(ui, w, if n == 0 { 0.0 } else { d as f32 / n as f32 });
        // backlog 3: a finished extra lab shows up next to the course count (no extra line on a fresh profile)
        let (ld, ln) = lab_counts(cx.labs, Some(u.unit));
        if ld > 0 {
            ui.label(theme::muted(format!("Extra labs: {ld} of {ln} done"), &t)).on_hover_text(EXTRA_LABS_TIP);
        }
    });
```
(d) Progress view. OLD:
```rust
                    ui.label(theme::muted(format!("Whole course: {:.0} % of the topics done", frac * 100.0), &t));
```
NEW:
```rust
                    ui.label(theme::muted(format!("Whole course: {:.0} % of the topics done", frac * 100.0), &t));
                    let (ad, an) = lab_counts(cx.labs, None);
                    ui.label(theme::muted(format!("Extra labs: {ad} of {an} done in all units"), &t)).on_hover_text(EXTRA_LABS_TIP);
```
and OLD (same block, a few lines below):
```rust
                    ui.add_space(theme::SP_S);
                    for l in &u.lessons {
                        lesson_row(ui, st, cx, l, &done_set, &mut out);
                    }
                }
            }
            MapView::Glossary => out.extend(glossary::glossary_view(ui, st)),
```
NEW:
```rust
                    ui.add_space(theme::SP_S);
                    extra_labs_section(ui, cx, u.unit, &mut out);
                    ui.add_space(theme::SP_S);
                    for l in &u.lessons {
                        lesson_row(ui, st, cx, l, &done_set, &mut out);
                    }
                }
            }
            MapView::Glossary => out.extend(glossary::glossary_view(ui, st)),
```
(e) Tests. OLD (end of `map_ui`):
```rust
    let _ = Status::Info;
    out
}
```
NEW:
```rust
    let _ = Status::Info;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Backlog 3: a progress file written before this change loads unchanged, and its extra-lab records show up as
    /// extra labs with their unit; course counts ignore them.
    #[test]
    fn old_progress_file_shows_extra_labs() {
        let old = r#"{"lessons":{"bionet.lesson.00_basics":{"completed":true,"steps_done":7,"steps_total":7},"bionet.lesson.03_noise":{"completed":false,"steps_done":2,"steps_total":9},"bionet.tutorial.t00_01_welcome":{"completed":false,"steps_done":3,"steps_total":7}}}"#;
        let dir = std::env::temp_dir().join(format!("bionet-b3-progress-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("progress.json");
        std::fs::write(&f, old).unwrap();
        let p: Progress = crate::storage::read_json(Some(f.as_path()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(p.lessons.len(), 3, "the old file loads");
        let (cat, _) = crate::library::load_catalog();
        let lessons = crate::lesson::load_lessons(&cat);
        let rows = lab_rows(&lessons, &p);
        assert_eq!(rows.len(), lessons.iter().filter(|e| e.lesson.is_ok()).count(), "every extra lab goes with a course lesson");
        let basics = rows.iter().find(|r| r.course_no == "0.1").unwrap();
        assert!(basics.done && basics.unit == 0);
        assert!(rows.iter().any(|r| r.course_no == "2.12" && r.started && !r.done));
        assert_eq!(lab_counts(&rows, Some(0)), (1, 1));
        assert_eq!(lab_counts(&rows, None).0, 1);
        assert!(!p.lessons["bionet.tutorial.t00_01_welcome"].completed, "the course lesson is still not done");
    }
}
```

#### C3.3 `crates/bionet-app/src/app.rs`

OLD:
```rust
            let mcx = crate::tutorial::map::MapCtx {
                progress: &self.progress,
```
NEW:
```rust
            let lab_rows = crate::tutorial::map::lab_rows(&self.lessons[..self.tutorial.n_builtin.min(self.lessons.len())], &self.progress);
            let mcx = crate::tutorial::map::MapCtx {
                progress: &self.progress,
                labs: &lab_rows,
```

#### C3.4 `crates/bionet-app/src/tutorial/mod.rs`

(a) OLD:
```rust
    OpenGameLevel(String),
    SaveFigure(String),
    Out(TutorialOut),
    NextLesson,
    Toggle,
}
```
NEW:
```rust
    OpenGameLevel(String),
    SaveFigure(String),
    Out(TutorialOut),
    NextLesson,
    Toggle,
    /// Start the extra lab at this index of `app.lessons` (Progress view, backlog 3).
    StartExtraLab(usize),
}
```
(b) OLD:
```rust
            TutAction::Toggle => {
                let on = !app.tutorial.active;
                set_active(app, on);
            }
```
NEW:
```rust
            TutAction::Toggle => {
                let on = !app.tutorial.active;
                set_active(app, on);
            }
            TutAction::StartExtraLab(i) => app.request(crate::filemenu::PendingAction::StartLesson(i)),
```

#### C3.5 `crates/bionet-app/src/lesson/panel.rs` (picker)

(a) OLD: `    ui.label("Hands-on labs that go with the course lessons. Each one stands on its own.");`
NEW: `    ui.label("Hands-on labs that go with the course. Each card names the course lesson it goes with. Labs keep their own progress, apart from the course.");`
(b) OLD:
```rust
                    ui.label(theme::b(&l.title).size(15.0));
```
NEW:
```rust
                    ui.label(theme::b(&l.title).size(15.0));
                    if let Some(link) = super::text::extra_lab_link(&l.id) {
                        ui.add(egui::Label::new(theme::muted(link, &t).size(12.0)).wrap());
                    }
```

#### C3.6 `crates/bionet-app/src/lesson/celebrate.rs`

(a) OLD:
```rust
    let title = game.as_ref().map_or(if super::text::is_extra_lab(&lesson.id) { "LAB COMPLETE!" } else { "LESSON COMPLETE!" }, |g| g.title);
```
NEW:
```rust
    let title = game.as_ref().map_or(card_title(&lesson.id), |g| g.title);
```
(b) OLD:
```rust
                        ui.label(match super::text::course_number(&lesson.id) {
                            Some(n) => format!("Lesson {n}: {}", lesson.title),
                            None => lesson.title.clone(),
                        });
```
NEW:
```rust
                        ui.label(place_line(lesson));
                        if let Some(link) = lab_link_line(&lesson.id) {
                            ui.label(theme::muted(link, &tk));
                        }
```
(c) Add right before `const CARD_W: f32 = 440.0;` (next to `quiz_wrong_text` from B3.9):
```rust
/// Card title of an extra lab (learn and game use the same words; backlog 3).
pub const EXTRA_LAB_DONE: &str = "EXTRA LAB COMPLETE!";

/// Card title without the game layer: "EXTRA LAB COMPLETE!" for an extra lab, "LESSON COMPLETE!" otherwise.
pub fn card_title(lesson_id: &str) -> &'static str {
    if super::text::is_extra_lab(lesson_id) {
        EXTRA_LAB_DONE
    } else {
        "LESSON COMPLETE!"
    }
}

/// The line under the title: "Lesson 1.3: title", "Extra lab: title", or the title (bosses).
pub fn place_line(lesson: &Lesson) -> String {
    match super::text::course_number(&lesson.id) {
        Some(n) => format!("Lesson {n}: {}", lesson.title),
        None if super::text::is_extra_lab(&lesson.id) => format!("Extra lab: {}", lesson.title),
        None => lesson.title.clone(),
    }
}

/// For an extra lab: which course lesson it goes with, and that the course map counts it apart (backlog 3).
pub fn lab_link_line(lesson_id: &str) -> Option<String> {
    let link = super::text::extra_lab_link(lesson_id)?;
    Some(format!("{link}. The course map counts it under Extra labs, apart from the course lessons."))
}

```
(d) Test, append inside `mod tests` (after `recap_is_three_bullets_and_one_sentence`):
```rust

    /// Backlog 3: the card names what was completed in the course's words, and the quick check names the
    /// misconception of a wrong pick.
    #[test]
    fn extra_lab_card_names_what_was_completed() {
        assert_eq!(card_title("bionet.lesson.00_basics"), "EXTRA LAB COMPLETE!");
        assert_eq!(card_title("bionet.tutorial.t01_03_speed_limits"), "LESSON COMPLETE!");
        assert_eq!(EXTRA_LAB_DONE, crate::game::copy::CELEBRATE_LAB);
        let lab = bionet_lesson::Lesson::from_json(include_str!("../../../../lessons/00_basics/lesson.json")).unwrap();
        assert_eq!(place_line(&lab), format!("Extra lab: {}", lab.title));
        assert_eq!(lab_link_line("bionet.lesson.01_lif").as_deref(), Some("Goes with course lesson 2.5 (Unit 2). The course map counts it under Extra labs, apart from the course lessons."));
        assert_eq!(lab_link_line("bionet.tutorial.t02_05_if_neuron"), None);
        let q = bionet_lesson::QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into(), "c".into()], correct: 1, why: "the idea".into(), option_why: vec!["why a".into(), String::new(), String::new()] };
        assert_eq!(quiz_wrong_text(&q, 0, 1), "Not quite. why a Try another answer.");
        assert_eq!(quiz_wrong_text(&q, 0, 2), "Not quite. why a Here is the idea: the idea");
        assert_eq!(quiz_wrong_text(&q, 2, 1), "Not quite. Try another answer.");
        assert_eq!(quiz_wrong_text(&q, 2, 2), "Here is the idea: the idea");
    }
```

#### C3.7 `crates/bionet-app/src/menubar.rs`

OLD: `            ui.label(crate::theme::muted("Hands-on labs that go with the course lessons. Each one stands on its own.", &t).size(12.0));`
NEW: `            ui.label(crate::theme::muted("Hands-on labs that go with the course. Each card names the course lesson it goes with. Labs keep their own progress, apart from the course.", &t).size(12.0));`

#### C3.8 `crates/bionet-app/src/game/copy.rs` and `game/ui/celebrate.rs`

(a) copy.rs OLD: `pub const CELEBRATE_LESSON: &str = "LESSON COMPLETE!";`
NEW:
```rust
pub const CELEBRATE_LESSON: &str = "LESSON COMPLETE!";
pub const CELEBRATE_LAB: &str = "EXTRA LAB COMPLETE!";
```
and add `CELEBRATE_LAB,` to the `UI` list (B3.10 (b)).
(b) game/ui/celebrate.rs OLD:
```rust
        Some(r) if r.is_boss() => copy::CELEBRATE_BOSS,
        _ => copy::CELEBRATE_LESSON,
```
NEW:
```rust
        Some(r) if r.is_boss() => copy::CELEBRATE_BOSS,
        Some(r) if r.kind == Some(crate::game::data::NodeKind::Lab) => copy::CELEBRATE_LAB,
        _ => copy::CELEBRATE_LESSON,
```

#### C3.9 `crates/bionet-app/src/tutorial/shots.rs` (pins and test)

(a) OLD: `        "tut_book_map" => &["topics done", "Whole course:", "textbook pages"],`
NEW: `        "tut_book_map" => &["topics done", "Whole course:", "textbook pages", "Extra labs: 0 of", "EXTRA LABS", "goes with lesson 2."],`
(b) Append inside `pub(crate) mod tests`:
```rust
    /// Backlog 3: course map and Progress view show the extra labs next to the course lessons, from the same progress
    /// file, and a lab starts from there.
    #[test]
    fn progress_view_lists_extra_labs() {
        let mut h = Headless::with_ref();
        h.frames(5);
        h.app.progress.record("bionet.lesson.00_basics", 7, 7, true);
        tutorial::debug_open_tutorial(&mut h.app);
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "Extra labs: 1 of 1 done"), "unit 0 card: {texts:?}");
        h.app.tutorial.selected_unit = 0;
        tutorial::apply_actions(&mut h.app, vec![TutAction::View(MapView::BookMap)]);
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "EXTRA LABS"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "goes with lesson 0.1"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "Play again"), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("Extra labs: 1 of ") && t.ends_with(" done in all units")), "{texts:?}");
        h.app.tutorial.selected_unit = 2;
        h.frames(4);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "goes with lesson 2.12"), "{texts:?}");
        let n = h.app.tutorial.n_builtin.min(h.app.lessons.len());
        let rows = crate::tutorial::map::lab_rows(&h.app.lessons[..n], &h.app.progress);
        let lif = rows.iter().find(|r| r.course_no == "2.5").expect("01_lif goes with lesson 2.5");
        tutorial::apply_actions(&mut h.app, vec![TutAction::StartExtraLab(lif.entry)]);
        h.frames(3);
        assert_eq!(h.app.lesson.as_ref().map(|r| r.lesson.id.as_str()), Some("bionet.lesson.01_lif"));
    }
```
(`theme::overline` draws the given text as is, so "EXTRA LABS" is the shape text. If `collect_texts` returns the
section text in another case, compare with `eq_ignore_ascii_case`.)

#### C3.10 `crates/bionet-app/src/shot.rs` (pins)

(a) OLD: `        "celebration" => &["LAB COMPLETE!", "Remember:", "Quick check", "1/3"],`
NEW: `        "celebration" => &["EXTRA LAB COMPLETE!", "Extra lab: Meet BioNet", "Goes with course lesson 0.1 (Unit 0)", "Remember:", "Quick check", "1/3"],`
(If backlog-2 renamed 00_basics' title, use the first two words of its current title instead of "Meet BioNet".)
(b) OLD: `        "lesson_picker" => &["Extra labs", "EXTRA LAB", "Start"],`
NEW: `        "lesson_picker" => &["Extra labs", "EXTRA LAB", "Start", "Goes with course lesson 0.1 (Unit 0)", "Each card names the course lesson it goes with"],`

### C.4 Tests

| Id | Test | Input | Expected |
|---|---|---|---|
| T-C1 | `bionet-app` `lesson::text::tests::extra_labs_go_with_course_lessons` | lessons/, game/labs, game/worlds, manifest, meta | every lab mapped; worlds agree; units agree |
| T-C2 | `bionet-app` `lesson::celebrate::tests::extra_lab_card_names_what_was_completed` | ids, 00_basics, a quiz | the strings in the test |
| T-C3 | `bionet-app` `tutorial::map::tests::old_progress_file_shows_extra_labs` | an old progress.json written to disk | loads; 00_basics done in unit 0; 03_noise started; course lesson still not done |
| T-C4 | `bionet-app` `tutorial::shots::tests::progress_view_lists_extra_labs` | profile with 00_basics done | "Extra labs: 1 of 1 done" on the Unit 0 card; Progress view rows; StartExtraLab starts 01_lif |
| T-C5 | `bionet-app` `shot::tests::all_scenes`, `tutorial_scenes`, `glyph::scenes_text_covered`, `game_scenes_dark`, `game_scenes_light` | scenes `celebration`, `lesson_picker`, `tut_book_map` | new pins present; game pins unchanged |
| T-C6 | `bionet-app` `polish_shots::tests::course_rows_do_not_collide`, `one_primary_entry_point`, `menubar` tests, `game::copy::tests::*` | | still pass (fresh profiles: no card height change) |

### C.5 Risks

- The unit-card line appears only after a lab is done; a student on a fresh profile learns about the relation from
  the picker cards and the Progress view. Chosen to keep the 280 px course map's height on fresh profiles.
- Game labs (`bionet.game.lab_*`) are not built-in entries, so they never appear in the Progress view list; their
  celebration line still names the course lesson.
- Starting a lab from the Progress view while the canvas has unsaved changes shows the usual save prompt
  (`request`), as the Learn menu does.

---

## 1. Ordered steps (each ends with a verification)

### S0. Prepare

1. Read `docs/plans/backlog-1-app.md` and `docs/plans/backlog-2-bookrefs.md` "Executor notes" sections if they exist,
   to know what changed before you.
2. Make the backup (0.4).
3. Verify: `ls "$SCRATCH/b3-backup/tutorial/u00_welcome/t00_01_welcome/lesson.json"` exists, and
   `grep -rn option_why /mnt/c/code/BioNet/crates /mnt/c/code/BioNet/tutorial | head` prints nothing.

### S1. Format, validation, shared helpers (B3.1 to B3.4)

Edits B3.1, B3.2, B3.3, B3.4. Verify: CHECK passes, then TEST `-p bionet-lesson` with no filter: all pass
(new: `option_why_is_optional`, `l015_l347_option_why`, `numbers_and_reveals`, `why_for_and_shape`).

### S2. Checker crates (B3.5, B3.6)

Edits B3.5, B3.6. Verify: CHECK passes; TEST `-p bionet-lessons-check lessons_writing_level lab_option_why_rules`
passes. Do not run `option_why_rules` yet (it fails until S3 by design).

### S3. Author the lines (data)

1. Write `tutorial/schema/tools/backlog3.py` with the exact content of Appendix B and
   `tutorial/schema/tools/backlog3_option_why.json` with the exact content of Appendix A (Write tool).
2. File list and loop (bash; 3 tries per file):
   ```
   cd /mnt/c/code/BioNet && bash -c '
   python3 -c "import json;d=json.load(open(\"tutorial/schema/tools/backlog3_option_why.json\"));print(\"\n\".join(sorted({e[\"file\"] for e in d}|{\"tutorial/u01_brain_as_computer/t01_05_columns_maps/practice.json\",\"tutorial/u01_brain_as_computer/t01_07_learning_memory/practice.json\"})))" > /tmp/b3-files.txt
   while read -r f; do ok=0; for t in 1 2 3; do if timeout 60 python3 tutorial/schema/tools/backlog3.py whys "$f"; then ok=1; break; fi; echo "retry $f"; done; [ $ok = 1 ] || echo "FAILED $f"; done < /tmp/b3-files.txt'
   ```
   (If the Bash tool refuses `/tmp`, write the list into `$SCRATCH` instead.) Expected: 26 `ok` lines, among them
   `t01_01_computing_element/practice.json: 3 option_why added`, `t01_05.../practice.json: 4 ...`,
   `t01_07.../practice.json: 3 ...`; no `FAILED`. Handle `WORDING CHANGED` as in B.4.
3. Verify the data: `cd /mnt/c/code/BioNet && python3 tutorial/schema/tools/backlog3.py verify "$SCRATCH/b3-backup"`
   prints `verify: ok` (retry up to 3 times if python crashes).
4. Verify the lints: CHECK, then TEST `-p bionet-tutorial-check option_why_rules writing_level learner_text_rules copyright_lint lessons_parse_and_validate r0_lessons_pass_on_ref tutorial_pinned_values`
   all pass. If `option_why_rules` names a line, fix only that line in `backlog3_option_why.json` and re-run that one
   file: first remove its `option_why` by copying the file back from `$SCRATCH/b3-backup`, then `whys` again.

### S4. App and game UI for the lines (B3.7 to B3.13)

Edits B3.7, B3.8, B3.9, B3.10 (only `NOT_QUITE_WHY`, `TRY_ANOTHER` and their UI-list entries), B3.11, B3.12, B3.13.
Verify: CHECK; TEST `-p bionet-game-data review` passes; TEST `-p bionet-app wrong_guess_shows_its_why wrong_text_names_the_misconception copy_lint no_loss_framing all_scenes scenes_text_covered`
passes (the `lesson_why` scene is part of `all_scenes`).

### S5. Practice versions (A4.1 to A4.8)

1. Code edits A4.1 to A4.7.
2. Notes for the existing files (bash loop, 3 tries each):
   ```
   cd /mnt/c/code/BioNet && bash -c 'for f in tutorial/u01_brain_as_computer/t01_01_computing_element/practice.json tutorial/u01_brain_as_computer/t01_05_columns_maps/practice.json tutorial/u01_brain_as_computer/t01_07_learning_memory/practice.json; do for t in 1 2 3; do timeout 60 python3 tutorial/schema/tools/backlog3.py note "$f" && break; done; done'
   ```
3. New files (must run after S3 so they inherit the lines):
   ```
   cd /mnt/c/code/BioNet && bash -c 'for s in t02_04_rc_battery t02_09_units_limits t02_12_poisson_trains t03_10_hebb_ltp; do for t in 1 2 3; do timeout 60 python3 tutorial/schema/tools/backlog3.py practice "$s" && break; done; done'
   ```
   Expected 4 `ok tutorial/.../practice.json` lines. If one says "exists" after a crash, check that file parses
   (`python3 -m json.tool FILE > /dev/null`); if not, delete it and run that id again.
4. CHECK, then measure (the test fails now: the 4 new files have no pins):
   ```
   ssh dn1 'bash -s' <<'EOF'
   source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
   export CARGO_TARGET_DIR=~/code/targets/BioNet-test
   cargo nextest run -p bionet-app practice_variants_play_on_ref --no-fail-fast --no-capture > ~/code/targets/b3-practice.log 2>&1; echo "exit $?"
   grep -n "has no pins\|measured\|no report\|not done\|not completed\|note" ~/code/targets/b3-practice.log | head -40
   EOF
   scp dn1:code/targets/b3-practice.log "$SCRATCH/b3-practice.log"
   ```
   Expected problems: exactly the 4 lines `<id>: practice.json has no pins (values above)`. Any other problem
   (a failed condition, "no report", a note problem): apply rule A.6, regenerate, and measure again.
5. Fill the pins: `cd /mnt/c/code/BioNet && python3 tutorial/schema/tools/backlog3.py pins "$SCRATCH/b3-practice.log"`
   prints 4 `ok ...: N pins` lines and 3 `skip ... has pins`.
6. Verify: CHECK; TEST `-p bionet-app practice_variants_play_on_ref first_content_lesson_is_playable_without_julia practice_note_is_read lesson_card_text_stays_inside_the_dock julia_lesson_refuses_ref_fallback projection_probes_are_refused runplan_makes_hidden_steps_visible every_practice_tutorial_lesson_plays_on_ref`
   all pass. Then `python3 tutorial/schema/tools/backlog3.py verify "$SCRATCH/b3-backup"` still prints `verify: ok`.

### S6. One progress picture (C3.1 to C3.10)

Edits C3.1 to C3.10 (and the `CELEBRATE_LAB,` entry of the UI list). Verify: CHECK; TEST
`-p bionet-app extra_labs_go_with_course_lessons extra_lab_card_names_what_was_completed old_progress_file_shows_extra_labs progress_view_lists_extra_labs course_rows_do_not_collide one_primary_entry_point copy_lint learn_texts_kept menubar`
all pass.

### S7. Screenshots (render, then LOOK at each PNG)

Section 4 lists the commands and what each picture must show. Fix anything wrong, re-run the matching tests, render
again.

### S8. Backlog file

`cd /mnt/c/code/BioNet && python3 tutorial/schema/tools/backlog3.py backlog` prints
`ok docs/usability/backlog-option-why.md: 349 questions, 674 wrong options left` (other numbers are fine only if
another plan added questions; write them in Executor notes). Open the file and check the table, and that no
`tutorial/u00_`, `tutorial/u01_` or `tutorial/u02_` lesson.json appears under "Questions left" (practice.json of t03_10
does, by design).

### S9. Final verification (all at once, then the Julia run)

1. CHECK.
2. Full suites and clippy in parallel (background jobs, then `wait`):
   ```
   ssh dn1 'bash -s' <<'EOF'
   source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
   ( CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-lesson -p bionet-tutorial-check -p bionet-lessons-check -p bionet-game-data -p bionet-game-check -p bionet-audit-check -p bionet-book-check -p bionet-app --no-fail-fast > ~/code/targets/b3-suite.log 2>&1; echo "suite exit $?" >> ~/code/targets/b3-suite.log ) &
   ( CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-lesson -p bionet-tutorial-check -p bionet-lessons-check -p bionet-game-data -p bionet-app --all-targets --no-deps --message-format=short > ~/code/targets/b3-clippy.log 2>&1; echo "clippy exit $?" >> ~/code/targets/b3-clippy.log ) &
   wait
   tail -30 ~/code/targets/b3-suite.log; grep -c "warning\|error" ~/code/targets/b3-clippy.log; tail -5 ~/code/targets/b3-clippy.log
   EOF
   ```
   Expected: `suite exit 0`; clippy has no warning in a file this plan edited (list:
   `option_why.rs format.rs validate.rs review.rs(game-data) lessons.rs(both checkers) panel.rs celebrate.rs copy.rs ui/review.rs ui/celebrate.rs shot.rs tutorial/shots.rs avail.rs reader/view.rs tutorial/mod.rs practice.rs app.rs map.rs text.rs menubar.rs`);
   fix those, leave other files' warnings alone.
3. JULIA (0.3), in the background; done when `exit 0` and `no SKIPPED line`. Do not sync (no CHECK) while it runs.

---

## 4. Screenshots to render and look at

Render (after S6, and again after any fix):
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
unset DISPLAY WAYLAND_DISPLAY
export CARGO_TARGET_DIR=~/code/targets/BioNet-test
cargo build -p bionet-app 2>&1 | tail -2
B=$CARGO_TARGET_DIR/debug/bionet-app; O=~/code/targets/b3-shots; rm -rf $O; mkdir -p $O
for s in lesson_why celebration lesson_picker lesson; do $B --headless --shot $s --theme dark --out-dir $O; done
BIONET_SHOTS_DIR=$O/tut cargo nextest run -p bionet-app tutorial_scenes --no-fail-fast 2>&1 | tail -4
EOF
mkdir -p "$SCRATCH/b3-shots" && scp -r dn1:code/targets/b3-shots/. "$SCRATCH/b3-shots/"
```
Then open each PNG with the Read tool and check:

| File | Must show |
|---|---|
| `lesson_why.png` | Lesson card, step "predict_reading": "Your guess: Only watch videos", an Info callout "Not quite. There are no videos here. You build and run small models yourself, so you see each idea happen.", then the explanation. Callout wraps inside the dock. |
| `celebration.png` | "EXTRA LAB COMPLETE!", "Extra lab: Meet BioNet: look, play, listen", muted "Goes with course lesson 0.1 (Unit 0). The course map counts it under Extra labs, apart from the course lessons.", then "You learned:", "Remember:", "Quick check 1/3". Nothing cut off at the card's right edge. |
| `lesson_picker.png` | Header "Extra labs", the new subtitle (wrapped), each card: "EXTRA LAB", title, muted "Goes with course lesson 0.1 (Unit 0)" (first card), summary, Start. |
| `lesson.png` | Unchanged from before (00_basics, step 2). |
| `tut/dark/tut_practice.png` | Lesson card of "Irregular spikes from a Poisson process" (t02_12) with the Info callout "Practice version. What differs: the trains with a dead time or a changing rate are described, not run. The built-in engine has only the plain random source." under the title, inside the dock. |
| `tut/dark/tut_book_map.png` | Progress view, Unit 2: textbook strip, "Whole course: 0 % ...", "Extra labs: 0 of 15 done in all units", "EXTRA LABS" with the intro line and rows (title; "goes with lesson 2.5" + "Open"; ...), then the course lesson rows. |
| `tut/dark/tut_course_map.png` | Unchanged layout: unit cards without an extra-labs line (fresh profile), reading-mode banner now "56 of 78 lessons open in reading mode". |
| `tut/dark/tut_needs_julia.png` | Still a reading-mode lesson (t02_03) with the reading-mode callout. |
| `tut/light/*` | Same content readable in the light theme (skim). |

---

## 5. Definition of done

- S1 to S9 verifications all passed; `backlog3.py verify` prints `verify: ok`; the JULIA log has `exit 0` and no
  ` SKIPPED` line.
- All 62 choice questions of units 0 to 2 (and their practice copies) have `option_why`; the lesson card, quick
  check and daily review show the picked option's line after a wrong pick; files without lines behave as before.
- Practice versions exist for 7 lessons (t01_01, t01_05, t01_07, t02_04, t02_09, t02_12, t03_10); each says what
  differs on the lesson card and in the reader; without Julia 56 of 78 lessons open in reading mode.
- Extra labs name their course lesson (picker, celebration), the celebration says "EXTRA LAB COMPLETE!" (also in game
  mode), the course map shows finished extra labs next to the course count, and the Progress view lists both.
- `docs/usability/backlog-option-why.md` exists and was generated by the tool.
- No lesson id, step id, option order, answer, grading value or pin of any lesson.json, boss or extra lab changed
  (`verify` proves it for tutorial files; lessons/ and game/ files are not edited at all).
- Executor notes (below) list every deviation.

## 6. What will NOT be finished (state this in the final report)

- Practice versions for the other 56 reading-mode lessons (reasons per group in A.2). t02_03 and t02_08 from the
  review's wish list are not done: the first needs an initial voltage, the second compares integration methods.
- `option_why` for 349 questions / 674 wrong options outside units 0 to 2 (course units 3-7, practice copies of
  t03_10, extra labs, bosses, game labs): listed in `docs/usability/backlog-option-why.md`.
- No per-option lines for numeric predictions (no options), for the daily review's numeric distractors, or for the
  reader widgets' own questions (`tutorial/<lesson>/widgets/*.json` predictions and questions).
- The student guide (`docs/guide/*`) is not updated (guides are excluded): it does not yet mention practice notes,
  "EXTRA LAB COMPLETE!", the course-lesson line on lab cards or the Extra labs part of the Progress view. The L015/L347
  codes are not added to `docs/plans/learn.md`.
- The course map's unit cards show no extra-lab count on a fresh profile (only after a lab is done); the world map,
  level cards and the Learn > Extra labs menu items are unchanged (the menu only gets the new subtitle).
- Game labs (`bionet.game.lab_*`) are not listed in the Progress view.

## 7. Executor notes

(Write here: every OLD text you had to adapt and why, `WORDING CHANGED` items and what you did, any rule A.6
change with the measured values, counts that differed from this plan, test or clippy fixes beyond the plan.)

Executor (Sonnet) notes, 2026-11-15. Final verification: JULIA (dn1, `~/code/logs/bl3-julia.log`) `exit=0`, 0 lines with " SKIPPED", julia_bosses_pass 355.5 s,
julia_lessons_pass 2121.2 s, julia_runner_smoke 6.0 s (3 passed). Workspace suite with the Julia variables and the two
grading tests excluded (`~/code/logs/bl3-suite.log`): 1536 run, 1535 passed, 1 failed (see next item, fixed and
re-run: all 26 bionet-tutorial-check tests pass), 0 " SKIPPED" lines (one "SKIP: set BIONET_RUNPLAN_ALL=1 ..." line
of an opt-in test). Clippy `--workspace --all-targets --no-deps`: only the 4 known warnings (bionet-core units.rs
mul/div, bionet-proto enum size), none in a file of this plan.

Steps S0 to S9 were done in order. No OLD string failed to match: every code edit applied exactly once on the first
try (backlog 1 and 2 had not touched the anchors). Deviations and differences:

- Plan text said 26 `whys` files; the file list has 24 (21 lesson.json plus 3 practice.json). All 24 printed `ok`, no
  `WORDING CHANGED` line appeared, `verify: ok`. Lines authored: 121 in lesson.json files (62 questions), 157 in all
  files including the practice copies (80 questions in 27 files).
- Practice test harness (`tutorial/practice.rs`, `practice_variants_play_on_ref`): the reference learner only ran a
  prediction when `observe` was non-empty. t02_04 `predict_above` observes through `extra_observe`, so its step stayed
  "not done". Changed the harness to use `lesson::run::prediction_observes(step)` (the same rule the app uses). No
  practice.json or lesson.json was changed for this; rule A.6 was not needed (every condition passed on bionet-ref).
- `progress_view_lists_extra_labs` (test from C3.9): at the default 1000 px window the rows of Unit 2's four labs are
  clipped from the shapes, so "goes with lesson 2.12" was not found. Added `h.set_height(2600.0)` before that check.
- `structure::schema_files_valid` (bionet-tutorial-check) treated the new data file
  `tutorial/schema/tools/backlog3_option_why.json` as a JSON schema ("needs $schema and title"). Changed the test to
  skip files under `schema/tools/` (they are content-tool data, not schemas). The file and its path are unchanged.
- Counts: the Progress view lists 19 extra labs (15 `lessons/*` plus the 4 game labs, which are also built-in entries
  of the picker), not 15; so the shot text reads "Extra labs: 0 of 19 done in all units". The plan's remark that game
  labs are not listed in the Progress view is therefore not true: they are listed, and they start from there.
- Judgment call kept as planned: on the Progress view the EXTRA LABS section sits above the course lesson rows. In
  Unit 2 (4 labs) that pushes the lesson rows below the fold of a 1000 px window; the panel scrolls. Not changed,
  because the shot pins need the section visible. Moving it below the lesson rows is a one-line move in `map.rs`.
- Left as is (not in the plan): the in-card banner at the end of an extra lab still says "Lab complete!" while the
  celebration says "EXTRA LAB COMPLETE!".
- Coordinator addition: mini-game prompt "These are the steps of the book's integrate-and-fire program." now reads
  "These are the steps of the integrate-and-fire program." in `bionet-game-data/src/data.rs` and
  `testdata/mg_seq_fig2_10.json` (no test pins or compares it); `t04_06_hh_numerics/reader.md`: "you are running the
  textbook's own scheme" now reads "you are running the reference scheme". The sidebar line "Follows the textbook ...
  You do not need the book" was left alone on purpose.

---

## Appendix A: `tutorial/schema/tools/backlog3_option_why.json` (write exactly this content)

64 entries: 62 questions of units 0 to 2 (lesson.json) and 2 changed questions of t01_01's practice.json. The tool adds
the identical t01_05/t01_07/t01_01-quiz-0 practice copies by itself.

```json
[
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "kind": "step", "step": "predict_reading", "options": 3, "correct": 1, "option_texts": ["Read a long chapter and take notes", "Guess what an experiment will show, run it, and check", "Only watch videos"], "option_why": ["Reading matters, but here each short reading comes with a live experiment. You learn most by testing your own guess.", "", "There are no videos here. You build and run small models yourself, so you see each idea happen."]},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "kind": "step", "step": "predict_firing", "options": 3, "correct": 1, "option_texts": ["About 4", "About 40", "About 400"], "option_why": ["Four spikes a second would mean a long wait between spikes. A steady 300 pA push charges the cell much faster than that.", "", "That would leave only 2.5 ms per spike. Each cell needs time to charge up again after every spike."]},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 0, "option_texts": ["Your best guess before you run", "The right answer", "A score"], "option_why": ["", "A prediction is made before you know the result. It can be wrong, and that is useful.", "A guess is not a grade. It tells you what to watch for when you run."]},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["One spike of one neuron", "A voltage level", "A synapse"], "option_why": ["", "Voltage is drawn as a line in the trace plot. A raster only marks when spikes happen.", "Synapses are the links between cells, and a raster does not draw them. It only marks spike times."]},
{"file": "tutorial/u00_welcome/t00_01_welcome/lesson.json", "kind": "quiz", "quiz": 2, "options": 3, "correct": 1, "option_texts": ["It stays flat", "It climbs to the threshold, resets and climbs again", "It rises forever"], "option_why": ["A steady push keeps adding charge. So the voltage cannot stay at rest.", "", "It would, without a limit. But at the threshold the cell fires and its voltage drops back."]},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/lesson.json", "kind": "step", "step": "predict_spike_size", "options": 3, "correct": 1, "option_texts": ["Yes, much taller.", "Almost the same height, but more of them.", "Patch B will not fire at all."], "option_why": ["A stronger push feels like it should make a bigger spike. But a spike is all-or-none, so its height barely changes.", "", "More current pushes the voltage up harder, not less. If patch A fires, patch B fires too."]},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["The dendrite", "The axon", "The nucleus"], "option_why": ["Dendrites are the branches that collect input from other cells. They bring signals in, not out.", "", "The nucleus holds the cell's genes. It does not carry electrical signals to other cells."]},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["the spike height", "the spike rate", "the resting voltage"], "option_why": ["Spikes are all-or-none, so their height hardly moves. The extra current shows up as more spikes.", "", "The resting voltage is set by the leak, not by the input. The input sets how often the cell fires."]},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/practice.json", "kind": "step", "step": "predict_spike_size", "options": 3, "correct": 1, "option_texts": ["Yes, much bigger.", "The same size, but more of them.", "Cell B will not fire at all."], "option_why": ["A stronger push feels like it should make a bigger spike. In this model every spike is the same event at the threshold.", "", "More current pushes the voltage up harder, not less. If cell A fires, cell B fires too."]},
{"file": "tutorial/u01_brain_as_computer/t01_01_computing_element/practice.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["the spike size", "the spike rate", "the resting voltage"], "option_why": ["In this model every spike is the same event, so its size cannot change. The extra current shows up as more spikes.", "", "The resting voltage is set by the leak, not by the input. The input sets how often the cell fires."]},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/lesson.json", "kind": "step", "step": "predict_sign", "options": 3, "correct": 1, "option_texts": ["Both go up.", "The 0 mV one goes up, the -80 mV one goes down.", "Both go down."], "option_why": ["Arriving spikes feel like they should always excite. But each synapse pulls toward its own voltage, and one target is below rest.", "", "An input does not always pull down either. A target above rest drags the voltage up."]},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/lesson.json", "kind": "step", "step": "predict_learning_sign", "options": 2, "correct": 1, "option_texts": ["Yes, the weight can go negative.", "No, the strength can shrink toward zero but keeps its sign."], "option_why": ["Many artificial networks allow negative weights, so this seems natural. A real synapse can only weaken toward zero.", ""]},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["excitatory", "inhibitory", "neither"], "option_why": ["Not every synapse excites. -80 mV lies below the -65 mV rest, so this one pulls the voltage down.", "", "A synapse does nothing only if its target equals the resting voltage. Here the target is 15 mV lower."]},
{"file": "tutorial/u01_brain_as_computer/t01_02_synapse_dale/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["all the same type", "random", "half and half"], "option_why": ["", "The types are not mixed at random. One neuron uses one transmitter at all its endings.", "A neuron cannot split its outputs into exciting and calming ones. It releases one kind of transmitter everywhere."]},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["50 Hz", "500 Hz", "5000 Hz"], "option_why": ["That is a factor of ten too small. Remember that 2 ms is 0.002 seconds.", "", "That is a factor of ten too big. It would need a pause of only 0.2 ms."]},
{"file": "tutorial/u01_brain_as_computer/t01_03_speed_limits/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["To read rates quickly", "To save energy", "Because neurons are fast"], "option_why": ["", "Many neurons cost more energy, not less. The gain is speed, since many cells together give a rate at once.", "Neurons are slow, which is the problem. One cell needs a long time to show its rate, so many cells share the job."]},
{"file": "tutorial/u01_brain_as_computer/t01_04_cortex_map/lesson.json", "kind": "step", "step": "predict_feedforward", "options": 3, "correct": 1, "option_texts": ["Layer I", "Layer IV", "Layer VI"], "option_why": ["Layer I, near the surface, receives feedback from higher areas. Feedforward input goes deeper.", "", "Layer VI is mostly an output and feedback layer. Feedforward input arrives in a middle layer."]},
{"file": "tutorial/u01_brain_as_computer/t01_04_cortex_map/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["I", "IV", "VI"], "option_why": ["Layer I is the thin top layer. It mostly gets feedback, not the main input.", "", "Layer VI is the deepest layer. It mostly sends signals back instead of taking in the main input."]},
{"file": "tutorial/u01_brain_as_computer/t01_04_cortex_map/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["Pyramidal cells", "Basket cells", "Chandelier cells"], "option_why": ["", "Basket cells are inhibitory cells that wrap around nearby cell bodies. Their axons stay inside the area.", "Chandelier cells are local inhibitory cells. They act on nearby cells only."]},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "kind": "step", "step": "predict_no_brakes", "options": 3, "correct": 1, "option_texts": ["a little more", "more than ten times faster", "less"], "option_why": ["Inhibition is not a small correction here. It holds back a loop in which excited cells excite each other.", "", "Silencing inhibitory cells removes a brake, not an engine. Without it, the excitatory cells drive each other harder."]},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "kind": "step", "step": "predict_rf", "options": 3, "correct": 0, "option_texts": ["A small spot on x3", "A ring on x2 and x4", "Light everywhere"], "option_why": ["", "The ring lights only the inhibitory neighbours. That pushes r3 down, not up.", "More light is not always more excitation. Light everywhere also hits the inhibitory neighbours, and the two effects cancel."]},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["1-2 percent", "15-20 percent", "50 percent"], "option_why": ["Inhibitory cells are a minority, but far from rare. A share this small could not keep the network calm.", "", "Excitatory cells clearly outnumber inhibitory ones. A half-and-half split is far too many."]},
{"file": "tutorial/u01_brain_as_computer/t01_05_columns_maps/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["a bright spot with a dark ring", "uniform light", "darkness"], "option_why": ["", "Light everywhere also lights the inhibitory ring. The centre and the ring cancel.", "In the dark the centre gets nothing to excite it. An on-centre cell needs light in its centre."]},
{"file": "tutorial/u01_brain_as_computer/t01_06_population_code/lesson.json", "kind": "step", "step": "predict_curve", "options": 3, "correct": 1, "option_texts": ["Yes, five times.", "Faster, but much less than five times.", "Slower."], "option_why": ["That assumes the rate grows in a straight line. The rest after each spike caps how fast a cell can go.", "", "More current never slows this model cell down. Each spike comes sooner when the push is stronger."]},
{"file": "tutorial/u01_brain_as_computer/t01_06_population_code/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["1 ms", "5 ms", "20 ms"], "option_why": ["That would mean every neuron fires in every millisecond. Only 20 of the 100 fire each millisecond.", "", "This reads the number of cells as a time. Each cell must fire more often than that to give 20 spikes per millisecond."]},
{"file": "tutorial/u01_brain_as_computer/t01_06_population_code/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["grows without limit", "levels off", "falls to zero"], "option_why": ["A straight-line view says more input means ever more spikes. But a cell must rest after each spike, which caps the rate.", "", "Strong input does not shut this model cell down. It fires as fast as its rest after each spike allows."]},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/lesson.json", "kind": "step", "step": "predict_who_learns", "options": 3, "correct": 1, "option_texts": ["Both", "Only the early helpers", "Only the late helpers"], "option_why": ["Both groups fire near the teacher, so both seem to help. But timing rules reward only inputs that come before the spike.", "", "Coming after the teacher cannot help cause the student's spike. The rule weakens inputs that arrive too late."]},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["strengthen", "weaken", "not change"], "option_why": ["Being active near the spike is not enough. An input that comes after the spike could not have caused it.", "", "The timing rule reacts to inputs on both sides of the spike. Late inputs get the opposite change to early ones."]},
{"file": "tutorial/u01_brain_as_computer/t01_07_learning_memory/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["neurons", "weights, as outer products", "spikes"], "option_why": ["Single neurons do not hold a memory each. The memory is spread over the connections between them.", "", "Spikes are brief signals that come and go. A memory must last, so it sits in something that stays changed."]},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "kind": "step", "step": "predict_parallel", "options": 3, "correct": 1, "option_texts": ["More", "Less: half as much", "The same"], "option_why": ["A bigger cell can feel like it should react more. But more channels side by side let the current leak out more easily.", "", "Same current does not mean same voltage. Twice the channels give the current twice as many ways out."]},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["5 nS", "20 nS", "100 nS"], "option_why": ["Halving is the rule for resistors in parallel, not conductances. Side-by-side conductances give the current more paths.", "", "Conductances in parallel do not multiply. Each one adds its own share of paths."]},
{"file": "tutorial/u02_idealized_neurons/t02_01_charge_ohm/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["0.8 mV", "8 mV", "80 mV"], "option_why": ["A unit slipped by a factor of ten. 80 megaohms is 0.08 mV per pA.", "", "This multiplies by 80 without the units. 80 megaohms means 0.08 mV for each pA."]},
{"file": "tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["0.25 mV/ms", "1 mV/ms", "250 mV/ms"], "option_why": ["This divides the current by a thousand by mistake. The units fit directly, since pA divided by pF gives mV per ms.", "", "This uses only the current and forgets the capacitance. You must divide 250 pA by 250 pF."]},
{"file": "tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["twice as steep", "half as steep", "the same"], "option_why": ["A bigger capacitor is like a wider bucket. The same current fills it more slowly, not faster.", "", "The slope depends on the capacitance as well as the current. A bigger capacitor needs more charge for each mV."]},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["0.36 ms", "3.6 ms", "36 ms"], "option_why": ["A decimal point slipped. Megaohms times nanofarads gives milliseconds directly.", "", "A factor of ten crept in. Multiply 1.2 by 3 and keep the result in ms."]},
{"file": "tutorial/u02_idealized_neurons/t02_03_rc_discharge/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["0", "e^-2, about 13.5 percent", "50 percent"], "option_why": ["An exponential decay never reaches zero. Each time constant only keeps a fixed fraction of what was left.", "", "Half is left long before two time constants have passed. Each time constant keeps only about 37 percent."]},
{"file": "tutorial/u02_idealized_neurons/t02_04_rc_battery/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["3.7 mV", "6.3 mV", "10 mV"], "option_why": ["That is the share left in a discharge. When charging, the voltage has covered the larger part of the gap.", "", "That is the end point, not the value after one time constant. The voltage only gets close after several."]},
{"file": "tutorial/u02_idealized_neurons/t02_04_rc_battery/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["the end value", "only the speed", "nothing"], "option_why": ["The battery sets where the voltage ends, and R does not move it. R changes tau and so how fast it gets there.", "", "R is part of tau, since tau = R x C. A bigger R makes the circuit slower."]},
{"file": "tutorial/u02_idealized_neurons/t02_05_if_neuron/lesson.json", "kind": "step", "step": "predict_fire_150", "options": 2, "correct": 1, "option_texts": ["Yes, eventually.", "Never."], "option_why": ["A steady push feels like it must win in the end. But the leak grows as the voltage rises, so it levels off first.", ""]},
{"file": "tutorial/u02_idealized_neurons/t02_05_if_neuron/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["15 pA", "150 pA", "1500 pA"], "option_why": ["This forgets to divide by R. 15 mV divided by 0.1 mV per pA is ten times more.", "", "This multiplies where it should divide, or slips a factor of ten. Check the units, mV divided by mV per pA."]},
{"file": "tutorial/u02_idealized_neurons/t02_05_if_neuron/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["fires slowly", "never fires", "fires once"], "option_why": ["Below the rheobase the voltage settles under the threshold. It stays there, so there is no slow firing either.", "", "A single spike would need the voltage to reach threshold at least once. Here it levels off before that."]},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["185 Hz", "135 Hz", "500 Hz"], "option_why": ["This leaves out the 2 ms rest. The full cycle is the climb plus the rest.", "", "That is the ceiling set by the rest alone. The climb adds time to every cycle."]},
{"file": "tutorial/u02_idealized_neurons/t02_06_reset_refractory/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["keeps integrating", "is held at v_reset", "jumps to threshold"], "option_why": ["Some models keep integrating, but BioNet's does not. During the rest the input is ignored.", "", "The voltage has just come down from threshold. It stays at its reset value until the rest is over."]},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "kind": "step", "step": "predict_fi_shape", "options": 3, "correct": 1, "option_texts": ["Like the others, almost in a straight line.", "It bends and stays below 500 Hz.", "It falls."], "option_why": ["Without a rest, the rate grows almost in proportion to the current. With a 2 ms rest, there is a hard limit.", "", "More current never slows this model cell. The rest only caps how fast it can go."]},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["1/tau", "tau", "e tau"], "option_why": ["That has the wrong units. A time must come out as a time, not one over a time.", "", "The e cancels inside the logarithm. Taking ln of e gives one, not e."]},
{"file": "tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["infinity", "500 Hz", "50 Hz"], "option_why": ["Only a cell with no rest could speed up forever. A 2 ms rest sets a ceiling.", "", "That is a factor of ten too low. One spike every 2 ms is far more than 50 per second."]},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "kind": "step", "step": "predict_who_early", "options": 3, "correct": 1, "option_texts": ["at the same time", "a little early", "a little late"], "option_why": ["A big step cannot follow a bending curve exactly. Forward Euler goes straight along the slope and misses a little.", "", "The curve bends down as it flattens. A straight step along the slope ends above it, so the voltage runs ahead."]},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "kind": "step", "step": "predict_smaller", "options": 3, "correct": 1, "option_texts": ["It stays the same.", "It gets about ten times smaller.", "It gets a hundred times smaller."], "option_why": ["Smaller steps follow the curve more closely. The error must shrink when the step shrinks.", "", "That would be true for a second-order method. Forward Euler's error shrinks only in proportion to the step."]},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["dt is tiny", "the input is constant over the step", "never"], "option_why": ["A tiny step helps any method, but exactness needs more. This method uses the exact solution, which holds only for a steady input.", "", "It can be exact. It uses the true solution of the equation over each step."]},
{"file": "tutorial/u02_idealized_neurons/t02_08_euler_methods/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 0, "option_texts": ["halves the error", "quarters it", "does nothing"], "option_why": ["", "Quartering would need a second-order method. Forward Euler is first-order, so the error follows the step itself.", "A smaller step always follows the curve more closely. So the error must go down."]},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "kind": "step", "step": "predict_patterns", "options": 3, "correct": 1, "option_texts": ["The regular-spiking cell", "The chattering cell", "They all fire the same"], "option_why": ["A steady train looks busy, but it is evenly spaced. Fast groups of spikes pack many more into the same time.", "", "Same input does not mean same output. The reset values change how the slow variable shapes the firing."]},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["5.6 ms", "56 ms", "560 ms"], "option_why": ["A decimal point slipped. Megaohms times nanofarads gives milliseconds directly.", "", "A factor of ten crept in. 7 times 8 has only two digits."]},
{"file": "tutorial/u02_idealized_neurons/t02_09_units_limits/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["Regular firing", "Bursting", "A rheobase"], "option_why": ["The one-variable integrate-and-fire cell already fires regularly. It needs nothing extra for that.", "", "The integrate-and-fire cell already has a rheobase. It comes from the leak and the threshold."]},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "kind": "step", "step": "predict_ib", "options": 3, "correct": 0, "option_texts": ["The first two come close together, then the rest are spaced out.", "Nothing, they are evenly spaced.", "There are no spikes."], "option_why": ["", "Even spacing is what a regular-spiking cell does. This cell's reset values give its slow variable a different start.", "550 pA is a strong push for this cell. It fires, and the question is how the spikes are spaced."]},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["voltage", "recovery", "input"], "option_why": ["V is the voltage. U is a second, slower variable that pulls the voltage back after spikes.", "", "The input is the current I. U is a variable inside the cell that changes slowly."]},
{"file": "tutorial/u02_idealized_neurons/t02_10_izhikevich_model/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["the spike threshold", "a cut-off that triggers the reset", "the resting voltage"], "option_why": ["The spike starts earlier, when the voltage runs away by itself. V_peak only marks where the model stops the climb.", "", "Rest is far below V_peak, near -60 to -70 mV. V_peak sits at the top of a spike."]},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "kind": "step", "step": "predict_dt1", "options": 3, "correct": 1, "option_texts": ["About 100 ms", "Less than 5 ms", "The cell stops firing"], "option_why": ["A bigger step does not move spikes by the step factor. Each reset puts the cell back in nearly the same state.", "", "A coarse step blurs the spike shape a little. It does not stop a strongly driven cell from firing."]},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["40 ms", "4 ms", "0 ms"], "option_why": ["That is a factor of ten too much. The sixth spike moves only slightly.", "", "A bigger step always changes the result a little. The sixth spike does move, just not far."]},
{"file": "tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/lesson.json", "kind": "quiz", "quiz": 1, "options": 2, "correct": 1, "option_texts": ["the dynamics", "only the plot"], "option_why": ["Padding is done after the simulation, for drawing. The equations and spike times stay exactly the same.", ""]},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["25 percent", "2.5 percent", "0.025 percent"], "option_why": ["This forgets to turn 25 per second into a chance per millisecond. One second has a thousand milliseconds.", "", "0.025 is already the chance itself. Writing it as a percent multiplies it by a hundred."]},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["0", "1", "10"], "option_why": ["A CV of 0 means a perfect clock. Random spikes have very uneven gaps, from tiny to long.", "", "A CV this large needs huge, rare gaps. Random spikes are uneven, but not that extreme."]},
{"file": "tutorial/u02_idealized_neurons/t02_12_poisson_trains/lesson.json", "kind": "quiz", "quiz": 2, "options": 3, "correct": 1, "option_texts": ["0.5", "0.94", "1.5"], "option_why": ["A 2 ms dead time is short next to the average gap. It trims only the shortest gaps, so the CV drops a little.", "", "A dead time makes firing more regular, not less. It can only push the CV below that of random spikes."]},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/lesson.json", "kind": "quiz", "quiz": 0, "options": 3, "correct": 1, "option_texts": ["2", "10", "-10"], "option_why": ["2 is the input term alone. At the fixed point the decay -v/5 must cancel it.", "", "The sign flipped. The input pushes v up until the decay balances it, so the value is positive."]},
{"file": "tutorial/u02_idealized_neurons/t02_13_linear_ode/lesson.json", "kind": "quiz", "quiz": 1, "options": 3, "correct": 1, "option_texts": ["2", "5", "10"], "option_why": ["2 is the input term, which sets the end value, not the speed. The time constant comes from the decay term alone.", "", "10 is the fixed point, where v settles. The time constant says how fast it gets there."]}
]
```

## Appendix B: `tutorial/schema/tools/backlog3.py` (write exactly this content)

Tested while planning on a copy of the repository: `whys` on all 26 files, `practice` for the 4 ids, `note` for the 3
files, `pins` with a sample log, `backlog` (349 questions, 674 wrong options) and `verify` (ok).

```python
#!/usr/bin/env python3
"""Backlog 3 content tool (docs/plans/backlog-3-lessonfeatures.md). Run from the repository root.

  whys FILE        add option_why from backlog3_option_why.json to one lesson.json or practice.json
                   (practice.json items whose options and answer equal lesson.json's get lesson.json's whys)
  note FILE        add the "note" of an existing practice.json (t01_01, t01_05, t01_07)
  practice ID      write tutorial/<unit>/<ID>/practice.json from the current lesson.json (t02_04_rc_battery,
                   t02_09_units_limits, t02_12_poisson_trains, t03_10_hebb_ltp); refuses to overwrite
  pins LOG         fill the empty "pins" of practice.json files from "practice pin <id>: {...}" lines of LOG
  backlog          write docs/usability/backlog-option-why.md
  verify BACKUP    every lesson.json / practice.json under tutorial/ equals its copy under BACKUP except for the
                   option_why fields, the practice "note" and the four new practice.json files

Every write is atomic (temp file + os.replace) and each command touches at most one file, except pins/backlog.
Exit code 0 = done (or nothing to do), 1 = refused (message on stderr).
"""
import copy
import glob
import json
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "backlog3_option_why.json")


def die(msg):
    sys.stderr.write("backlog3: " + msg + "\n")
    sys.exit(1)


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write_atomic(path, text):
    d = os.path.dirname(os.path.abspath(path))
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".b3-", suffix=".tmp")
    with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    json.loads(read(tmp))  # never leave a broken file behind
    os.replace(tmp, path)


def dump(obj, ensure_ascii):
    return json.dumps(obj, indent=2, ensure_ascii=ensure_ascii) + "\n"


def roundtrip_mode(text):
    """ensure_ascii value with which json.dumps(indent=2) reproduces text exactly, or None."""
    obj = json.loads(text)
    for ea in (False, True):
        if dump(obj, ea) == text:
            return ea
    return None


def lesson_of(obj, path):
    return obj["lesson"] if path.endswith("practice.json") else obj


# ---------------------------------------------------------------- option_why

def item_target(lesson, e):
    """(options, correct, dict that gets option_why) of entry e in a lesson object."""
    if e["kind"] == "step":
        st = [s for s in lesson["steps"] if s["id"] == e["step"]]
        if len(st) != 1:
            die(f"{e['file']}: step {e['step']} found {len(st)} times")
        b = st[0]["body"]
        if b.get("type") != "prediction" or b["answer"].get("kind") != "choice":
            die(f"{e['file']}: step {e['step']} is not a choice prediction")
        return b["answer"]["options"], b["answer"]["correct"], b
    q = lesson.get("quiz", [])
    if e["quiz"] >= len(q):
        die(f"{e['file']}: no quiz question #{e['quiz']}")
    return q[e["quiz"]]["options"], q[e["quiz"]]["correct"], q[e["quiz"]]


def find_item(lesson, e):
    """(options, correct) of entry e in a lesson object, or None when the item is missing or not a choice."""
    if e["kind"] == "step":
        st = [s for s in lesson["steps"] if s["id"] == e["step"]]
        if len(st) != 1 or st[0]["body"].get("type") != "prediction" or st[0]["body"]["answer"].get("kind") != "choice":
            return None
        return st[0]["body"]["answer"]["options"], st[0]["body"]["answer"]["correct"]
    q = lesson.get("quiz", [])
    return (q[e["quiz"]]["options"], q[e["quiz"]]["correct"]) if e["quiz"] < len(q) else None


def entries_for(path):
    data = json.loads(read(DATA))
    mine = [e for e in data if e["file"] == path]
    if path.endswith("practice.json"):
        lp = path[: -len("practice.json")] + "lesson.json"
        base = json.loads(read(lp))
        prac = json.loads(read(path))["lesson"]
        explicit = {(e["kind"], e.get("step"), e.get("quiz")) for e in mine}
        for e in [x for x in data if x["file"] == lp]:
            key = (e["kind"], e.get("step"), e.get("quiz"))
            if key in explicit:
                continue
            a, b = find_item(base, e), find_item(prac, e)
            if a is not None and b is not None and a == b:
                mine.append(dict(e, file=path))
    return mine


def check_entry(lesson, e):
    opts, corr, tgt = item_target(lesson, e)
    if opts != e.get("option_texts", opts):
        sys.stderr.write(f"WORDING CHANGED {e['file']} {e['kind']} {e.get('step', e.get('quiz'))}: now {opts}, planned for "
                         f"{e['option_texts']}; check that every option_why still fits its option\n")
    if len(opts) != e["options"] or corr != e["correct"]:
        die(f"{e['file']} {e['kind']} {e.get('step', e.get('quiz'))}: has {len(opts)} options, correct {corr}; "
            f"the plan expects {e['options']} and {e['correct']} (option order or answer changed: stop)")
    w = e["option_why"]
    if len(w) != len(opts) or any((k == corr) != (not w[k].strip()) for k in range(len(w))):
        die(f"{e['file']}: bad option_why shape in the data file")
    return tgt


def text_insert(text, e, why):
    """Insert "option_why" after the explanation (step) or why (quiz) literal; keeps hand formatting."""
    obj = json.loads(text)
    lesson = lesson_of(obj, e["file"])
    _, _, tgt = item_target(lesson, e)
    if e["kind"] == "step":
        anchors = ['"id": ' + json.dumps(e["step"], ensure_ascii=ea) for ea in (False, True)]
        key, val = "explanation", tgt["explanation"]
    else:
        anchors = ['"question": ' + json.dumps(tgt["question"], ensure_ascii=ea) for ea in (False, True)]
        key, val = "why", tgt["why"]
    start = -1
    for a in anchors:
        if text.count(a) == 1:
            start = text.index(a)
            break
    if start < 0:
        die(f"{e['file']}: anchor for {key} not found exactly once")
    lit_pos, lit = -1, None
    for ea in (False, True):
        cand = '"' + key + '": ' + json.dumps(val, ensure_ascii=ea)
        p = text.find(cand, start)
        if p >= 0 and (lit_pos < 0 or p < lit_pos):
            lit_pos, lit = p, cand
    if lit_pos < 0:
        die(f"{e['file']}: {key} literal not found after its anchor")
    end = lit_pos + len(lit)
    line_start = text.rfind("\n", 0, lit_pos) + 1
    indent = re.match(r"[ \t]*", text[line_start:]).group(0)
    payload = '"option_why": ' + json.dumps(why, ensure_ascii=False)
    rest = text[end:]
    if re.match(r"[ \t]*\n", rest):
        new = text[:end] + ",\n" + indent + payload + rest
    else:
        new = text[:end] + ", " + payload + rest
    return new


def cmd_whys(path):
    text = read(path)
    obj = json.loads(text)
    entries = entries_for(path)
    if not entries:
        die(f"{path}: no option_why entries for this file")
    want = copy.deepcopy(obj)
    todo = []
    for e in entries:
        tgt = check_entry(lesson_of(want, path), e)
        if "option_why" in tgt:
            if tgt["option_why"] != e["option_why"]:
                die(f"{path}: {e['kind']} {e.get('step', e.get('quiz'))} already has a different option_why")
            continue
        tgt["option_why"] = e["option_why"]
        todo.append(e)
    if not todo:
        print(f"ok {path}: nothing to do")
        return
    mode = roundtrip_mode(text)
    if mode is not None:
        new = dump(want, mode)
    else:
        new = text
        for e in todo:
            new = text_insert(new, e, e["option_why"])
    if json.loads(new) != want:
        die(f"{path}: the edited file does not equal the expected object (nothing written)")
    write_atomic(path, new)
    print(f"ok {path}: {len(todo)} option_why added")


# ---------------------------------------------------------------- practice versions

NOTES = {
    "t01_01_computing_element": "What differs: the cells are simple model neurons, so each spike is a reset at the threshold, not a tall voltage peak.",
    "t01_05_columns_maps": "What differs: the 3,560-cell column is described, not run, because the built-in engine would be too slow for it.",
    "t01_07_learning_memory": "What differs: the memory made of rate-based synapses is described, not run, because the built-in engine has no such synapse.",
    "t02_04_rc_battery": "What differs: at the end a model neuron that never fires plays the RC circuit, and it starts above its target at -65 mV.",
    "t02_09_units_limits": "What differs: the bursting and chattering cells are described, not run, and the last check shows the simple cell's even rhythm instead.",
    "t02_12_poisson_trains": "What differs: the trains with a dead time or a changing rate are described, not run. The built-in engine has only the plain random source.",
    "t03_10_hebb_ltp": "What differs: the synapse weights cannot be recorded here, so the step that plots them is described, not run.",
}

ABOUT = ("Practice version of {short} for the built-in engine (bionet-ref, builtin components only). The app plays it "
         "instead of lesson.json when the full (Julia) engine is not running. Same step ids as lesson.json, so the reader "
         "anchors and meta.json apply; {what}. Pins measured on bionet-ref (app test "
         "tutorial::practice::tests::practice_variants_play_on_ref). Made from lesson.json by "
         "tutorial/schema/tools/backlog3.py (backlog 3).")


def lesson_dir(short):
    d = glob.glob(f"tutorial/u0*/{short}")
    if len(d) != 1:
        die(f"{short}: lesson folder found {len(d)} times")
    return d[0]


def steps(L):
    return {s["id"]: s for s in L["steps"]}


def to_narrative(s, title, text):
    assert s["body"]["type"] in ("checkpoint", "manipulation"), s["id"]
    sid = s["id"]
    s.clear()
    s.update({"id": sid, "title": title, "controls": {}, "body": {"type": "narrative", "text": text}})


def q(metric, pop, t0, t1, state=None):
    d = {"metric": metric, "pop": pop, "window": {"t_start_ms": t0, "t_end_ms": t1}}
    if state:
        d["state"] = state
    return d


def tr_at(pop, t, value, tol):
    return {"kind": "metric", "query": {"metric": "trace_at", "pop": pop, "t_ms": t}, "test": {"op": "approx", "value": value, "tol": tol}}


def p_t02_04(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.lif"]
    pops = {p["id"]: p for p in L["network"]["pops"]}
    assert pops["rc"]["component"] == "book.rc_circuit"
    pops["rc"]["component"] = "bionet.lif"
    pops["rc"]["params"] = [["tau_m", 3.6], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", 20.0], ["t_ref", 2.0], ["i_e", -694.4444]]
    S = steps(L)
    b = S["predict_above"]["body"]
    assert b["type"] == "prediction" and b["answer"]["kind"] == "numeric"
    b["prompt"] = ("Back to the battery idea, with the cell called rc. Its time constant is 3.6 ms. It starts at -65 mV, but a "
                   "negative input pulls it toward -75 mV. So it starts above its target. Where is it after 3.6 ms, in mV?")
    b["answer"] = {"kind": "numeric", "value": -71.32, "tol": 0.3, "unit": "mV"}
    b["explanation"] = "It falls toward -75 mV and covers 63 percent of the 10 mV gap. V = -75 + 10 x e^-1 = -71.32 mV."
    sa = S["start_above"]
    c = sa["body"]
    assert c["type"] == "checkpoint"
    sa["controls"] = {"visible": [{"pop": "rc", "name": "tau_m"}, {"pop": "rc", "name": "i_e"}]}
    c["conditions"] = [{"query": q("v_max", "rc", 0.0, 20.0, "v"), "test": {"op": "between", "lo": -65.5, "hi": -64.9}}]
    c["on_fail"] = "Starting at -65 mV and heading for -75 mV, the voltage at 3.6 ms should be -71.32 mV."
    c["explanation"] = "The voltage falls from -65 toward -75 mV. The same rule holds from any start: it covers 63 percent of the remaining gap each tau."
    sa["extra_conditions"] = [tr_at("rc", 3.6, -71.321, 0.01), tr_at("rc", 18.0, -74.933, 0.005)]
    return "the RC circuit of predict_above and start_above is a bionet.lif cell (v_th 20 mV, never fires) that starts at -65 mV and relaxes to -75 mV"


def p_t02_09(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.lif"]
    L["network"]["pops"] = [p for p in L["network"]["pops"] if p["id"] == "cell"]
    L["record"]["probes"] = [p for p in L["record"]["probes"] if p["pop"] == "cell"]
    L["layout"] = {k: v for k, v in L["layout"].items() if k == "cell"}
    S = steps(L)
    pp = S["predict_patterns"]
    b = pp["body"]
    assert b["type"] == "prediction" and b["answer"]["kind"] == "choice"
    b["observe"] = []
    b["explanation"] = "The chattering cell. Its fast groups pack in far more spikes. The full engine runs these three cells. This practice version only describes them."
    pp.pop("extra_observe", None)
    pp["instruments"] = [{"kind": "trace", "traces": [{"pop": "cell", "state": "v"}]}]
    t = S["teaser_patterns"]
    tb = t["body"]
    assert tb["type"] == "checkpoint"
    t["controls"] = {}
    t["setup"] = [{"pop": "cell", "name": "v_th", "value": -50.0}]
    t.pop("extra_conditions", None)
    t["instruments"] = [{"kind": "trace", "traces": [{"pop": "cell", "state": "v"}]}]
    tb["conditions"] = [
        {"query": q("spike_count", "cell", 0.0, 300.0), "test": {"op": "between", "lo": 6.0, "hi": 8.0}},
        {"query": q("isi_cv", "cell", 0.0, 300.0), "test": {"op": "le", "value": 0.01}},
    ]
    tb["on_fail"] = "The integrate-and-fire cell should fire about 7 evenly spaced spikes in 300 ms."
    tb["explanation"] = ("One variable and a steady push give a perfect clock: every gap between spikes is the same. Bursts and "
                         "chattering need a second, slow variable, like the Izhikevich cells of the full engine.")
    return "the three Izhikevich cells are left out; predict_patterns keeps its question without a run, and teaser_patterns runs the integrate-and-fire cell with its threshold at -50 mV"


REFR = ("Real neurons cannot fire twice within about 2 ms. So the coin rule gets one more step: after a spike, skip the coin "
        "for 2 ms. The built-in engine has no spike source with such a dead time, so this step is described here instead of "
        "run. With the full engine, 20 trains at 30 Hz show it. Their histogram is empty below 2 ms. The rate stays at 30 Hz, "
        "but the CV drops from 1 to about 0.94.")
INHOM = ("Real input rates change over time. Then the chance in each step is r(t) x dt. The built-in engine has no source "
         "with a changing rate, so this step is described here instead of run. With the full engine, the rate of 100 trains "
         "swings between 5 and 45 Hz twice a second. Spikes bunch up at the peaks, like a slow brain rhythm. On average the "
         "rate is still 25 Hz.")
WEIGHTS = ("With the full engine you can watch the 50 synaptic weights directly. Before the tetanus they all sit at 0.5 nS. "
           "During the burst they climb. Afterwards their mean is about 2.6 nS, and it stays there during the slow test input. "
           "The built-in engine cannot record weights, so this step is described here instead of run. The voltage check in the "
           "step before shows the same change from the outside.")


def p_t02_12(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.poisson"]
    L["network"]["pops"] = [p for p in L["network"]["pops"] if p["id"] == "trials"]
    L["layout"] = {k: v for k, v in L["layout"].items() if k == "trials"}
    S = steps(L)
    to_narrative(S["refractory_poisson"], S["refractory_poisson"]["title"], REFR)
    to_narrative(S["inhomogeneous"], S["inhomogeneous"]["title"], INHOM)
    return "refractory_poisson (book.poisson_ref) and inhomogeneous (book.poisson_inhom) are told as narratives"


def p_t03_10(L):
    assert L.pop("engine") == "julia"
    assert L["record"].pop("proj_probes")
    S = steps(L)
    to_narrative(S["tetanus_weights"], "The weights themselves", WEIGHTS)
    return "no projection probes; tetanus_weights (it plots the weights) is told as a narrative"


PRACTICE = {"t02_04_rc_battery": p_t02_04, "t02_09_units_limits": p_t02_09, "t02_12_poisson_trains": p_t02_12, "t03_10_hebb_ltp": p_t03_10}


def cmd_practice(short):
    if short not in PRACTICE:
        die(f"{short}: not one of {sorted(PRACTICE)}")
    d = lesson_dir(short)
    out = os.path.join(d, "practice.json")
    if os.path.exists(out):
        die(f"{out} exists; delete it first to rebuild it")
    L = json.loads(read(os.path.join(d, "lesson.json")))
    ids = [s["id"] for s in L["steps"]]
    what = PRACTICE[short](L)
    if [s["id"] for s in L["steps"]] != ids:
        die(f"{short}: step ids changed")
    obj = {"about": ABOUT.format(short=short.split("_")[0], what=what), "note": NOTES[short], "lesson": L, "pins": []}
    write_atomic(out, dump(obj, False))
    print(f"ok {out}")


def cmd_note(path):
    short = os.path.basename(os.path.dirname(path))
    if short not in ("t01_01_computing_element", "t01_05_columns_maps", "t01_07_learning_memory"):
        die(f"{path}: note is only for the three existing practice files")
    text = read(path)
    obj = json.loads(text)
    if obj.get("note") == NOTES[short]:
        print(f"ok {path}: nothing to do")
        return
    if "note" in obj:
        die(f"{path}: has a different note")
    mode = roundtrip_mode(text)
    if mode is None:
        die(f"{path}: not in indent-2 form; edit it by hand: add \"note\" after \"about\"")
    new = {}
    for k, v in obj.items():
        new[k] = v
        if k == "about":
            new["note"] = NOTES[short]
    write_atomic(path, dump(new, mode))
    print(f"ok {path}: note added")


def cmd_pins(log):
    pat = re.compile(r"practice pin (t\d\d_\d\d_[a-z0-9_]+): (\{.*\})\s*$")
    got = {}
    for line in read(log).splitlines():
        m = pat.search(line)
        if m:
            got.setdefault(m.group(1), []).append(m.group(2))
    if not got:
        die(f"{log}: no 'practice pin' lines")
    for short, rows in sorted(got.items()):
        path = os.path.join(lesson_dir(short), "practice.json")
        text = read(path)
        obj = json.loads(text)
        if obj.get("pins"):
            print(f"skip {path}: has pins")
            continue
        pins, nulls = [], []
        for r in rows:
            p = json.loads(r)
            if p["value"] is None:
                nulls.append(p["condition"])
                continue
            if p not in pins:
                pins.append(p)
        if nulls:
            die(f"{short}: conditions with no measured value: {nulls}")
        obj["pins"] = pins
        write_atomic(path, dump(obj, roundtrip_mode(text) if roundtrip_mode(text) is not None else False))
        print(f"ok {path}: {len(pins)} pins")


# ---------------------------------------------------------------- backlog and verify

def choice_items(L):
    out = []
    for s in L.get("steps", []):
        b = s["body"]
        if b.get("type") == "prediction" and b["answer"].get("kind") == "choice":
            out.append((f"step `{s['id']}`", len(b["answer"]["options"]) - 1, bool(b.get("option_why"))))
    for i, qq in enumerate(L.get("quiz", [])):
        out.append((f"quiz #{i}", len(qq["options"]) - 1, bool(qq.get("option_why"))))
    return out


GROUPS = [
    ("Course lessons, units 3 to 7", "tutorial/u0[3-7]*/*/lesson.json"),
    ("Practice versions (practice.json)", "tutorial/u0*/*/practice.json"),
    ("Extra labs (lessons/)", "lessons/*/lesson.json"),
    ("Game bosses", "game/bosses/*/lesson.json"),
    ("Game labs", "game/labs/*/lesson.json"),
]

RULE = """## The rule (the same as for units 0 to 2)

- Every choice prediction step and every quick-check (quiz) question gets `option_why`: one entry per option, in
  option order. The entry of the right option is `""`. Every wrong option gets one or two sentences that name the
  misconception that leads a student to pick it.
- At most 30 words per sentence and at most 12.5 words per sentence on average in each entry.
- An entry never contains the right option's text or any of its numbers, never starts with Right, Correct, Yes or
  Exactly, and never refers to the book, a figure or a page.
- Never change option order, answers, step ids or grading values. Numeric predictions have no options and get no
  `option_why`.
- Practice versions copy the entries of lesson.json when the question is the same; a changed question gets its own.
- Checked by `bionet-tutorial-check` `option_why_rules` (course lessons) and `bionet-lessons-check`
  `lab_option_why_rules` (extra labs); the shape is checked when a lesson loads (L015 quiz, L347 prediction).
"""


def cmd_backlog():
    lines = ["# Backlog: per-option \"why\" feedback (generated file)", "",
             "Generated by `python3 tutorial/schema/tools/backlog3.py backlog` from the lesson files. Do not edit it by hand;",
             "run the script again after adding `option_why` entries.", "", RULE, "## Counts", "",
             "| Group | Files | Questions left | Wrong options left |", "|---|---|---|---|"]
    detail = []
    tq = tw = 0
    for name, pat in GROUPS:
        files = sorted(glob.glob(pat))
        nq = nw = 0
        sec = []
        for f in files:
            obj = json.loads(read(f))
            L = obj["lesson"] if f.endswith("practice.json") else obj
            for place, wrong, done in choice_items(L):
                if not done:
                    nq += 1
                    nw += wrong
                    sec.append(f"- `{f}` {place} ({wrong} wrong option{'s' if wrong != 1 else ''})")
        lines.append(f"| {name} | {len(files)} | {nq} | {nw} |")
        tq += nq
        tw += nw
        detail += ["", f"### {name}", ""] + (sec or ["- none"])
    lines.append(f"| **Total** | | **{tq}** | **{tw}** |")
    lines += ["", "## Questions left"] + detail + [""]
    os.makedirs("docs/usability", exist_ok=True)
    write_atomic_md("docs/usability/backlog-option-why.md", "\n".join(lines))
    print(f"ok docs/usability/backlog-option-why.md: {tq} questions, {tw} wrong options left")


def write_atomic_md(path, text):
    d = os.path.dirname(os.path.abspath(path))
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".b3-", suffix=".tmp")
    with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    os.replace(tmp, path)


def strip_whys(o):
    if isinstance(o, dict):
        return {k: strip_whys(v) for k, v in o.items() if k != "option_why"}
    if isinstance(o, list):
        return [strip_whys(v) for v in o]
    return o


def cmd_verify(backup):
    bad = 0
    new_practice = {f"{lesson_dir(s)}/practice.json" for s in PRACTICE}
    for f in sorted(glob.glob("tutorial/u0*/*/lesson.json") + glob.glob("tutorial/u0*/*/practice.json")):
        b = os.path.join(backup, f)
        if f in new_practice:
            continue
        if not os.path.exists(b):
            print(f"NEW? {f}")
            bad += 1
            continue
        a, o = json.loads(read(f)), json.loads(read(b))
        if f.endswith("practice.json"):
            a.pop("note", None)
            a.pop("pins", None)
            o.pop("pins", None)
        if strip_whys(a) != strip_whys(o):
            print(f"CHANGED beyond option_why: {f}")
            bad += 1
    data = json.loads(read(DATA))
    for e in data:
        L = lesson_of(json.loads(read(e["file"])), e["file"])
        _, _, tgt = item_target(L, e)
        if tgt.get("option_why") != e["option_why"]:
            print(f"MISSING option_why: {e['file']} {e['kind']} {e.get('step', e.get('quiz'))}")
            bad += 1
    for f in sorted(glob.glob("tutorial/u0[012]*/*/lesson.json")):
        for place, wrong, done in choice_items(json.loads(read(f))):
            if not done:
                print(f"NO option_why: {f} {place}")
                bad += 1
    print("verify:", "ok" if bad == 0 else f"{bad} problems")
    sys.exit(1 if bad else 0)


def main():
    a = sys.argv[1:]
    if not a:
        die(__doc__)
    cmd = a[0]
    if cmd == "whys" and len(a) == 2:
        cmd_whys(a[1])
    elif cmd == "note" and len(a) == 2:
        cmd_note(a[1])
    elif cmd == "practice" and len(a) == 2:
        cmd_practice(a[1])
    elif cmd == "pins" and len(a) == 2:
        cmd_pins(a[1])
    elif cmd == "backlog" and len(a) == 1:
        cmd_backlog()
    elif cmd == "verify" and len(a) == 2:
        cmd_verify(a[1])
    else:
        die(__doc__)


if __name__ == "__main__":
    main()
```
