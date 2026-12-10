//! Book chapter 7 numbers (book-gap.md L-harness acceptance 2, Appendix B).
use crate::common::compile;
use bionet_analysis::*;

const VDP: &str = r#"
component vdp : neuron {
  id "test.vanderpol"; version "0.1.0"; rung 1; differentiable none;
  param c : 1 = 3 [0.1 .. 10] live;
  state x1 : 1 = 1;
  state x2 : 1 = 0;
  port out spikes : Spikes;
  solver rk4; max_dt 0.1 ms;
  dynamics {
    d(x1)/dt = c*(x1 - x1*x1*x1/3 + x2)/(1 ms);
    d(x2)/dt = -x1/(c*(1 ms));
  }
}"#;

const FHN: &str = r#"
component fhn : neuron {
  id "test.fhn"; version "0.1.0"; rung 1; differentiable none;
  param a : 1 = 0.7 live;
  param b : 1 = 0.8 live;
  param c : 1 = 3 live;
  param I : 1 = 0 [-2 .. 2] live;
  state x1 : 1 = 1;
  state x2 : 1 = 0;
  port out spikes : Spikes;
  solver rk4; max_dt 0.1 ms;
  dynamics {
    d(x1)/dt = c*(x1 - x1*x1*x1/3 + x2 + I)/(1 ms);
    d(x2)/dt = -(x1 + b*x2 - a)/(c*(1 ms));
  }
}"#;

fn fhn(i: f64) -> Plane {
    let mut m = OdeModel::new(&compile(FHN));
    m.set_param("I", i).unwrap();
    Plane::new(m, "x1", "x2").unwrap()
}

#[test]
fn vanderpol_origin_is_unstable_node() {
    let p = Plane::new(OdeModel::new(&compile(VDP)), "x1", "x2").unwrap();
    let fps = p.fixed_points((-3.0, 3.0), (-2.0, 2.0), 9);
    assert_eq!(fps.len(), 1, "{fps:?}");
    let fp = &fps[0];
    assert!(fp.x.abs() < 1e-12 && fp.y.abs() < 1e-12);
    assert!((fp.jacobian[0][0] - 3.0).abs() < 1e-12 && (fp.jacobian[1][0] + 1.0 / 3.0).abs() < 1e-12);
    assert!((fp.eigenvalues[0].0 - 2.618).abs() < 5e-4 && (fp.eigenvalues[1].0 - 0.382).abs() < 5e-4, "{:?}", fp.eigenvalues);
    assert_eq!(fp.kind, FixedPointKind::UnstableNode);
    assert_eq!(fp.kind.to_string(), "unstable node");
}

#[test]
fn fhn_fixed_points_and_stability() {
    let p0 = fhn(0.0);
    let fps = p0.fixed_points((-2.5, 2.5), (-2.0, 2.0), 12);
    assert_eq!(fps.len(), 1, "{fps:?}");
    assert!((fps[0].x - 1.199).abs() < 0.002 && (fps[0].y + 0.624).abs() < 0.002, "{:?}", fps[0]);
    assert_eq!(fps[0].kind, FixedPointKind::StableSpiral);

    let p4 = fhn(-0.4);
    let fps = p4.fixed_points((-2.5, 2.5), (-2.0, 2.0), 12);
    assert_eq!(fps.len(), 1, "{fps:?}");
    let fp = &fps[0];
    assert!((fp.x - 0.907).abs() < 0.002 && (fp.y + 0.258).abs() < 0.002, "{fp:?}");
    assert_eq!(fp.kind, FixedPointKind::UnstableSpiral);
    assert_eq!(fp.readout(), "unstable spiral (τ = 0.268, Δ = 0.857)");
    // symbolic and finite-difference Jacobians agree
    let jf = p4.jacobian_fd(fp.x, fp.y, 1e-6).unwrap();
    for (rf, ra) in jf.iter().zip(&fp.jacobian) {
        for (f, a) in rf.iter().zip(ra) {
            assert!((f - a).abs() < 1e-7);
        }
    }
}

#[test]
fn fhn_nullclines_match_closed_form() {
    let i = -0.4;
    let n = fhn(i).nullclines((-2.5, 2.5), (-2.0, 2.0), 101, 81).unwrap();
    assert!(!n.x_null.is_empty() && !n.y_null.is_empty());
    // x-nullcline: x2 = x1^3/3 - x1 - I; the cubic is linear-interpolated, so the band is the grid error
    let mut worst = 0.0f64;
    for line in &n.x_null {
        for &(x1, x2) in line {
            worst = worst.max((x2 - (x1 * x1 * x1 / 3.0 - x1 - i)).abs());
        }
    }
    assert!(worst < 2e-3, "x-nullcline error {worst}");
    // y-nullcline is a straight line x2 = (0.7 - x1)/0.8: linear interpolation is exact
    for line in &n.y_null {
        for &(x1, x2) in line {
            assert!((x2 - (0.7 - x1) / 0.8).abs() < 1e-9);
        }
    }
}

#[test]
fn fhn_limit_cycle_period_and_hopf() {
    let p = fhn(-0.4);
    let x0 = p.model.initial_state().unwrap();
    let tr = rk4(&p.model, &x0, 0.0, 0.01, 20_000, 1).unwrap();
    let per = period(&tr.t, &tr.column(0)).unwrap();
    assert!((per - 11.23).abs() < 0.05, "period {per}");

    let m = p.model.clone();
    let values = linspace(-0.5, -0.2, 31);
    let scan = scan_fixed_points(&m, "I", &values, "x1", "x2", (-2.5, 2.5), (-2.0, 2.0)).unwrap();
    let h = hopf_crossings(&scan);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!((h[0] + 0.3465).abs() < 0.002, "hopf at {}", h[0]);
    let amp = with_amplitudes(&m, "I", scan, "x1", 0.02, 200.0, 50.0).unwrap();
    let at = |v: f64| amp.iter().find(|p| (p.value - v).abs() < 1e-9).unwrap().amplitude.unwrap();
    assert!(at(-0.4) > 1.0 && at(-0.2) < 0.1, "{} {}", at(-0.4), at(-0.2));
}

#[test]
fn linear_oscillator_rk4_matches_cosine() {
    let src = r#"
component osc : neuron {
  id "test.linear_osc"; version "0.1.0"; rung 1; differentiable none;
  state x1 : 1 = 1;
  state x2 : 1 = 0;
  port out spikes : Spikes;
  solver rk4; max_dt 0.1 ms;
  dynamics { d(x1)/dt = x2/(1 ms); d(x2)/dt = -2*x1/(1 ms); }
}"#;
    let m = OdeModel::new(&compile(src));
    let tr = rk4(&m, &m.initial_state().unwrap(), 0.0, 0.01, 2000, 1).unwrap();
    let err = tr.t.iter().zip(tr.column(0)).map(|(t, x)| (x - (2f64.sqrt() * t).cos()).abs()).fold(0.0, f64::max);
    assert!(err < 1e-6, "{err}");
    let fp = Plane::new(m, "x1", "x2").unwrap().fixed_point_at(0.0, 0.0).unwrap();
    assert_eq!(fp.kind, FixedPointKind::Center);
}
