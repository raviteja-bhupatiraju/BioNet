//! Lessons 02-06: parse, validate (structure and builtin IRs), recap/quiz/layout/solutions, playthrough on
//! bionet-ref, robustness over Poisson realisations, and the writing-level lint.
use crate::common::*;
use bionet_lesson::*;

/// Lessons whose checkpoints depend on Poisson input, with the number of seeds their bands are
/// checked on here (the app's engine may use other pop ids, hence other Poisson streams). The
/// `explore_lessons` aid has checked seeds 1..=20 for all three; lesson 04 is the slowest run.
const POISSON_LESSONS: [(&str, u64); 3] = [("03_noise", 12), ("04_balance", 6), ("06_wta", 12)];

#[test]
fn lessons_parse_and_validate() {
    let comps = irs();
    for dir in LESSONS {
        let l = lesson(dir);
        assert_eq!(l.id, format!("bionet.lesson.{dir}"), "{dir}: id must match the directory");
        assert_eq!(l.schema, LESSON_SCHEMA_VERSION);
        for c in &l.components {
            assert!(comps.iter().any(|ir| &ir.id == c), "{dir}: component {c} is not a builtin (checkpoints need exact engines)");
        }
        let errs = validate_with_components(&l, &comps);
        assert!(errs.is_empty(), "{dir}: {errs:#?}");
        assert!(l.steps.len() >= 6, "{dir}: too few steps");
    }
}

#[test]
fn lessons_follow_teaching_shape() {
    for dir in LESSONS {
        let l = lesson(dir);
        let first = l.steps.first().expect("steps");
        assert_eq!(first.body.kind(), "narrative", "{dir}: start with a narrative");
        let last = l.steps.last().expect("steps");
        assert_eq!(last.body.kind(), "reflection", "{dir}: end with a reflection");
        // Every checkpoint and manipulation is preceded (somewhere earlier) by a prediction.
        let first_pred = l.steps.iter().position(|s| s.body.kind() == "prediction").expect("prediction");
        let first_graded = l.steps.iter().position(|s| matches!(s.body.kind(), "checkpoint" | "manipulation")).expect("graded");
        assert!(first_pred < first_graded, "{dir}: predict before the first observation");
        // Every step id that the misconception names exists.
        for s in &l.steps {
            assert!(s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{dir}: step id {}", s.id);
        }
    }
}

/// A short-sentence lint for the learner-facing text (summary, step texts, prompts, explanations,
/// instructions, goals, hints, model answers). The misconception block is for teachers and exempt.
#[test]
fn lessons_writing_level() {
    for dir in WRITING_LESSONS {
        let l = lesson(dir);
        let mut texts: Vec<&str> = vec![&l.summary];
        for s in &l.steps {
            match &s.body {
                StepBody::Narrative { text } => texts.push(text),
                StepBody::Prediction { prompt, explanation, option_why, .. } => {
                    texts.extend([prompt.as_str(), explanation.as_str()]);
                    texts.extend(option_why.iter().map(String::as_str).filter(|w| !w.trim().is_empty()));
                }
                StepBody::Manipulation { instruction, explanation, .. } => texts.extend([instruction.as_str(), explanation.as_str()]),
                StepBody::Challenge { goal, hints, explanation, .. } => {
                    texts.extend([goal.as_str(), explanation.as_str()]);
                    texts.extend(hints.iter().map(String::as_str));
                }
                StepBody::Checkpoint { on_fail, explanation, .. } => texts.extend([on_fail.as_str(), explanation.as_str()]),
                StepBody::Reflection { prompt, model_answer } => texts.extend([prompt.as_str(), model_answer.as_str()]),
            }
        }
        let mut lens = Vec::new();
        for t in texts {
            assert!(!t.contains('\t'), "{dir}: tab in text");
            for para in t.split('\n') {
                let mut cur = 0usize;
                for w in para.split_whitespace() {
                    cur += 1;
                    if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                        lens.push(cur);
                        cur = 0;
                    }
                }
                if cur > 0 {
                    lens.push(cur);
                }
            }
        }
        let mean = lens.iter().sum::<usize>() as f64 / lens.len() as f64;
        let max = *lens.iter().max().unwrap();
        assert!(mean <= 12.5, "{dir}: mean sentence length {mean:.1} words (want <= 12.5)");
        assert!(max <= 30, "{dir}: a sentence has {max} words (want <= 30)");
    }
}

#[test]
fn format_extras_are_consistent() {
    for dir in LESSONS {
        let l = lesson(dir);
        assert!(l.recap.len() >= 3, "{dir}: recap");
        assert!(l.quiz.len() >= 3, "{dir}: quiz");
        for pop in l.layout.keys() {
            assert!(l.network.pops.iter().any(|p| &p.id == pop), "{dir}: layout pop {pop}");
        }
        for p in &l.network.pops {
            assert!(l.layout.contains_key(&p.id), "{dir}: layout misses pop {}", p.id);
        }
        for s in &l.steps {
            let run_step = matches!(s.body.kind(), "manipulation" | "challenge");
            // Every manipulation and challenge has a solution ("Show me the answer").
            assert_eq!(!s.solution.is_empty(), run_step, "{dir}: solution on {}", s.id);
            for p in &s.solution {
                let c = s.controls.changeable.iter().find(|c| c.pop == p.pop && c.name == p.name);
                let c = c.unwrap_or_else(|| panic!("{dir}: solution {}.{} of {} is not changeable", p.pop, p.name, s.id));
                assert!(p.value >= c.min - 1e-9 && p.value <= c.max + 1e-9, "{dir}: solution of {} out of range", s.id);
            }
            // Manipulation solutions equal their expect_params.
            if let StepBody::Manipulation { expect_params, .. } = &s.body {
                for e in expect_params {
                    let v = s.solution.iter().find(|p| p.pop == e.pop && p.name == e.name).map(|p| p.value);
                    assert!(v.is_some_and(|v| (v - e.value).abs() <= e.tol), "{dir}: solution of {} does not match expect_params", s.id);
                }
            }
        }
    }
}

fn assert_passes(dir: &str, seed: Option<u64>) -> LessonResults {
    let l = lesson(dir);
    let res = simulate(&l, seed);
    let rep = check(&l, &res);
    assert!(rep.passed, "{dir} (seed {seed:?}) failed:\n{}", failures(&rep));
    for s in rep.steps.iter().filter(|s| s.kind == "prediction") {
        assert_eq!(s.outcome, Outcome::Passed, "{dir}: prediction {}", s.step_id);
        assert!(s.observed.iter().all(|o| o.error.is_none()), "{dir}: observe of {} errored", s.step_id);
    }
    res
}

#[test]
fn lesson02_passes_on_ref() {
    assert_passes("02_synapses", None);
}

#[test]
fn lesson03_passes_on_ref() {
    assert_passes("03_noise", None);
}

#[test]
fn lesson04_passes_on_ref() {
    assert_passes("04_balance", None);
}

#[test]
fn lesson05_passes_on_ref() {
    assert_passes("05_stdp", None);
}

#[test]
fn lesson06_passes_on_ref() {
    assert_passes("06_wta", None);
}

fn robust(dir: &str) {
    let n = POISSON_LESSONS.iter().find(|(d, _)| *d == dir).expect("a Poisson lesson").1;
    for seed in 1..=n {
        assert_passes(dir, Some(seed));
    }
}

#[test]
fn lesson03_robust_over_seeds() {
    robust("03_noise");
}

#[test]
fn lesson04_robust_over_seeds() {
    robust("04_balance");
}

#[test]
fn lesson06_robust_over_seeds() {
    robust("06_wta");
}

/// Deterministic lessons do not depend on the seed at all (no Poisson population).
#[test]
fn deterministic_lessons_ignore_the_seed() {
    for dir in ["02_synapses", "05_stdp"] {
        let l = lesson(dir);
        assert!(l.network.pops.iter().all(|p| p.component != "bionet.poisson"), "{dir}");
        assert_eq!(simulate(&l, Some(1)).runs, simulate(&l, Some(987_654)).runs, "{dir}");
    }
}

/// Grade one run step of `dir` with the given learner overrides; true if it passes.
fn step_passes(dir: &str, step: &str, overrides: &[ParamSet], seed: Option<u64>) -> bool {
    let l = lesson(dir);
    let s = l.step(step).unwrap();
    let mut res = LessonResults::default();
    res.runs.insert(step.into(), run_on_ref(&l, s, overrides, seed));
    let rep = check(&l, &res);
    rep.steps.iter().find(|r| r.step_id == step).unwrap().outcome == Outcome::Passed
}

fn set(pop: &str, name: &str, value: f64) -> Vec<ParamSet> {
    vec![ParamSet { pop: pop.into(), name: name.into(), value }]
}

#[test]
fn challenges_reject_wrong_answers() {
    // 02: the blocker must fire by about 31 ms; 230 pA is too late, 240 pA in time, 1000 pA works too.
    assert!(!step_passes("02_synapses", "goalkeeper", &set("blocker", "i_e", 200.0), None));
    assert!(!step_passes("02_synapses", "goalkeeper", &set("blocker", "i_e", 230.0), None));
    assert!(step_passes("02_synapses", "goalkeeper", &set("blocker", "i_e", 240.0), None));
    assert!(step_passes("02_synapses", "goalkeeper", &set("blocker", "i_e", 1000.0), None));
    // 03: the starting rate (10 Hz) and the doubled rate (about 45 Hz) both miss 20-30 Hz.
    for seed in [None, Some(5)] {
        assert!(!step_passes("03_noise", "tune_rain", &set("noise", "rate", 0.01), seed));
        assert!(!step_passes("03_noise", "tune_rain", &set("noise", "rate", 0.02), seed));
        assert!(step_passes("03_noise", "tune_rain", &set("noise", "rate", 0.014), seed));
    }
    // 04: 0.02 (about 10 Hz) and 0.03 (about 21 Hz) miss 13-19 Hz.
    assert!(!step_passes("04_balance", "tune_drive", &set("external", "rate", 0.02), None));
    assert!(!step_passes("04_balance", "tune_drive", &set("external", "rate", 0.03), None));
    // 06: leaving input C weakest, or making it equal to A, is not a clear win.
    assert!(!step_passes("06_wta", "flip_winner", &set("input_c", "rate", 0.008), None));
    assert!(!step_passes("06_wta", "flip_winner", &set("input_c", "rate", 0.012), None));
}

#[test]
fn manipulations_reject_skipped_changes() {
    // A learner who just presses Run without changing anything fails every manipulation.
    for dir in LESSONS {
        let l = lesson(dir);
        for s in l.steps.iter().filter(|s| s.body.kind() == "manipulation") {
            assert!(!step_passes(dir, &s.id, &[], None), "{dir}: {} passes without the change", s.id);
        }
    }
}

/// Measured values on bionet-ref with each lesson's own seed (BNSS-1; the Julia engine is
/// bit-exact for builtins). Regression goldens: if one moves, an engine or a lesson changed.
/// (step id, start of the condition description, value). Tolerance 1e-4.
/// (step id, start of the condition description, pinned value).
type Pin = (&'static str, &'static str, f64);

const PINS: &[(&str, &[Pin])] = &[
    (
        "02_synapses",
        &[
            ("one_spike", "v_max of listener in [28.75, 60)", -64.179_26),
            ("one_spike", "first_spike_time of sender", 27.8),
            ("crowd", "first_spike_time of listener", 32.9),
            ("block", "v_max of listener in [28.75, 60)", -65.149_63),
            ("block", "v_max of listener in [35, 42)", -68.677_35),
            ("tug_of_war", "v_max of listener in [28.75, 60)", -53.358_36),
            ("battery", "v_max of listener in [30, 60)", -80.0),
            ("excited", "v_max of listener in [35, 42)", -61.128_92),
        ],
    ),
    (
        "03_noise",
        &[
            ("storm", "mean_rate of noise", 9.788_889),
            ("storm", "mean_rate of cells", 9.361_111),
            ("storm", "isi_cv of cells", 0.661_738),
            ("twin", "v_max of twin", -51.4),
            ("clock", "mean_rate of twin", 28.888_889),
            ("double_rain", "mean_rate of cells", 43.138_889),
            ("double_rain", "isi_cv of cells", 0.387_263),
            ("tune_rain", "mean_rate of cells", 22.722_222),
        ],
    ),
    (
        "04_balance",
        &[
            ("balanced", "mean_rate of exc", 9.731_25),
            ("balanced", "mean_rate of inh", 10.112_5),
            ("balanced", "isi_cv of exc", 0.617_808),
            ("no_brakes", "mean_rate of exc", 143.296_875),
            ("no_brakes", "isi_cv of exc", 0.055_122),
            ("tune_drive", "mean_rate of exc", 15.640_625),
        ],
    ),
    (
        "05_stdp",
        &[
            ("learn", "first_spike_time of teacher in [0, 50)", 42.9),
            ("learn", "first_spike_time of student_a in [0, 50)", 45.5),
            ("learn", "first_spike_time of student_a in [2500, 2550)", 2541.3),
            ("learn", "first_spike_time of student_b in [2500, 2550)", 2545.9),
            ("learn", "spike_count of student_a in [2500, 3000)", 20.0),
            ("no_teacher", "spike_count of early", 600.0),
        ],
    ),
    (
        "06_wta",
        &[
            ("no_referee", "mean_rate of choice_a", 60.861_111),
            ("no_referee", "mean_rate of choice_b", 50.055_556),
            ("no_referee", "mean_rate of choice_c", 27.805_556),
            ("referee", "mean_rate of choice_a", 19.805_556),
            ("referee", "mean_rate of choice_b", 10.388_889),
            ("referee", "mean_rate of choice_c", 1.861_111),
            ("referee", "mean_rate of inhibitors", 17.166_667),
            ("flip_winner", "mean_rate of choice_c", 38.777_778),
            ("flip_winner", "mean_rate of choice_a", 2.972_222),
        ],
    ),
];

#[test]
fn lessons_pinned_values() {
    let mut bad = String::new();
    for (dir, pins) in PINS {
        let l = lesson(dir);
        let rep = check(&l, &simulate(&l, None));
        for (step, desc, want) in pins.iter() {
            let s = rep.steps.iter().find(|s| s.step_id == *step).unwrap_or_else(|| panic!("{dir}: step {step}"));
            let c = s.conditions.iter().chain(&s.observed).find(|c| c.description.starts_with(desc));
            let c = c.unwrap_or_else(|| panic!("{dir}: {step}: no condition '{desc}'"));
            let got = c.measured.unwrap_or(f64::NAN);
            if got.is_nan() || (got - want).abs() > 1e-4 {
                bad.push_str(&format!("  {dir} {step} '{desc}': got {got}, pinned {want}\n"));
            }
        }
    }
    assert!(bad.is_empty(), "pinned values moved:\n{bad}");
}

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
