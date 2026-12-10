use crate::*;
use bionet_ref::math::bn_exp;
use bionet_ref::{spikes_hash, Spike};

fn sp(step: u64, pop: u32, neuron: u32) -> Spike {
    Spike { step, pop, neuron }
}

#[test]
fn g1_golden_poisson() {
    let mut e = build(&g1());
    e.run(200);
    assert_eq!((1.0 - bn_exp(-(0.2 * 0.1))).to_bits(), 0x3F9446CC8A4274A0);
    let want: [(u64, u32); 16] = [
        (8, 4), (42, 0), (52, 2), (52, 3), (72, 4), (74, 3), (77, 2), (77, 4),
        (92, 0), (101, 4), (144, 0), (147, 3), (148, 4), (176, 3), (181, 1), (198, 1),
    ];
    let want: Vec<Spike> = want.iter().map(|&(s, n)| sp(s, 0, n)).collect();
    assert_eq!(e.spikes(), &want[..]);
    assert_eq!(spikes_hash(e.spikes()), 0xFDBDAE50FEB8B92C);
    assert_eq!(e.state_hash(), 0xDCB37742B30C238D);
}

#[test]
fn p2_statistics() {
    let mut e = build(&spec(0.1, 42, vec![poisson("in", 1000, 0.02)], vec![]));
    e.run(10_000);
    let p = 1.0 - bn_exp(-(0.02 * 0.1));
    assert_eq!(p.to_bits(), 0.001998001332666921f64.to_bits());
    let count = e.spikes().len();
    assert!((count as f64 - 19980.01).abs() < 5.0 * 141.2);
    assert_eq!(count, 20103);
    assert_eq!(spikes_hash(e.spikes()), 0x275FFC9E34FFEFF4);
    // pooled within-neuron ISI CV (steps)
    let mut last: Vec<Option<u64>> = vec![None; 1000];
    let mut isis: Vec<f64> = Vec::new();
    for s in e.spikes() {
        if let Some(l) = last[s.neuron as usize] {
            isis.push((s.step - l) as f64);
        }
        last[s.neuron as usize] = Some(s.step);
    }
    let m = isis.iter().sum::<f64>() / isis.len() as f64;
    let var = isis.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / isis.len() as f64;
    let cv = var.sqrt() / m;
    assert!((0.95..=1.05).contains(&cv), "cv = {cv}");
}

#[test]
fn p3_rate_extremes() {
    let mut e = build(&spec(0.1, 3, vec![poisson("in", 10, 0.0)], vec![]));
    e.run(10_000);
    assert!(e.spikes().is_empty());
    let mut e = build(&spec(0.1, 3, vec![poisson("in", 10, 1.0)], vec![]));
    e.run(10_000);
    let p = 1.0 - bn_exp(-0.1);
    let n = 10.0 * 10_000.0;
    let mean = n * p;
    let sd = (n * p * (1.0 - p)).sqrt();
    assert!((e.spikes().len() as f64 - mean).abs() < 5.0 * sd);
}

#[test]
fn p4_id_keyed_streams() {
    let mut e = build(&spec(0.1, 12345, vec![poisson("a", 5, 0.2), poisson("in", 5, 0.2)], vec![]));
    e.run(200);
    let got: Vec<(u64, u32)> = e.spikes().iter().filter(|s| s.pop == 1).map(|s| (s.step, s.neuron)).collect();
    let mut g = build(&g1());
    g.run(200);
    let want: Vec<(u64, u32)> = g.spikes().iter().map(|s| (s.step, s.neuron)).collect();
    assert_eq!(got, want);
}

#[test]
fn g2_golden() {
    let mut e = build(&g2());
    assert_eq!(e.state_hash(), 0x5ABE490AEED3E6E5);
    e.run(1000);
    assert_eq!(e.state_hash(), 0xE711DDABAD73EE93);
    assert_eq!(e.spikes().len(), 116);
    assert_eq!(spikes_hash(e.spikes()), 0x1BEF1AEEF06329C1);
    e.run(1000);
    assert_eq!(e.state_hash(), 0x03CDD1FB45399207);
    assert_eq!(e.spikes().len(), 261);
    let count = |p: u32| e.spikes().iter().filter(|s| s.pop == p).count();
    assert_eq!((count(0), count(1), count(2)), (182, 29, 50));
    assert_eq!(spikes_hash(e.spikes()), 0x45F5C37FDAB1F675);

    let first: Vec<Spike> = e.spikes().iter().filter(|s| s.pop != 0).take(15).copied().collect();
    let want: [(u64, u32, u32); 15] = [
        (212, 1, 4), (264, 1, 1), (266, 1, 3), (280, 2, 0), (280, 2, 1), (280, 2, 2), (280, 2, 3), (280, 2, 4),
        (399, 1, 9), (400, 1, 5), (401, 1, 2), (403, 1, 7), (423, 2, 0), (423, 2, 1), (423, 2, 2),
    ];
    let want: Vec<Spike> = want.iter().map(|&(s, p, n)| sp(s, p, n)).collect();
    assert_eq!(first, want);

    let w = e.weights("in_exc").unwrap();
    let wb = [1.995208008304719f64, 1.9902977967962752, 1.9905660418327689, 1.990572701574358];
    for k in 0..4 {
        assert_eq!(w[k].to_bits(), wb[k].to_bits(), "w[{k}]");
    }
    let mn = w.iter().copied().fold(f64::INFINITY, f64::min);
    let mx = w.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert_eq!(mn.to_bits(), 1.9588602090447185f64.to_bits());
    assert_eq!(mx.to_bits(), 2.042756478081383f64.to_bits());
    assert_eq!(e.state("exc", "v").unwrap()[0].to_bits(), (-55.37722123852709f64).to_bits());
    assert_eq!(e.state("inh", "v").unwrap()[0].to_bits(), (-63.57262447472594f64).to_bits());
    assert_eq!(e.conductance("inh_exc").unwrap()[0].to_bits(), 4.825920526784884f64.to_bits());
}

#[test]
fn g2_determinism_and_take() {
    let mut a = build(&g2());
    let mut b = build(&g2());
    a.run(2000);
    b.run(2000);
    assert_eq!(a.spikes(), b.spikes());
    assert_eq!(a.state_hash(), b.state_hash());
    let mut c = build(&g2());
    let mut d = build(&g2());
    c.run(1000);
    d.run(1000);
    let _ = c.take_spikes();
    c.run(1000);
    d.run(1000);
    assert_eq!(c.state_hash(), d.state_hash());
}
