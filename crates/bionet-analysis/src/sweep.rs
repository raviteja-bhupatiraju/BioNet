//! Parameter sweep tables and f-I curves.
use crate::spikes::{rate_hz, Window};
use serde::{Deserialize, Serialize};

/// One metric value (None = undefined) per parameter value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepTable {
    pub param: String,
    pub rows: Vec<(f64, Option<f64>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Monotone {
    Increasing,
    Nondecreasing,
    Decreasing,
}

/// Evenly spaced inclusive range of `n >= 2` values (n = 1 gives `[lo]`).
pub fn linspace(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    match n {
        0 => vec![],
        1 => vec![lo],
        _ => (0..n).map(|i| lo + (hi - lo) * i as f64 / (n - 1) as f64).collect(),
    }
}

/// Firing rate (Hz) of one neuron per sweep point. `spikes[k]` belongs to `values[k]`.
pub fn fi_curve(param: &str, values: &[f64], spikes: &[Vec<(u32, f64)>], neuron: u32, w: Window) -> SweepTable {
    let rows = values.iter().zip(spikes).map(|(&v, sp)| (v, Some(rate_hz(sp, Some(&[neuron]), 1, w)))).collect();
    SweepTable { param: param.to_string(), rows }
}

/// First parameter value whose metric is defined and > level.
pub fn first_above(t: &SweepTable, level: f64) -> Option<f64> {
    t.rows.iter().find(|(_, m)| m.is_some_and(|m| m > level)).map(|(v, _)| *v)
}

/// Every metric defined and monotone in sweep order.
pub fn monotone(t: &SweepTable, kind: Monotone) -> bool {
    let Some(vals) = t.rows.iter().map(|(_, m)| *m).collect::<Option<Vec<f64>>>() else { return false };
    vals.windows(2).all(|w| match kind {
        Monotone::Increasing => w[1] > w[0],
        Monotone::Nondecreasing => w[1] >= w[0],
        Monotone::Decreasing => w[1] < w[0],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_helpers() {
        assert_eq!(linspace(0.0, 1.0, 3), vec![0.0, 0.5, 1.0]);
        let sp = vec![vec![], vec![(0, 10.0)], vec![(0, 10.0), (0, 20.0), (1, 5.0)]];
        let t = fi_curve("i_e", &[1.0, 2.0, 3.0], &sp, 0, Window::new(0.0, 100.0));
        assert_eq!(t.rows, vec![(1.0, Some(0.0)), (2.0, Some(10.0)), (3.0, Some(20.0))]);
        assert_eq!(first_above(&t, 5.0), Some(2.0));
        assert!(monotone(&t, Monotone::Increasing));
        assert!(!monotone(&SweepTable { param: "p".into(), rows: vec![(1.0, None)] }, Monotone::Increasing));
    }
}
