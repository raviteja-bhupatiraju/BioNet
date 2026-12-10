use crate::*;

fn check(s: &NetworkSpec, steps: u64) {
    let mut e = build(s);
    e.set_record_spikes(false);
    e.run(10);
    let a = allocs();
    e.run(steps);
    assert_eq!(allocs() - a, 0);
}

#[test]
fn l1_g2_step_is_allocation_free() {
    check(&g2(), 2000);
}

#[test]
fn l2_brunel_step_is_allocation_free() {
    check(&brunel(0.02, 4.0), 1000);
}
