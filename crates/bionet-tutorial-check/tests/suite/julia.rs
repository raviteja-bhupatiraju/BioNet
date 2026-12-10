//! Julia lessons through the engine (bionet-book-check's session, `run_plan` plans). Skipped,
//! with a message, only when the engine is unavailable (no BIONET_JULIA / julia, no codegen).
use crate::common::*;
use crate::lessons::{engine_lessons, grade_problems, pin_problems};
use bionet_host::EngineClient;
use bionet_lesson::*;
use bionet_tutorial_check::repo::Components;
use bionet_tutorial_check::run_julia::{self, JuliaExecutor};
use bionet_tutorial_check::run_ref;

fn play(client: &mut dyn EngineClient, irs: &[bionet_core::ir::ComponentIr], lesson: &Lesson, seed: Option<u64>) -> Result<Report, String> {
    let mut ex = JuliaExecutor::new(client, irs);
    let res = run_ref::playthrough(lesson, seed, &mut ex)?;
    let ctx = CheckContext::load(lesson, &root())?;
    Ok(check_with(lesson, &res, &ctx))
}

#[test]
fn julia_lessons_pass() {
    let lessons = engine_lessons(true);
    if lessons.is_empty() {
        eprintln!("julia_lessons_pass: no Julia lessons authored yet");
        return;
    }
    if let Some(why) = run_julia::unavailable() {
        eprintln!("julia_lessons_pass SKIPPED: {why}");
        return;
    }
    let r = root();
    let comps = Components::load(&r).unwrap_or_else(|e| panic!("{e}"));
    let mut client = run_julia::spawn(&r).unwrap_or_else(|e| panic!("{e}"));
    let mut p = Problems::default();
    for (a, l, meta, skipped) in lessons {
        if !skipped.is_empty() {
            eprintln!("{}: skipped steps (unmet requires): {skipped:?}", a.id);
        }
        let irs = match comps.irs_for(&l) {
            Ok(x) => x,
            Err(e) if meta.tier == bionet_tutorial_check::data::Tier::Needs => {
                eprintln!("{}: not run yet ({e})", a.id);
                continue;
            }
            Err(e) => {
                p.push(format!("{}: {e}", a.id));
                continue;
            }
        };
        let seeds: Vec<Option<u64>> = if run_ref::uses_poisson(&l) { (1..=meta.seeds()).map(Some).collect() } else { vec![None] };
        for seed in seeds {
            match play(&mut client, &irs, &l, seed) {
                Ok(rep) => grade_problems(&a.id, seed, &rep, &mut p),
                Err(e) => p.push(format!("{} (seed {seed:?}): {e}", a.id)),
            }
        }
        pin_problems(&a.id, &meta, &mut |seed| play(&mut client, &irs, &l, seed), &mut p);
    }
    let _ = client.shutdown();
    p.finish("julia_lessons_pass");
}

/// The runner on an existing Julia lesson (lessons/10_book_ch2), so it is proven before the unit
/// lanes rely on it.
#[test]
fn julia_runner_smoke() {
    if let Some(why) = run_julia::unavailable() {
        eprintln!("julia_runner_smoke SKIPPED: {why}");
        return;
    }
    let r = root();
    let text = std::fs::read_to_string(r.join("lessons/10_book_ch2/lesson.json")).expect("lessons/10_book_ch2");
    let lesson = Lesson::from_json(&text).expect("parse");
    let comps = Components::load(&r).unwrap_or_else(|e| panic!("{e}"));
    let irs = comps.irs_for(&lesson).unwrap_or_else(|e| panic!("{e}"));
    let errs = validate_with_components(&lesson, &irs);
    assert!(errs.is_empty(), "{errs:?}");
    let mut client = run_julia::spawn(&r).unwrap_or_else(|e| panic!("{e}"));
    let rep = play(&mut client, &irs, &lesson, None);
    let _ = client.shutdown();
    let rep = rep.unwrap_or_else(|e| panic!("{e}"));
    let mut p = Problems::default();
    grade_problems("10_book_ch2", None, &rep, &mut p);
    p.finish("julia_runner_smoke");
}
