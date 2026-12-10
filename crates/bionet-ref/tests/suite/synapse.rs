use crate::*;
use bionet_proto::Connectivity;
use bionet_ref::builtin::EXP_COND_ID;
use bionet_ref::math::bn_exp;
use bionet_ref::Spike;

fn ab(w: f64, delay: f64, p: &[(&str, f64)], i_e: f64) -> RefEngine {
    build(&spec(
        0.1,
        1,
        vec![lif("a", 1, &[("i_e", i_e)]), lif("b", 1, &[])],
        vec![proj("ab", "a", "b", EXP_COND_ID, Connectivity::OneToOne, w, delay, p)],
    ))
}

#[test]
fn s1_delay_timing() {
    let mut e = ab(3.0, 1.0, &[], 250.0);
    e.run(287);
    assert_eq!(e.conductance("ab").unwrap()[0], 0.0);
    assert_eq!(e.spikes(), [Spike { step: 277, pop: 0, neuron: 0 }]);
    e.step();
    assert_eq!(e.conductance("ab").unwrap()[0].to_bits(), 2.9405960199202656f64.to_bits());
    assert_eq!(e.conductance("ab").unwrap()[0].to_bits(), (3.0 * bn_exp(-0.02)).to_bits());
}

#[test]
fn s2_inhibitory_reversal() {
    let mut e = ab(3.0, 1.0, &[("e_rev", -80.0)], 250.0);
    let id = e.add_probe("b", "i_syn", &[0]).unwrap();
    e.run(288);
    let i = e.probe_samples(id)[287];
    assert_eq!(i.to_bits(), (3.0 * (-80.0 - -65.0f64)).to_bits());
    assert!(i < 0.0);
}

#[test]
fn s3_ring_wraparound() {
    let mut e = ab(1.0, 0.2, &[], 1000.0);
    assert_eq!(e.delay_steps("ab").unwrap(), 2);
    let p_syn = bn_exp(-(0.1 / 5.0));
    let mut gs: Vec<f64> = Vec::new();
    for _ in 0..1000 {
        e.step();
        gs.push(e.conductance("ab").unwrap()[0]);
    }
    let a_steps: Vec<u64> = e.spikes().iter().filter(|s| s.pop == 0).map(|s| s.step).collect();
    assert!(a_steps.len() >= 13);
    for m in 0..1000usize {
        let prev = if m == 0 { 0.0 } else { gs[m - 1] };
        let dep = if m >= 2 && a_steps.contains(&((m - 2) as u64)) { 1.0 } else { 0.0 };
        assert_eq!(gs[m].to_bits(), ((prev + dep) * p_syn).to_bits(), "m = {m}");
    }
}
