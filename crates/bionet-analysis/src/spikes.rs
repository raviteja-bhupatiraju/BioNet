//! Spike-train metrics. A spike list is `(neuron, t_ms)` pairs in any order.
use serde::{Deserialize, Serialize};

/// Half-open time window [t0, t1) in ms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub t0: f64,
    pub t1: f64,
}

impl Window {
    pub fn new(t0: f64, t1: f64) -> Window {
        Window { t0, t1 }
    }
    pub fn all() -> Window {
        Window { t0: f64::NEG_INFINITY, t1: f64::INFINITY }
    }
    pub fn contains(&self, t: f64) -> bool {
        t >= self.t0 && t < self.t1
    }
    pub fn len_ms(&self) -> f64 {
        self.t1 - self.t0
    }
}

/// Histogram: `counts[i]` belongs to [edges[i], edges[i+1]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Histogram {
    pub edges: Vec<f64>,
    pub counts: Vec<f64>,
}

fn selected(neurons: Option<&[u32]>, n: u32) -> bool {
    neurons.is_none_or(|v| v.contains(&n))
}

pub fn spike_count(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> usize {
    sp.iter().filter(|(n, t)| selected(neurons, *n) && w.contains(*t)).count()
}

/// Sorted spike times of one neuron in the window.
pub fn spike_times(sp: &[(u32, f64)], neuron: u32, w: Window) -> Vec<f64> {
    let mut v: Vec<f64> = sp.iter().filter(|(n, t)| *n == neuron && w.contains(*t)).map(|(_, t)| *t).collect();
    v.sort_by(f64::total_cmp);
    v
}

/// Mean rate in Hz over `n_neurons` neurons.
pub fn rate_hz(sp: &[(u32, f64)], neurons: Option<&[u32]>, n_neurons: usize, w: Window) -> f64 {
    let c = spike_count(sp, neurons, w) as f64;
    c / (n_neurons.max(1) as f64 * w.len_ms() / 1000.0)
}

/// Interspike intervals of every selected neuron (both spikes inside the window), pooled.
pub fn isis(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> Vec<f64> {
    let mut by: std::collections::BTreeMap<u32, Vec<f64>> = std::collections::BTreeMap::new();
    for &(n, t) in sp {
        if selected(neurons, n) && w.contains(t) {
            by.entry(n).or_default().push(t);
        }
    }
    by.into_values()
        .flat_map(|mut v| {
            v.sort_by(f64::total_cmp);
            v.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>()
        })
        .collect()
}

pub fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

/// Population standard deviation (divides by n).
pub fn std_dev(v: &[f64]) -> Option<f64> {
    let m = mean(v)?;
    Some((v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64).sqrt())
}

pub fn isi_mean(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> Option<f64> {
    mean(&isis(sp, neurons, w))
}

/// Coefficient of variation of the pooled ISIs; None with fewer than 2 ISIs.
pub fn isi_cv(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> Option<f64> {
    let v = isis(sp, neurons, w);
    if v.len() < 2 {
        return None;
    }
    Some(std_dev(&v)? / mean(&v)?)
}

pub fn first_spike(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> Option<f64> {
    sp.iter().filter(|(n, t)| selected(neurons, *n) && w.contains(*t)).map(|(_, t)| *t).min_by(f64::total_cmp)
}

/// Equal-width histogram of `values` over [lo, hi); values outside are dropped.
pub fn histogram(values: &[f64], lo: f64, hi: f64, bins: usize) -> Histogram {
    let bins = bins.max(1);
    let width = (hi - lo) / bins as f64;
    let edges = (0..=bins).map(|i| lo + i as f64 * width).collect();
    let mut counts = vec![0.0; bins];
    for &v in values {
        if v >= lo && v < hi {
            let k = (((v - lo) / width) as usize).min(bins - 1);
            counts[k] += 1.0;
        }
    }
    Histogram { edges, counts }
}

/// Peri-stimulus time histogram as a rate in Hz per bin, averaged over `n` neurons or trials.
pub fn psth(sp: &[(u32, f64)], n: usize, w: Window, bin_ms: f64) -> Histogram {
    let bins = ((w.len_ms() / bin_ms).round() as usize).max(1);
    let times: Vec<f64> = sp.iter().map(|(_, t)| *t).collect();
    let mut h = histogram(&times, w.t0, w.t0 + bins as f64 * bin_ms, bins);
    let k = 1000.0 / (bin_ms * n.max(1) as f64);
    h.counts.iter_mut().for_each(|c| *c *= k);
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_metrics() {
        let sp = vec![(0, 10.0), (0, 20.0), (0, 40.0), (1, 15.0), (1, 25.0)];
        let w = Window::new(0.0, 100.0);
        assert_eq!(spike_count(&sp, None, w), 5);
        assert_eq!(spike_count(&sp, Some(&[1]), w), 2);
        assert_eq!(spike_times(&sp, 0, Window::new(10.0, 40.0)), vec![10.0, 20.0]);
        assert_eq!(rate_hz(&sp, None, 2, w), 25.0);
        let mut is = isis(&sp, None, w);
        is.sort_by(f64::total_cmp);
        assert_eq!(is, vec![10.0, 10.0, 20.0]);
        assert!((isi_mean(&sp, None, w).unwrap() - 40.0 / 3.0).abs() < 1e-12);
        let cv = isi_cv(&sp, None, w).unwrap();
        assert!((cv - (200.0f64 / 9.0).sqrt() / (40.0 / 3.0)).abs() < 1e-12);
        assert_eq!(first_spike(&sp, Some(&[1]), w), Some(15.0));
        assert_eq!(first_spike(&sp, None, Window::new(50.0, 60.0)), None);
        assert_eq!(isi_cv(&[(0, 1.0), (0, 2.0)], None, w), None);
        let h = psth(&sp, 2, Window::new(0.0, 50.0), 10.0);
        assert_eq!(h.counts, vec![0.0, 100.0, 100.0, 0.0, 50.0]);
    }
}
