//! Boss and stub-lab lessons (game/bosses/*, game/labs/*): parse and validate, play the
//! reference learner on bionet-ref (engine any) or the Julia engine, pinned values, and the
//! "reference earns three stars" rule (docs/plans/game.md §7, §16.1).
use crate::common::*;
use crate::structure::{game, is_run_step};
use bionet_game_check::data::{NodeKind, World};
use bionet_game_check::repo::{self, LessonDir};
use bionet_game_check::score::{self, Attempt, StarMeta};
use bionet_host::EngineClient;
use bionet_lesson::*;
use bionet_tutorial_check::data::{self, Meta, Tier};
use bionet_tutorial_check::repo::Components;
use bionet_tutorial_check::run_julia::{self, JuliaExecutor};
use bionet_tutorial_check::run_ref::{self, RefExecutor};
use std::collections::BTreeMap;

fn dirs() -> Vec<LessonDir> {
    repo::lesson_dirs_filtered(&root())
}

/// The world node of a boss/lab lesson id.
fn node_of<'a>(worlds: &'a [World], id: &str) -> Option<&'a bionet_game_check::data::Node> {
    worlds.iter().flat_map(|w| w.nodes.iter()).find(|n| n.id == id)
}

#[test]
fn bosses_and_labs_validate() {
    let mut p = Problems::default();
    let r = root();
    let comps = Components::load(&r).unwrap_or_else(|e| panic!("{e}"));
    let g = game();
    let builtins: Vec<String> = bionet_ref::builtin::all().into_iter().map(|c| c.id).collect();
    for d in dirs() {
        let id = d.expected_id();
        let (lesson, meta) = match (d.lesson(), d.meta()) {
            (Ok(l), Ok(m)) => (l, m),
            (a, b) => {
                p.push(format!("{}: {:?} {:?}", d.short, a.err(), b.err()));
                continue;
            }
        };
        p.check(lesson.id == id, || format!("{}: lesson id {} must be {id}", d.short, lesson.id));
        p.check(lesson.schema == LESSON_SCHEMA_VERSION, || format!("{id}: schema"));
        p.check(meta.schema == 1 && meta.lesson == lesson.id, || format!("{id}: meta.json schema 1 and lesson = id"));
        p.check(node_of(&g.worlds, &id).is_some_and(|n| matches!(n.kind, NodeKind::Boss | NodeKind::Lab)), || format!("{id}: not a boss or lab node of any world"));
        match meta.tier {
            Tier::R0 => {
                p.check(lesson.engine == Engine::Any, || format!("{id}: tier R0 runs on bionet-ref: omit engine"));
                p.check(lesson.components.iter().all(|c| builtins.contains(c)), || format!("{id}: tier R0 uses builtins only"));
            }
            Tier::R0j => {
                p.check(lesson.engine == Engine::Julia, || format!("{id}: tier R0j needs engine julia"));
                for c in &lesson.components {
                    p.check(comps.has(c), || format!("{id}: component {c} not in components/"));
                }
            }
            Tier::Needs => p.check(!meta.needs.is_empty(), || format!("{id}: tier needs without lanes")),
        }
        match comps.irs_for(&lesson) {
            Ok(irs) => {
                let errs = validate_with_components(&lesson, &irs);
                p.check(errs.is_empty(), || format!("{id}: {}", errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; ")));
            }
            Err(e) if meta.tier == Tier::Needs => eprintln!("{id}: not validated against components yet ({e})"),
            Err(e) => p.push(format!("{id}: {e}")),
        }
        p.check(lesson.book.as_ref().is_some_and(|b| !b.pages.is_empty()), || format!("{id}: lesson.book with pages is required"));
        // teaching shape (§7: briefing, predict, missions, proof, debrief)
        let kinds: Vec<&str> = lesson.steps.iter().map(|s| s.body.kind()).collect();
        p.check(kinds.first() == Some(&"narrative"), || format!("{id}: first step is the briefing (narrative)"));
        p.check(kinds.last() == Some(&"reflection"), || format!("{id}: last step is the debrief (reflection)"));
        let first_pred = kinds.iter().position(|k| *k == "prediction");
        let first_graded = kinds.iter().position(|k| matches!(*k, "checkpoint" | "manipulation" | "challenge"));
        p.check(first_pred.is_some() && first_graded.is_none_or(|g| first_pred.unwrap() < g), || format!("{id}: a prediction comes before the first graded step"));
        p.check(!lesson.misconception.statement.trim().is_empty(), || format!("{id}: misconception required"));
        p.check(lesson.recap.len() >= 3, || format!("{id}: recap needs >= 3 items"));
        if d.group == "bosses" && d.short.starts_with("finale") {
            // §7: four cases, each a choice prediction followed by a checkpoint run
            p.check(lesson.quiz.len() == 3, || format!("{id}: a boss has a 3-question quiz"));
            let cases = lesson.steps.windows(2).filter(|w| matches!(w[0].body, StepBody::Prediction { answer: Answer::Choice { .. }, .. }) && matches!(w[1].body, StepBody::Checkpoint { .. })).count();
            p.check(cases == 4, || format!("{id}: the finale has 4 cases (choice prediction + checkpoint), have {cases}"));
        } else if d.group == "bosses" {
            p.check(lesson.quiz.len() == 3, || format!("{id}: a boss has a 3-question quiz"));
            let missions = kinds.iter().filter(|k| **k == "challenge").count();
            p.check((2..=4).contains(&missions), || format!("{id}: 2-4 missions (challenge steps), have {missions}"));
            p.check(lesson.steps.iter().any(|s| s.id == "proof" && matches!(s.body, StepBody::Checkpoint { .. })), || format!("{id}: a checkpoint step 'proof'"));
        } else {
            p.check(lesson.quiz.len() >= 2, || format!("{id}: quiz needs >= 2 questions"));
        }
        p.check(lesson.quiz.iter().all(|q| !q.why.trim().is_empty() && q.correct < q.options.len()), || format!("{id}: quiz questions need why and a valid answer"));
        for s in &lesson.steps {
            p.check(!s.id.is_empty() && s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), || format!("{id}: step id '{}'", s.id));
            if let StepBody::Challenge { .. } = &s.body {
                p.check(!s.solution.is_empty() || !s.proj_solution.is_empty(), || format!("{id}: challenge {} needs solution or proj_solution", s.id));
            }
            if let StepBody::Manipulation { expect_params, .. } = &s.body {
                for e in expect_params {
                    let v = s.solution.iter().find(|x| x.pop == e.pop && x.name == e.name).map(|x| x.value);
                    p.check(v.is_some_and(|v| (v - e.value).abs() <= e.tol), || format!("{id}: solution of {} must match expect_params", s.id));
                }
            }
        }
        let step_ids: Vec<&str> = lesson.steps.iter().map(|s| s.id.as_str()).collect();
        for req in meta.requires.iter().chain(meta.steps.values().flat_map(|s| s.requires.iter())) {
            if let Err(e) = data::parse_requirement(req) {
                p.push(format!("{id}: {e}"));
            }
        }
        for sid in meta.steps.keys() {
            p.check(step_ids.contains(&sid.as_str()), || format!("{id}: meta.json step '{sid}' is not in lesson.json"));
        }
        for pin in &meta.pins {
            p.check(step_ids.contains(&pin.step.as_str()), || format!("{id}: pin on unknown step '{}'", pin.step));
        }
    }
    p.finish("bosses_and_labs_validate");
}

/// Lessons on one engine, with steps whose requirements are unmet removed (T-D5).
fn engine_lessons(julia: bool) -> Vec<(LessonDir, Lesson, Meta, Vec<String>)> {
    let comps = Components::load(&root()).unwrap_or_else(|e| panic!("{e}"));
    let mut v = Vec::new();
    for d in dirs() {
        let (Ok(l), Ok(meta)) = (d.lesson(), d.meta()) else { continue };
        if (l.engine == Engine::Julia) != julia {
            continue;
        }
        let (l2, skipped) = run_ref::without_skipped(&l, &meta, &|c| comps.has(c));
        v.push((d, l2, meta, skipped));
    }
    v
}

fn grade_problems(id: &str, seed: Option<u64>, rep: &Report, p: &mut Problems) {
    p.check(rep.passed, || format!("{id} (seed {seed:?}) failed:\n{}", run_ref::failures(rep)));
    for s in rep.steps.iter().filter(|s| s.kind == "prediction") {
        p.check(s.outcome == Outcome::Passed, || format!("{id}: prediction {} graded {:?}", s.step_id, s.outcome));
        for o in &s.observed {
            p.check(o.error.is_none(), || format!("{id}: observation of {} errored: {:?}", s.step_id, o.error));
        }
    }
}

fn pin_problems(id: &str, meta: &Meta, report_for: &mut dyn FnMut(Option<u64>) -> Result<Report, String>, p: &mut Problems) {
    let mut cache: BTreeMap<Option<u64>, Result<Report, String>> = BTreeMap::new();
    for pin in &meta.pins {
        let rep = cache.entry(pin.seed).or_insert_with(|| report_for(pin.seed));
        match rep {
            Err(e) => p.push(format!("{id}: pins (seed {:?}): {e}", pin.seed)),
            Ok(rep) => match run_ref::measured(rep, &pin.step, &pin.condition) {
                Err(e) => p.push(format!("{id}: pin: {e}")),
                Ok(got) => {
                    let tol = pin.tol.unwrap_or(1e-4);
                    let got = got.unwrap_or(f64::NAN);
                    p.check((got - pin.value).abs() <= tol, || format!("{id} {} '{}': got {got}, pinned {} (tol {tol})", pin.step, pin.condition, pin.value));
                }
            },
        }
    }
}

fn play_ref(lesson: &Lesson, seed: Option<u64>) -> Result<Report, String> {
    let res = run_ref::playthrough(lesson, seed, &mut RefExecutor)?;
    let ctx = CheckContext::load(lesson, &root())?;
    Ok(check_with(lesson, &res, &ctx))
}

fn seeds(l: &Lesson, meta: &Meta) -> Vec<Option<u64>> {
    if run_ref::uses_poisson(l) {
        (1..=meta.seeds()).map(Some).collect()
    } else {
        vec![None]
    }
}

#[test]
fn r0_bosses_pass_on_ref() {
    let mut p = Problems::default();
    for (d, l, meta, skipped) in engine_lessons(false) {
        if !skipped.is_empty() {
            eprintln!("{}: skipped steps (unmet requires): {skipped:?}", d.short);
        }
        // seeds in parallel (bionet-ref runs are independent and pure)
        let list = seeds(&l, &meta);
        let reports: Vec<(Option<u64>, Result<Report, String>)> = std::thread::scope(|sc| {
            let hs: Vec<_> = list.iter().map(|&seed| (seed, sc.spawn({
                let l = &l;
                move || play_ref(l, seed)
            }))).collect();
            hs.into_iter().map(|(seed, h)| (seed, h.join().unwrap_or_else(|_| Err("runner panicked".into())))).collect()
        });
        for (seed, r) in reports {
            match r {
                Ok(rep) => grade_problems(&l.id, seed, &rep, &mut p),
                Err(e) => p.push(format!("{} (seed {seed:?}): {e}", l.id)),
            }
        }
        pin_problems(&l.id, &meta, &mut |seed| play_ref(&l, seed), &mut p);
    }
    p.finish("r0_bosses_pass_on_ref");
}

fn play_julia(client: &mut dyn EngineClient, irs: &[bionet_core::ir::ComponentIr], lesson: &Lesson, seed: Option<u64>) -> Result<Report, String> {
    let mut ex = JuliaExecutor::new(client, irs);
    let res = run_ref::playthrough(lesson, seed, &mut ex)?;
    let ctx = CheckContext::load(lesson, &root())?;
    Ok(check_with(lesson, &res, &ctx))
}

/// Julia bosses and labs through bionet-book-check's session. Skipped (with a message) only when
/// the engine is unavailable (no BIONET_JULIA / julia, or no bionet-codegen-julia).
#[test]
fn julia_bosses_pass() {
    let lessons = engine_lessons(true);
    if lessons.is_empty() {
        eprintln!("julia_bosses_pass: no Julia bosses or labs");
        return;
    }
    if let Some(why) = run_julia::unavailable() {
        eprintln!("julia_bosses_pass SKIPPED: {why}");
        return;
    }
    let r = root();
    let comps = Components::load(&r).unwrap_or_else(|e| panic!("{e}"));
    let mut client = run_julia::spawn(&r).unwrap_or_else(|e| panic!("{e}"));
    let mut p = Problems::default();
    for (d, l, meta, skipped) in lessons {
        if !skipped.is_empty() {
            eprintln!("{}: skipped steps (unmet requires): {skipped:?}", d.short);
        }
        let irs = match comps.irs_for(&l) {
            Ok(x) => x,
            Err(e) if meta.tier == Tier::Needs => {
                eprintln!("{}: not run yet ({e})", d.short);
                continue;
            }
            Err(e) => {
                p.push(format!("{}: {e}", d.short));
                continue;
            }
        };
        for seed in seeds(&l, &meta) {
            match play_julia(&mut client, &irs, &l, seed) {
                Ok(rep) => grade_problems(&l.id, seed, &rep, &mut p),
                Err(e) => p.push(format!("{} (seed {seed:?}): {e}", l.id)),
            }
        }
        pin_problems(&l.id, &meta, &mut |seed| play_julia(&mut client, &irs, &l, seed), &mut p);
    }
    let _ = client.shutdown();
    p.finish("julia_bosses_pass");
}

/// The simulated perfect learner (right predictions, the solution, no hints, one run per run
/// step) earns 3 stars on every boss and lab under the node's rules, master_extra included.
#[test]
fn boss_reference_earns_three_stars() {
    let mut p = Problems::default();
    let g = game();
    for d in dirs() {
        let Ok(l) = d.lesson() else { continue };
        let Some(node) = node_of(&g.worlds, &l.id) else { continue };
        let f = score::LevelFacts::from_lesson(&l);
        let mut a = Attempt { lesson: l.id.clone(), completed: true, ..Default::default() };
        a.preds = f.preds.iter().map(|x| (x.step.clone(), true)).collect();
        a.challenges_total = f.challenges.len() as u32;
        a.challenges_unaided = a.challenges_total;
        for s in l.steps.iter().filter(|s| is_run_step(&l, &s.id)) {
            a.runs.insert(s.id.clone(), 1);
        }
        let m = StarMeta::resolve(node, &g.campaign.defaults);
        let st = score::stars(&a, &m);
        p.check(st == 3, || format!("{}: the reference learner earns {st} stars, not 3 (rules {m:?})", l.id));
        let total_runs: u32 = a.runs.values().sum();
        for e in &m.master_extra {
            if let bionet_game_check::data::MasterExtra::MaxTotalRuns { n } = e {
                p.check(total_runs <= *n, || format!("{}: max_total_runs {n} is below the {total_runs} run steps", l.id));
            }
        }
    }
    p.finish("boss_reference_earns_three_stars");
}

/// Negative control: the boss runner is not vacuous. With the inhibitory weight left at 0 the
/// crowd runs away and Mission 1 of B1 fails on bionet-ref.
#[test]
fn checker_rejects_wrong_solution() {
    let d = repo::lesson_dirs(&root()).into_iter().find(|d| d.short == "b1_calm_cortex").expect("b1");
    let mut l = d.lesson().expect("lesson");
    let s = l.steps.iter_mut().find(|s| s.id == "m1_tame").unwrap();
    s.proj_solution[0].value = 0.0;
    let rep = play_ref(&l, Some(1)).expect("play");
    let m1 = rep.steps.iter().find(|s| s.step_id == "m1_tame").unwrap();
    assert_eq!(m1.outcome, Outcome::Failed, "a runaway crowd must fail m1_tame");
}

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

