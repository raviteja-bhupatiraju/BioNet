//! Parameter scans: fixed points and their stability per parameter value, Hopf detection, and
//! limit-cycle amplitude by simulation.
use crate::model::{rk4_step, ModelError, OdeModel};
use crate::plane::{FixedPoint, Plane};

#[derive(Clone, Debug, PartialEq)]
pub struct BifPoint {
    pub value: f64,
    pub fixed_points: Vec<FixedPoint>,
    /// Filled by `with_amplitudes` (max − min of one state on the attractor).
    pub amplitude: Option<f64>,
}

/// Fixed points of the (x, y) plane for every parameter value (Newton from a 12×12 seed grid).
pub fn scan_fixed_points(
    m: &OdeModel,
    param: &str,
    values: &[f64],
    x: &str,
    y: &str,
    xr: (f64, f64),
    yr: (f64, f64),
) -> Result<Vec<BifPoint>, ModelError> {
    values
        .iter()
        .map(|&v| {
            let mut mm = m.clone();
            mm.set_param(param, v)?;
            let plane = Plane::new(mm, x, y)?;
            Ok(BifPoint { value: v, fixed_points: plane.fixed_points(xr, yr, 12), amplitude: None })
        })
        .collect()
}

/// Parameter values (linearly interpolated) where the trace of a fixed point changes sign while
/// its determinant stays positive: candidate Hopf bifurcations. Consecutive scan points are
/// matched by the nearest fixed point.
pub fn hopf_crossings(scan: &[BifPoint]) -> Vec<f64> {
    let mut out = Vec::new();
    for w in scan.windows(2) {
        for a in &w[0].fixed_points {
            let nearest = w[1].fixed_points.iter().min_by(|p, q| {
                let dp = (p.x - a.x).hypot(p.y - a.y);
                let dq = (q.x - a.x).hypot(q.y - a.y);
                dp.partial_cmp(&dq).unwrap_or(std::cmp::Ordering::Equal)
            });
            if let Some(b) = nearest {
                if a.det > 0.0 && b.det > 0.0 && (a.trace < 0.0) != (b.trace < 0.0) {
                    let s = a.trace / (a.trace - b.trace);
                    out.push(w[0].value + s * (w[1].value - w[0].value));
                }
            }
        }
    }
    out
}

/// Max − min of `state` over `t_measure` after a transient of `t_transient`, RK4 with step `dt`,
/// starting from the model's initial state.
pub fn limit_cycle_amplitude(m: &OdeModel, state: &str, dt: f64, t_transient: f64, t_measure: f64) -> Result<f64, ModelError> {
    let i = m.state_index(state).ok_or_else(|| ModelError::UnknownState(state.into()))?;
    let mut x = m.initial_state()?;
    let n0 = (t_transient / dt).round() as usize;
    let n1 = (t_measure / dt).round() as usize;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for k in 0..n0 + n1 {
        x = rk4_step(m, k as f64 * dt, &x, dt).map_err(ModelError::from)?;
        if k >= n0 {
            lo = lo.min(x[i]);
            hi = hi.max(x[i]);
        }
    }
    Ok(hi - lo)
}

/// Adds the attractor amplitude of `state` to every scan point.
pub fn with_amplitudes(
    m: &OdeModel,
    param: &str,
    scan: Vec<BifPoint>,
    state: &str,
    dt: f64,
    t_transient: f64,
    t_measure: f64,
) -> Result<Vec<BifPoint>, ModelError> {
    scan.into_iter()
        .map(|mut p| {
            let mut mm = m.clone();
            mm.set_param(param, p.value)?;
            p.amplitude = Some(limit_cycle_amplitude(&mm, state, dt, t_transient, t_measure)?);
            Ok(p)
        })
        .collect()
}

/// Period of the last full oscillation of `y` (time between the last two upward crossings of the
/// mean of the second half), None if fewer than two crossings.
pub fn period(t: &[f64], y: &[f64]) -> Option<f64> {
    let half = y.len() / 2;
    let tail = &y[half..];
    if tail.is_empty() {
        return None;
    }
    let level = tail.iter().sum::<f64>() / tail.len() as f64;
    let ups = crate::trace::Trace { t: t.to_vec(), y: y.to_vec() }.crossings_up(level);
    let ups: Vec<f64> = ups.into_iter().filter(|&c| c >= t[half]).collect();
    (ups.len() >= 2).then(|| ups[ups.len() - 1] - ups[ups.len() - 2])
}
