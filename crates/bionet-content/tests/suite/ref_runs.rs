//! Runs every builtin-only example on bionet-ref and checks bands, exact counts, relations and weights.
use crate::common::*;
use bionet_content::*;
use bionet_ref::RefEngine;
use std::collections::BTreeMap;

#[test]
fn builtin_examples_match_expected_on_ref() {
    let mut errs = Vec::new();
    let irs = lib().irs();
    let mut ran = 0;
    for (ex, c) in examples() {
        if ex.meta.expected.engines != Engines::RefAndJulia {
            continue;
        }
        ran += 1;
        let mut eng = match RefEngine::build(&c.spec, &irs) {
            Ok(e) => e,
            Err(e) => {
                errs.push(format!("{}: build failed {e:?}", ex.slug));
                continue;
            }
        };
        eng.run(run_steps(c));
        let mut counts: BTreeMap<String, u64> = c.spec.pops.iter().map(|p| (p.id.clone(), 0)).collect();
        for s in eng.spikes() {
            *counts.get_mut(&c.spec.pops[s.pop as usize].id).unwrap() += 1;
        }
        let mut means = BTreeMap::new();
        for w in &ex.meta.expected.weights {
            if let Ok(ws) = eng.weights(&w.proj) {
                means.insert(w.proj.clone(), ws.iter().sum::<f64>() / ws.len() as f64);
            }
        }
        for e in check_counts(&ex.meta.expected, &counts).into_iter().chain(check_weights(&ex.meta.expected, &means)) {
            errs.push(format!("{}: {e}", ex.slug));
        }
    }
    assert!(ran >= 8, "only {ran} builtin examples ran");
    assert_none("bionet-ref runs", &errs);
}
