//! Sampled signals: interpolation, window statistics, threshold crossings, reference comparison.
use crate::spikes::Window;
use serde::{Deserialize, Serialize};

/// Samples `y[k]` at strictly increasing times `t[k]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub t: Vec<f64>,
    pub y: Vec<f64>,
}

/// Difference between a simulated trace and a reference at the reference sample times.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceDiff {
    pub max_abs: f64,
    pub rms: f64,
    /// Reference time of the largest deviation.
    pub t_max: f64,
    pub n: usize,
}

impl Trace {
    pub fn new(t: Vec<f64>, y: Vec<f64>) -> Trace {
        Trace { t, y }
    }

    pub fn len(&self) -> usize {
        self.t.len()
    }

    pub fn is_empty(&self) -> bool {
        self.t.is_empty()
    }

    /// Linear interpolation; exact at samples; None outside [t_first, t_last] (with a 1e-9 relative slack).
    pub fn value_at(&self, t: f64) -> Option<f64> {
        let n = self.t.len();
        if n == 0 {
            return None;
        }
        let slack = 1e-9 * (1.0 + t.abs());
        if t < self.t[0] - slack || t > self.t[n - 1] + slack {
            return None;
        }
        let k = self.t.partition_point(|&s| s < t);
        if k == 0 {
            return Some(self.y[0]);
        }
        if k >= n {
            return Some(self.y[n - 1]);
        }
        if (self.t[k] - t).abs() <= slack {
            return Some(self.y[k]);
        }
        let (t0, t1, y0, y1) = (self.t[k - 1], self.t[k], self.y[k - 1], self.y[k]);
        Some(y0 + (y1 - y0) * (t - t0) / (t1 - t0))
    }

    /// Samples with t in the window.
    pub fn window(&self, w: Window) -> Trace {
        let (t, y) = self.t.iter().zip(&self.y).filter(|(t, _)| w.contains(**t)).map(|(t, y)| (*t, *y)).unzip();
        Trace { t, y }
    }

    pub fn max(&self) -> Option<f64> {
        self.y.iter().copied().max_by(f64::total_cmp)
    }

    pub fn min(&self) -> Option<f64> {
        self.y.iter().copied().min_by(f64::total_cmp)
    }

    pub fn mean(&self) -> Option<f64> {
        crate::spikes::mean(&self.y)
    }

    /// Times of upward crossings `y[k-1] < level <= y[k]`, linearly interpolated.
    pub fn crossings_up(&self, level: f64) -> Vec<f64> {
        (1..self.y.len())
            .filter(|&k| self.y[k - 1] < level && self.y[k] >= level)
            .map(|k| {
                let (y0, y1) = (self.y[k - 1], self.y[k]);
                self.t[k - 1] + (self.t[k] - self.t[k - 1]) * (level - y0) / (y1 - y0)
            })
            .collect()
    }
}

/// Velocity in mm/ms from two crossing times and the distance between the probes.
pub fn conduction_velocity(t_a: f64, t_b: f64, distance_mm: f64) -> f64 {
    (distance_mm / (t_b - t_a)).abs()
}

/// Compares `sim` (interpolated) against every reference sample whose time lies in `w` and inside
/// the simulated time range. None if no reference sample qualifies.
pub fn compare_to_reference(sim: &Trace, reference: &Trace, w: Window) -> Option<TraceDiff> {
    let mut d = TraceDiff { max_abs: 0.0, rms: 0.0, t_max: f64::NAN, n: 0 };
    let mut sq = 0.0;
    for (&t, &r) in reference.t.iter().zip(&reference.y) {
        if !w.contains(t) {
            continue;
        }
        let Some(s) = sim.value_at(t) else { continue };
        let e = (s - r).abs();
        if d.n == 0 || e > d.max_abs || (e.is_nan() && !d.max_abs.is_nan()) {
            d.max_abs = e;
            d.t_max = t;
        }
        sq += e * e;
        d.n += 1;
    }
    (d.n > 0).then(|| TraceDiff { rms: (sq / d.n as f64).sqrt(), ..d })
}

/// Max |a − b| over the samples both traces share (same time within 1e-9 relative).
pub fn max_abs_diff(a: &Trace, b: &Trace) -> Option<f64> {
    let mut best: Option<f64> = None;
    for (&t, &y) in a.t.iter().zip(&a.y) {
        let k = b.t.partition_point(|&s| s < t - 1e-9 * (1.0 + t.abs()));
        if k < b.t.len() && (b.t[k] - t).abs() <= 1e-9 * (1.0 + t.abs()) {
            let e = (y - b.y[k]).abs();
            best = Some(best.map_or(e, |m: f64| if e.is_nan() { f64::NAN } else { m.max(e) }));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolation_and_crossings() {
        let tr = Trace::new(vec![1.0, 2.0, 3.0, 4.0], vec![0.0, 10.0, -10.0, 10.0]);
        assert_eq!(tr.value_at(1.5), Some(5.0));
        assert_eq!(tr.value_at(2.0), Some(10.0));
        assert_eq!(tr.value_at(0.5), None);
        assert_eq!(tr.crossings_up(5.0), vec![1.5, 3.75]);
        assert_eq!(tr.window(Window::new(2.0, 4.0)).y, vec![10.0, -10.0]);
        assert_eq!((tr.max(), tr.min()), (Some(10.0), Some(-10.0)));
        assert_eq!(conduction_velocity(1.0, 3.5, 1.0), 0.4);
        let r = Trace::new(vec![1.5, 2.5, 9.0], vec![5.0, 1.0, 0.0]);
        let d = compare_to_reference(&tr, &r, Window::all()).unwrap();
        assert_eq!(d.n, 2);
        assert_eq!(d.max_abs, 1.0);
        assert_eq!(d.t_max, 2.5);
        let b = Trace::new(vec![2.0, 3.0, 5.0], vec![9.0, -10.0, 0.0]);
        assert_eq!(max_abs_diff(&tr, &b), Some(1.0));
    }
}
