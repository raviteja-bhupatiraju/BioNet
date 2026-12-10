//! Delivered current versus closed-form waveform, step by step, on the Julia engine.
use crate::rig::*;
use bionet_proto::Connectivity;

const PI2: f64 = 2.0 * std::f64::consts::PI;

/// The meter reports through f32 probes: relative 6e-8, so allow 2e-7 relative plus 1e-6 absolute.
fn tol(r: f64) -> f64 {
    2e-7 * r.abs() + 1e-6
}

fn check(name: &str, got: &[Vec<f64>], dt: f64, f: impl Fn(f64) -> f64) {
    check_tol(name, got, dt, 0.0, f)
}

/// `extra` is an additional absolute tolerance in pA.
fn check_tol(name: &str, got: &[Vec<f64>], dt: f64, extra: f64, f: impl Fn(f64) -> f64) {
    let mut bad = Vec::new();
    let mut worst: f64 = 0.0;
    for (n, row) in got.iter().enumerate() {
        let t = n as f64 * dt;
        let r = f(t);
        for g in row {
            let e = (g - r).abs();
            worst = worst.max(e);
            if e > tol(r) + extra && bad.len() < 8 {
                bad.push(format!("n={n} t={t:.4} got {g} want {r}"));
            }
        }
    }
    eprintln!("{name}: {} steps, max |error| {worst:.3e} pA", got.len());
    assert!(bad.is_empty(), "{name}: {}", bad.join("; "));
}

/// The meter keeps 1e-44 of the previous value; below 1e-9 pA that is zero.
fn clean(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        0.0
    } else {
        x
    }
}

fn col0(g: &[Vec<f64>]) -> Vec<f64> {
    g.iter().map(|r| clean(r[0])).collect()
}

macro_rules! eng {
    () => {
        match engine() {
            Some(e) => e,
            None => return,
        }
    };
}

#[test]
fn dc_is_constant_from_the_first_step() {
    let mut e = eng!();
    let g = e.delivered(&Case::new("stim_dc", 300.0, &[], 0.1, 2000));
    check("stim_dc", &g, 0.1, |_| 300.0);
    let g = e.delivered(&Case::new("stim_dc", -42.5, &[], 1.0, 200));
    check("stim_dc negative, dt 1", &g, 1.0, |_| -42.5);
}

#[test]
fn step_edges_are_on_the_expected_steps() {
    let mut e = eng!();
    for dt in [0.1, 1.0, 0.025] {
        let steps = (500.0 / dt) as u32;
        let g = e.delivered(&Case::new("stim_step", 300.0, &[("t_on", 100.0), ("t_off", 400.0)], dt, steps));
        let on = (100.0 / dt).round() as usize;
        let off = (400.0 / dt).round() as usize;
        check(&format!("stim_step dt {dt}"), &g, dt, |t| if (100.0..400.0).contains(&(t + 0.25 * dt)) { 300.0 } else { 0.0 });
        let c = col0(&g);
        assert!(c[on - 1] == 0.0 && c[on] == 300.0, "rising edge at step {on}, dt {dt}");
        assert!(c[off - 1] == 300.0 && c[off] == 0.0, "falling edge at step {off}, dt {dt}");
        assert_eq!(c.iter().filter(|x| **x != 0.0).count(), off - on, "width in steps, dt {dt}");
    }
    // t_on = 0 starts on the very first step.
    let g = e.delivered(&Case::new("stim_step", 5.0, &[("t_on", 0.0), ("t_off", 10.0)], 0.5, 40));
    let c = col0(&g);
    assert_eq!(c.iter().position(|x| *x != 0.0), Some(0));
    assert_eq!(c.iter().filter(|x| **x != 0.0).count(), 20);
}

#[test]
fn pulse_train_has_the_expected_edges() {
    let mut e = eng!();
    for dt in [0.1, 1.0] {
        let steps = (400.0 / dt) as u32;
        let p = [("t_on", 100.0), ("period", 50.0), ("width", 5.0), ("n_pulses", 5.0)];
        let g = e.delivered(&Case::new("stim_pulse_train", 300.0, &p, dt, steps));
        let c = col0(&g);
        let per = (50.0 / dt).round() as usize;
        let wid = (5.0 / dt).round() as usize;
        let first = (100.0 / dt).round() as usize;
        let mut want = vec![0.0; steps as usize];
        for k in 0..5 {
            for s in 0..wid {
                want[first + k * per + s] = 300.0;
            }
        }
        assert_eq!(c, want, "pulse train dt {dt}");
        // five pulses of 5 ms: 100-105, 150-155, 200-205, 250-255, 300-305
        let starts: Vec<usize> = (1..c.len()).filter(|&n| c[n] != 0.0 && c[n - 1] == 0.0).collect();
        assert_eq!(starts, (0..5).map(|k| first + k * per).collect::<Vec<_>>());
    }
    // width == period is continuous; n_pulses limits the train; width 0 gives nothing.
    let g = e.delivered(&Case::new("stim_pulse_train", 7.0, &[("t_on", 5.0), ("period", 10.0), ("width", 10.0), ("n_pulses", 3.0)], 0.5, 100));
    let c = col0(&g);
    assert!(c.iter().enumerate().all(|(n, x)| (*x == 7.0) == (10..70).contains(&n)), "width == period: {c:?}");
    let g = e.delivered(&Case::new("stim_pulse_train", 7.0, &[("t_on", 5.0), ("period", 10.0), ("width", 0.0), ("n_pulses", 3.0)], 0.5, 100));
    assert!(col0(&g).iter().all(|x| *x == 0.0));
}

#[test]
fn ramp_has_the_expected_slope() {
    let mut e = eng!();
    let g = e.delivered(&Case::new("stim_ramp", 10.0, &[("t_on", 100.0), ("t_off", 400.0), ("slope", 0.5)], 0.1, 5000));
    check("stim_ramp", &g, 0.1, |t| if (100.0..400.0).contains(&(t + 0.05)) { 10.0 + 0.5 * (t - 100.0) } else { 0.0 });
    let c = col0(&g);
    // slope read from the samples: (I(399.9) - I(100.0)) / 299.9 ms = 0.5 pA/ms
    let s = (c[3999] - c[1000]) / 299.9;
    assert!((s - 0.5).abs() < 1e-6, "slope {s}");
    assert_eq!(c[999], 0.0);
    assert_eq!(c[4000], 0.0);
    // falling ramp from t = 0
    let g = e.delivered(&Case::new("stim_ramp", 100.0, &[("t_on", 0.0), ("t_off", 100.0), ("slope", -0.5)], 1.0, 150));
    check("stim_ramp falling", &g, 1.0, |t| if t < 100.0 { 100.0 - 0.5 * t } else { 0.0 });
}

#[test]
fn alpha_has_the_expected_shape() {
    let mut e = eng!();
    let (w, t0, tau, dt) = (100.0, 10.0, 2.0, 0.1);
    let g = e.delivered(&Case::new("stim_alpha", w, &[("t0", t0), ("tau", tau)], dt, 1000));
    check("stim_alpha", &g, dt, |t| {
        let s = (t - t0).max(0.0);
        w * (s / tau) * (1.0 - s / tau).exp()
    });
    let c = col0(&g);
    let (nmax, vmax) = c.iter().enumerate().fold((0, 0.0), |a, (n, v)| if *v > a.1 { (n, *v) } else { a });
    let tpk = nmax as f64 * dt;
    assert!((tpk - (t0 + tau)).abs() < 1e-9, "peak time {tpk}");
    assert!((vmax / w - 1.0).abs() < 0.005, "peak amplitude {vmax}");
    assert!(c[..100].iter().all(|x| *x == 0.0));
    // area e*w*tau
    let area: f64 = c.iter().sum::<f64>() * dt;
    let want = std::f64::consts::E * w * tau;
    assert!((area / want - 1.0).abs() < 0.01, "area {area} vs {want}");
    // negative weight inhibits; dt 1 ms and tau 5 ms
    let g = e.delivered(&Case::new("stim_alpha", -50.0, &[("t0", 20.0), ("tau", 5.0)], 1.0, 100));
    check("stim_alpha negative dt 1", &g, 1.0, |t| {
        let s = (t - 20.0).max(0.0);
        -50.0 * (s / 5.0) * (1.0 - s / 5.0).exp()
    });
}

#[test]
fn sine_has_the_expected_phase_and_amplitude() {
    let mut e = eng!();
    // 10 s at dt 0.1: amplitude drift < 1e-6 relative and phase error far below the probe precision.
    let (w, f, dt) = (100.0, 25.0, 0.1);
    let steps = 100_000u32;
    let g = e.delivered(&Case::new("stim_sine", w, &[("dc", 0.0), ("freq", f / 1000.0), ("t_on", 0.0)], dt, steps));
    let c = col0(&g);
    let r = |t: f64| w * (PI2 * f * t / 1000.0).sin();
    let worst = c.iter().enumerate().map(|(n, v)| (v - r(n as f64 * dt)).abs()).fold(0.0, f64::max);
    eprintln!("stim_sine 10 s: max |error| {worst:.3e} pA over {steps} steps");
    assert!(worst < 2e-6 * w, "max error {worst}");
    // least-squares amplitude over the last two cycles (800 samples), against the exact phase
    let from = c.len() - 800;
    let (mut num, mut den) = (0.0, 0.0);
    for (n, x) in c.iter().enumerate().skip(from) {
        let s = (PI2 * f * (n as f64 * dt) / 1000.0).sin();
        num += x * s;
        den += s * s;
    }
    let amp = num / den;
    eprintln!("stim_sine amplitude after 10 s: {amp} (relative drift {:.2e})", amp / w - 1.0);
    assert!((amp / w - 1.0).abs() < 1e-6, "amplitude {amp}");
    // the same with the book's settings: 30 pA on 115 pA DC, onset 50 ms; DC alone before the onset.
    let g = e.delivered(&Case::new("stim_sine", 30.0, &[("dc", 115.0), ("freq", 0.025), ("t_on", 50.0)], 0.1, 3000));
    check("stim_sine dc + onset", &g, 0.1, |t| if t < 50.0 - 1e-9 { 115.0 } else { 115.0 + 30.0 * (PI2 * 25.0 * (t - 50.0) / 1000.0).sin() });
    // dt = 1 ms (the book's Euler step) at 25 Hz: phase error 8e-7 rad per step
    let g = e.delivered(&Case::new("stim_sine", 30.0, &[("dc", 0.0), ("freq", 0.025), ("t_on", 0.0)], 1.0, 1000));
    // RK4 turns the phase by an error of (om dt)^5/120 = 8e-7 rad per step at dt 1: 2.3e-2 pA at the end.
    check_tol("stim_sine dt 1", &g, 1.0, 3e-2, |t| 30.0 * (PI2 * 25.0 * t / 1000.0).sin());
}

#[test]
fn wiring_sums_and_scales() {
    let mut e = eng!();
    // OneToOne: every meter neuron gets exactly one electrode instance.
    let mut c = Case::new("stim_step", 20.0, &[("t_on", 1.0), ("t_off", 3.0)], 0.5, 10);
    c.n_src = 3;
    c.n_meter = 3;
    c.conn = Connectivity::OneToOne;
    let g = e.delivered(&c);
    assert!(g.iter().enumerate().all(|(n, r)| r.iter().all(|x| clean(*x) == if (2..6).contains(&n) { 20.0 } else { 0.0 })), "one-to-one: {g:?}");
    // AllToAll from two silent sources: the electrode is lumped per target, so w is delivered once.
    let mut c = Case::new("stim_step", 20.0, &[("t_on", 1.0), ("t_off", 3.0)], 0.5, 10);
    c.n_src = 2;
    c.conn = Connectivity::AllToAll;
    let g = e.delivered(&c);
    assert!(g.iter().enumerate().all(|(n, r)| clean(r[0]) == if (2..6).contains(&n) { 20.0 } else { 0.0 }), "all-to-all from 2: {g:?}");
    // Two electrodes (a step and a dc, separate projections) onto one neuron add.
    let mut c = Case::new("stim_step", 20.0, &[("t_on", 1.0), ("t_off", 3.0)], 0.5, 10);
    c.extra.push(("stim_dc", 5.0, vec![]));
    let g = e.delivered(&c);
    assert!(g.iter().enumerate().all(|(n, r)| clean(r[0]) == if (2..6).contains(&n) { 25.0 } else { 5.0 }), "sum: {g:?}");
}

#[test]
fn step_on_lif_curr_follows_the_charging_curve() {
    let mut e = eng!();
    // tau_m 20, c_m 250: 300 pA gives v_inf - v_rest = 24 mV. Frame n+1 is v at t = (n+1) dt.
    let dt = 0.1;
    let v = e.lif_voltage("stim_step", 300.0, &[("t_on", 100.0), ("t_off", 400.0)], &[], dt, 5000);
    let mut checked = 0;
    let mut worst: f64 = 0.0;
    for (n, v) in v.iter().enumerate() {
        let t = (n + 1) as f64 * dt;
        let want = if t <= 100.0 + 1e-9 { -65.0 } else { -65.0 + 24.0 * (1.0 - (-(t - 100.0) / 20.0).exp()) };
        if want > -50.3 {
            break; // threshold -50 mV reached at 119.6 ms
        }
        worst = worst.max((v - want).abs());
        checked += 1;
    }
    eprintln!("lif_curr + stim_step: {checked} steps before threshold, max |dv| {worst:.3e} mV");
    assert!(checked > 1100, "{checked}");
    assert!(worst < 0.01, "max dv {worst}");
    // with the threshold out of reach the whole charging and discharging curve is exact
    let v = e.lif_voltage("stim_step", 300.0, &[("t_on", 100.0), ("t_off", 400.0)], &[("v_th", 20.0)], dt, 5000);
    let mut worst: f64 = 0.0;
    for (n, v) in v.iter().enumerate() {
        let t = (n + 1) as f64 * dt;
        let want = if t <= 100.0 + 1e-9 {
            -65.0
        } else if t <= 400.0 + 1e-9 {
            -65.0 + 24.0 * (1.0 - (-(t - 100.0) / 20.0).exp())
        } else {
            -65.0 + 24.0 * (1.0 - (-300.0f64 / 20.0).exp()) * (-(t - 400.0) / 20.0).exp()
        };
        worst = worst.max((v - want).abs());
    }
    eprintln!("lif_curr + stim_step, no threshold: max |dv| {worst:.3e} mV");
    assert!(worst < 0.01, "max dv {worst}");
}
