//! Author tool for pinning boss and lab values (tutorial §1.5 "(pin)"): plays the reference
//! learner of a game lesson on its engine over seeds and prints, per step and condition, the
//! measured min..max and how many seeds passed.
//!
//! `game-measure <lesson dir> [--seeds N] [--seed K]` from the repository root (or with
//! `BIONET_GAME_ROOT`). Julia lessons need `BIONET_JULIA` and `BIONET_CODEGEN_JULIA` as for the
//! tests.
use bionet_game_check::repo;
use bionet_lesson::*;
use bionet_tutorial_check::data::Meta;
use bionet_tutorial_check::repo::Components;
use bionet_tutorial_check::run_julia::{self, JuliaExecutor};
use bionet_tutorial_check::run_ref::{self, Executor, RefExecutor};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(args.first().expect("usage: game-measure <lesson dir> [--seeds N] [--seed K]"));
    let mut seeds: Option<u64> = None;
    let mut one: Option<u64> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--seeds" => seeds = Some(args[i + 1].parse().expect("--seeds N")),
            "--seed" => one = Some(args[i + 1].parse().expect("--seed K")),
            a => panic!("unknown argument {a}"),
        }
        i += 2;
    }
    let root = repo::root();
    let lesson = Lesson::from_json(&repo::read(&dir.join("lesson.json")).unwrap()).unwrap_or_else(|e| panic!("{e}"));
    let meta: Meta = repo::load(&dir.join("meta.json")).unwrap_or_else(|e| panic!("{e}"));
    let comps = Components::load(&root).unwrap_or_else(|e| panic!("{e}"));
    let (l, skipped) = run_ref::without_skipped(&lesson, &meta, &|c| comps.has(c));
    if !skipped.is_empty() {
        eprintln!("skipped steps (unmet requires): {skipped:?}");
    }
    let irs = comps.irs_for(&l).unwrap_or_else(|e| panic!("{e}"));
    let errs = validate_with_components(&l, &irs);
    if !errs.is_empty() {
        for e in &errs {
            eprintln!("validation: {e}");
        }
    }
    let list: Vec<Option<u64>> = match (one, seeds) {
        (Some(k), _) => vec![Some(k)],
        (None, Some(n)) => (1..=n).map(Some).collect(),
        (None, None) if run_ref::uses_poisson(&l) => (1..=meta.seeds()).map(Some).collect(),
        _ => vec![None],
    };
    let mut client = if l.engine == Engine::Julia { Some(run_julia::spawn(&root).unwrap_or_else(|e| panic!("{e}"))) } else { None };
    // (step index, step, description) -> (measured values, passes, runs)
    type Row = (Vec<f64>, usize, usize);
    let mut table: BTreeMap<(usize, String, String), Row> = BTreeMap::new();
    let mut sweeps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for seed in &list {
        let t0 = std::time::Instant::now();
        let res = match client.as_mut() {
            Some(c) => {
                let mut ex = JuliaExecutor::new(c, &irs);
                run_ref::playthrough(&l, *seed, &mut ex as &mut dyn Executor)
            }
            None => run_ref::playthrough(&l, *seed, &mut RefExecutor),
        };
        let res = match res {
            Ok(r) => r,
            Err(e) => {
                println!("seed {seed:?}: ERROR {e}");
                continue;
            }
        };
        let ctx = CheckContext::load(&l, &root).unwrap_or_else(|e| panic!("{e}"));
        let rep = check_with(&l, &res, &ctx);
        eprintln!("seed {seed:?}: passed {} ({:.1} s)", rep.passed, t0.elapsed().as_secs_f64());
        for (k, s) in rep.steps.iter().enumerate() {
            for (c, obs) in s.conditions.iter().map(|c| (c, false)).chain(s.observed.iter().map(|c| (c, true))) {
                let e = table.entry((k, s.step_id.clone(), format!("{}{}", if obs { "observe: " } else { "" }, c.description))).or_default();
                if let Some(v) = c.measured {
                    e.0.push(v);
                }
                e.1 += c.passed as usize;
                e.2 += 1;
            }
            if let Some(sw) = &s.sweep {
                let pts: Vec<String> = sw.x.iter().zip(&sw.y).map(|(x, y)| format!("{x}:{}", y.map(|v| format!("{v:.3}")).unwrap_or("-".into()))).collect();
                sweeps.entry(s.step_id.clone()).or_default().push(pts.join(" "));
            }
        }
    }
    for ((_, step, desc), (vals, pass, n)) in &table {
        let (lo, hi) = vals.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let mean = if vals.is_empty() { f64::NAN } else { vals.iter().sum::<f64>() / vals.len() as f64 };
        println!("{step:<18} pass {pass:>2}/{n:<2} min {lo:<12.6} max {hi:<12.6} mean {mean:<12.6} {desc}");
    }
    for (s, lines) in &sweeps {
        for l in lines.iter().take(3) {
            println!("sweep {s}: {l}");
        }
    }
    if let Some(mut c) = client {
        let _ = bionet_host::EngineClient::shutdown(&mut c);
    }
}
