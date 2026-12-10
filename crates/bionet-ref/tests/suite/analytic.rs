use crate::*;
use bionet_proto::Connectivity;
use bionet_ref::builtin::EXP_COND_ID;
use bionet_ref::math::{bn_exp, round_ties_away};
use bionet_ref::Spike;

fn single_lif(p: &[(&str, f64)]) -> RefEngine {
    build(&spec(0.1, 1, vec![lif("n", 1, p)], vec![]))
}

#[test]
fn a1_zero_input_is_bit_exact() {
    let mut e = single_lif(&[]);
    for _ in 0..10_000 {
        e.step();
        assert_eq!(e.state("n", "v").unwrap()[0].to_bits(), (-65.0f64).to_bits());
    }
    assert!(e.spikes().is_empty());
}

#[test]
fn a2_subthreshold_step_response() {
    let mut e = single_lif(&[("i_e", 100.0), ("v_th", 0.0)]);
    let id = e.add_probe("n", "v", &[0]).unwrap();
    e.run(2000);
    let s = e.probe_samples(id);
    assert_eq!(s.len(), 2000);
    for (k, v) in s.iter().enumerate() {
        let t = (k as f64 + 1.0) * 0.1;
        let exact = -65.0 + 8.0 * (1.0 - (-t / 20.0).exp());
        assert!((v - exact).abs() <= 1e-10, "k = {k}");
    }
    assert_eq!(s[0].to_bits(), (-64.96009983354146f64).to_bits());
    assert_eq!(s[199].to_bits(), (-59.943035529371535f64).to_bits());
    assert_eq!(s[1999].to_bits(), (-57.00036319943809f64).to_bits());
    assert_eq!(bn_exp(-0.005).to_bits(), 0x3FEFD7246927D28B);
    assert!(e.spikes().is_empty());
}

fn a3_run(dt: f64) -> f64 {
    let s = spec(
        dt,
        1,
        vec![poisson("src", 1, 0.0), lif("n", 1, &[("v_th", 0.0)])],
        vec![proj("s", "src", "n", EXP_COND_ID, Connectivity::OneToOne, 1.0, 1.0, &[])],
    );
    let mut e = build(&s);
    e.add_conductance("s", 0, 10.0).unwrap();
    e.run(round_ties_away(10.0 / dt) as u64);
    e.state("n", "v").unwrap()[0]
}

fn rk4_reference() -> f64 {
    let f = |t: f64, v: f64| (-65.0 - v) / 20.0 + 10.0 * (-t / 5.0).exp() * (0.0 - v) / 250.0;
    let h = 1e-4;
    let mut v = -65.0;
    for k in 0..100_000 {
        let t = (k as f64) * h;
        let k1 = f(t, v);
        let k2 = f(t + h / 2.0, v + h / 2.0 * k1);
        let k3 = f(t + h / 2.0, v + h / 2.0 * k2);
        let k4 = f(t + h, v + h * k3);
        v += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
    }
    v
}

#[test]
fn a3_dt_halving_convergence() {
    let table: [(f64, u64); 5] = [
        (0.4, (-57.142163248277534f64).to_bits()),
        (0.2, (-57.2978406694658f64).to_bits()),
        (0.1, (-57.374549369813906f64).to_bits()),
        (0.05, (-57.41262485926519f64).to_bits()),
        (0.025, (-57.43159333893836f64).to_bits()),
    ];
    let mut vs = Vec::new();
    for (dt, b) in table {
        let v = a3_run(dt);
        assert_eq!(v.to_bits(), b, "dt = {dt}");
        vs.push(v);
    }
    let r = rk4_reference();
    assert!((r - -57.450515812350254).abs() < 1e-9, "rk4 = {r}");
    let errs: Vec<f64> = vs.iter().map(|v| v - r).collect();
    for k in 0..4 {
        let ratio = errs[k] / errs[k + 1];
        assert!((1.95..=2.05).contains(&ratio), "ratio {k} = {ratio}");
    }
    assert!(errs[2] > 0.07 && errs[2] < 0.08);
}

#[test]
fn a4_f_i_curve() {
    // (I, spikes, first step, ISI steps, f_cont Hz); 0 spikes means none
    let rows: [(f64, usize, u64, u64, f64); 9] = [
        (150.0, 0, 0, 0, 0.0),
        (187.5, 0, 0, 0, 0.0),
        (190.0, 10, 866, 944, 10.6042),
        (200.0, 16, 554, 629, 15.9007),
        (250.0, 29, 277, 342, 29.2494),
        (300.0, 39, 196, 255, 39.3679),
        (400.0, 57, 126, 176, 56.9668),
        (500.0, 72, 94, 138, 72.6970),
        (1000.0, 135, 41, 74, 135.7722),
    ];
    let dt = 0.1;
    for (i_e, count, first, isi, f_cont) in rows {
        let mut e = single_lif(&[("i_e", i_e)]);
        e.run(10_000);
        let sp = e.spikes();
        assert_eq!(sp.len(), count, "I = {i_e}");
        if count == 0 {
            continue;
        }
        assert_eq!(sp[0].step, first, "I = {i_e}");
        for w in sp.windows(2) {
            assert_eq!(w[1].step - w[0].step, isi, "I = {i_e}");
        }
        let v_inf = -65.0 + 0.08 * i_e;
        let t_c = 20.0 * ((v_inf + 70.0) / (v_inf + 50.0)).ln();
        let t_1 = 20.0 * ((v_inf + 65.0) / (v_inf + 50.0)).ln();
        assert_eq!((t_1 / dt).ceil() as u64 - 1, first, "closed form first, I = {i_e}");
        assert_eq!(20 + (t_c / dt).ceil() as u64, isi, "closed form isi, I = {i_e}");
        let excess = (isi as f64) * dt - (2.0 + t_c);
        assert!((0.0..dt).contains(&excess), "excess {excess}, I = {i_e}");
        let f = 1000.0 / (2.0 + t_c);
        assert!((f - f_cont).abs() < 1e-4, "f = {f}, I = {i_e}");
    }
}

#[test]
fn a5_refractory_clamp() {
    let mut e = single_lif(&[("i_e", 1000.0)]);
    let pv = e.add_probe("n", "v", &[0]).unwrap();
    let pr = e.add_probe("n", "refr", &[0]).unwrap();
    e.run(70);
    assert_eq!(e.spikes()[0], Spike { step: 41, pop: 0, neuron: 0 });
    let v = e.probe_samples(pv);
    let r = e.probe_samples(pr);
    for k in 42..=61usize {
        assert_eq!(v[k].to_bits(), (-70.0f64).to_bits(), "k = {k}");
        assert_eq!(r[k], (61 - k) as f64, "k = {k}");
    }
    assert_eq!(r[42], 19.0);
    assert!(v[62] > -70.0);
}
