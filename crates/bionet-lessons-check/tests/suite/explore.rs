//! Design aids (ignored by default; run with `--run-ignored only --no-capture`).
//!
//! - `explore_specs`: every `*.json` in `$EXPLORE_DIR` is `{"net": NetworkSpec, "run_ms": f64,
//!   "probes": [ProbeSpec], "windows": [[a, b], ...], "seeds": [u64, ...]}`; prints per seed, pop
//!   and window: spikes, rate, ISI CV, first spike; per probe and window: v min/max; and the final
//!   mean/min/max weight of every projection.
//! - `explore_lessons`: prints every measured condition of every lesson on its own seed, then the
//!   min and max of every condition over seeds 1..=$SEEDS (default 20).
use crate::common::*;
use bionet_lesson::*;
use bionet_proto::NetworkSpec;
use bionet_ref::RefEngine;
use serde_json::Value;

fn cv(t: &[f64]) -> Option<f64> {
    if t.len() < 3 {
        return None;
    }
    let isi: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let n = isi.len() as f64;
    let m = isi.iter().sum::<f64>() / n;
    let v = isi.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n;
    Some(v.sqrt() / m)
}

#[test]
#[ignore]
fn explore_specs() {
    let Ok(dir) = std::env::var("EXPLORE_DIR") else {
        eprintln!("set EXPLORE_DIR");
        return;
    };
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    for f in files {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let mut net: NetworkSpec = serde_json::from_value(v["net"].clone()).unwrap();
        let run_ms = v["run_ms"].as_f64().unwrap();
        let probes: Vec<ProbeSpec> = serde_json::from_value(v.get("probes").cloned().unwrap_or(Value::Array(vec![]))).unwrap();
        let windows: Vec<(f64, f64)> = serde_json::from_value(v.get("windows").cloned().unwrap_or(serde_json::json!([[0.0, run_ms]]))).unwrap();
        let seeds: Vec<u64> = serde_json::from_value(v.get("seeds").cloned().unwrap_or(serde_json::json!([net.seed]))).unwrap();
        println!("=== {}", f.file_name().unwrap().to_string_lossy());
        for seed in seeds {
            net.seed = seed;
            let mut eng = match RefEngine::build(&net, &irs()) {
                Ok(e) => e,
                Err(e) => {
                    println!("  build error: {e}");
                    break;
                }
            };
            let ids: Vec<_> = probes.iter().map(|p| eng.add_probe(&p.pop, &p.state, &p.neurons).unwrap()).collect();
            let steps = (run_ms / net.dt_ms).round() as u64;
            eng.run(steps);
            let dt = net.dt_ms;
            println!("  seed {seed}");
            for (pi, p) in net.pops.iter().enumerate() {
                let mut trains = vec![Vec::new(); p.size as usize];
                for s in eng.spikes().iter().filter(|s| s.pop as usize == pi) {
                    trains[s.neuron as usize].push((s.step + 1) as f64 * dt);
                }
                let mut line = format!("    {:<12}", p.id);
                for &(a, b) in &windows {
                    let tw: Vec<Vec<f64>> = trains.iter().map(|t| t.iter().copied().filter(|&x| x >= a && x < b).collect()).collect();
                    let n: usize = tw.iter().map(|t| t.len()).sum();
                    let rate = n as f64 / (p.size as f64 * (b - a) / 1000.0);
                    let cvs: Vec<f64> = tw.iter().filter_map(|t| cv(t)).collect();
                    let cvm = if cvs.is_empty() { f64::NAN } else { cvs.iter().sum::<f64>() / cvs.len() as f64 };
                    let first = tw.iter().filter_map(|t| t.first().copied()).fold(f64::NAN, f64::min);
                    line.push_str(&format!(" | [{a},{b}) n={n} r={rate:.2} cv={cvm:.3} t1={first:.1}"));
                }
                println!("{line}");
            }
            for (p, id) in probes.iter().zip(&ids) {
                let s = eng.probe_samples(*id);
                let k = p.neurons.len();
                for (col, nrn) in p.neurons.iter().enumerate() {
                    let mut line = format!("    probe {}.{}[{}]", p.pop, p.state, nrn);
                    for &(a, b) in &windows {
                        let xs: Vec<f64> = s.chunks(k).enumerate().filter(|(m, _)| {
                            let t = (*m as u64 + 1) as f64 * dt;
                            t >= a && t < b
                        }).map(|(_, r)| r[col]).collect();
                        let mx = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        let mn = xs.iter().copied().fold(f64::INFINITY, f64::min);
                        let mean = xs.iter().sum::<f64>() / xs.len().max(1) as f64;
                        line.push_str(&format!(" | [{a},{b}) max={mx:.5} min={mn:.5} mean={mean:.3}"));
                    }
                    println!("{line}");
                }
            }
            for q in &net.projs {
                let w = eng.weights(&q.id).unwrap();
                if w.is_empty() {
                    continue;
                }
                let m = w.iter().sum::<f64>() / w.len() as f64;
                let mn = w.iter().copied().fold(f64::INFINITY, f64::min);
                let mx = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                println!("    w {:<16} mean={m:.4} min={mn:.4} max={mx:.4} n={}", q.id, w.len());
            }
        }
    }
}

#[test]
#[ignore]
fn explore_lessons() {
    let n_seeds: u64 = std::env::var("SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    let only = std::env::var("LESSON").ok();
    for dir in LESSONS {
        if only.as_deref().is_some_and(|o| !dir.starts_with(o)) {
            continue;
        }
        let path = repo().join(format!("lessons/{dir}/lesson.json"));
        if !path.exists() {
            continue;
        }
        let l = lesson(dir);
        println!("=== {dir}");
        let rep = check(&l, &simulate(&l, None));
        for s in &rep.steps {
            for c in s.conditions.iter().chain(&s.observed) {
                println!("  {:<18} {} -> {:?} {}", s.step_id, c.description, c.measured, if c.passed { "ok" } else { "FAIL" });
            }
        }
        println!("  passed: {}", rep.passed);
        if n_seeds == 0 {
            continue;
        }
        // condition description -> (min, max, fails)
        let mut agg: Vec<(String, f64, f64, u32)> = Vec::new();
        for seed in 1..=n_seeds {
            let rep = check(&l, &simulate(&l, Some(seed)));
            for s in &rep.steps {
                for c in &s.conditions {
                    let key = format!("{:<18} {}", s.step_id, c.description);
                    let x = c.measured.unwrap_or(f64::NAN);
                    match agg.iter_mut().find(|e| e.0 == key) {
                        Some(e) => {
                            e.1 = e.1.min(x);
                            e.2 = e.2.max(x);
                            e.3 += u32::from(!c.passed);
                        }
                        None => agg.push((key, x, x, u32::from(!c.passed))),
                    }
                }
            }
        }
        println!("  over seeds 1..={n_seeds}:");
        for (k, a, b, f) in agg {
            println!("  {k} -> [{a:.4}, {b:.4}] fails {f}");
        }
    }
}
