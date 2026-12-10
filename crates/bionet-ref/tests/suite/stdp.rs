use crate::*;
use bionet_ref::math::{bn_exp, clamp};

fn run_t0(weight: f64, p: &[(&str, f64)]) -> RefEngine {
    let mut e = build(&t0(weight, p));
    e.run(5000);
    e
}

fn count(e: &RefEngine, pop: u32) -> usize {
    e.spikes().iter().filter(|s| s.pop == pop).count()
}

#[test]
fn t1_golden() {
    let e = run_t0(2.0, &[("a_plus", 0.05), ("a_minus", 0.06)]);
    assert_eq!(count(&e, 0), 23);
    assert_eq!(count(&e, 1), 9);
    assert_eq!(e.weights("syn").unwrap()[0].to_bits(), 2.3407086674271413f64.to_bits());
    assert_eq!(e.state_hash(), 0x6D8B5995032FED28);
}

#[test]
fn t2_replay_oracle() {
    let (a_plus, a_minus) = (0.05, 0.06);
    let e = run_t0(2.0, &[("a_plus", a_plus), ("a_minus", a_minus)]);
    let pre: Vec<u64> = e.spikes().iter().filter(|s| s.pop == 0).map(|s| s.step).collect();
    let post: Vec<u64> = e.spikes().iter().filter(|s| s.pop == 1).map(|s| s.step).collect();
    let p_plus = bn_exp(-(0.1 / 20.0));
    let p_minus = bn_exp(-(0.1 / 20.0));
    let pw = |p: f64, k: u64| {
        let mut x = 1.0;
        for _ in 0..k {
            x *= p;
        }
        x
    };
    let mut steps: Vec<u64> = pre.iter().chain(post.iter()).copied().collect();
    steps.sort_unstable();
    steps.dedup();
    let mut w = 2.0;
    for n in steps {
        if pre.contains(&n) {
            let s: f64 = post.iter().filter(|&&m| m < n).map(|&m| pw(p_minus, n - m)).sum();
            w = clamp(w - a_minus * s, 0.0, 5.0);
        }
        if post.contains(&n) {
            let s: f64 = pre.iter().filter(|&&a| a < n).map(|&a| pw(p_plus, n - a)).sum();
            w = clamp(w + a_plus * s, 0.0, 5.0);
        }
    }
    let we = e.weights("syn").unwrap()[0];
    assert!((w - we).abs() < 1e-12, "replay {w} engine {we}");
}

#[test]
fn t3_bounds() {
    let e = run_t0(0.5, &[("a_plus", 0.0), ("a_minus", 1.0)]);
    assert_eq!(e.weights("syn").unwrap()[0], 0.0);
    assert_eq!(e.spikes().len(), 28);
    let e = run_t0(2.0, &[("a_plus", 1.0), ("a_minus", 0.0), ("w_max", 3.0)]);
    assert_eq!(e.weights("syn").unwrap()[0], 3.0);
    let e = run_t0(2.0, &[("w_min", 2.0), ("w_max", 2.0), ("a_plus", 0.05), ("a_minus", 0.06)]);
    assert_eq!(e.weights("syn").unwrap()[0], 2.0);
}
