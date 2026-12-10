//! The minimal metrics vocabulary, computed from `SimResults`.
//!
//! Definitions (all over the half-open window [t_start, t_end), absolute ms):
//! - spike_count: total spikes of the selected neurons.
//! - mean_rate: spike_count / (n_selected * window_s), in Hz (window_s = window ms / 1000).
//! - first_spike_time: earliest spike time of any selected neuron (ms, absolute); undefined if none.
//! - isi_cv: per neuron with >= 2 ISIs (>= 3 spikes): population std / mean of its ISIs
//!   (std divides by n, not n-1); averaged over those neurons; undefined if no such neuron.
//! - v_max: maximum sample of the probed state (default "v") over the selected probed neurons;
//!   error if nothing is probed for that pop/state, undefined if no sample falls in the window.
use crate::format::{Metric, MetricQuery};
use crate::results::SimResults;

#[derive(Clone, Debug, PartialEq)]
pub enum MetricError {
    BadWindow,
    NeuronOutOfRange { pop: String, neuron: u32, size: u32 },
    NoProbe { pop: String, state: String },
    /// Extended metrics: a malformed query or a selection that is not recorded.
    Invalid(String),
}

impl std::fmt::Display for MetricError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetricError::BadWindow => write!(f, "window end must be after window start"),
            MetricError::NeuronOutOfRange { pop, neuron, size } => {
                write!(f, "neuron {neuron} out of range for population {pop} of size {size}")
            }
            MetricError::NoProbe { pop, state } => write!(f, "no probe recorded for {pop}.{state}"),
            MetricError::Invalid(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for MetricError {}

/// Evaluate one metric. `pop_size` is the population's size from the lesson network.
/// `Ok(None)` = metric undefined for this data (see module docs).
pub fn evaluate(q: &MetricQuery, r: &SimResults, pop_size: u32) -> Result<Option<f64>, MetricError> {
    if !(q.window.t_end_ms > q.window.t_start_ms) {
        return Err(MetricError::BadWindow);
    }
    let selected: Vec<u32> = match &q.neurons {
        Some(list) => {
            if let Some(&bad) = list.iter().find(|&&n| n >= pop_size) {
                return Err(MetricError::NeuronOutOfRange { pop: q.pop.clone(), neuron: bad, size: pop_size });
            }
            list.clone()
        }
        None => (0..pop_size).collect(),
    };
    if q.metric == Metric::VMax {
        let state = q.state.as_deref().unwrap_or("v");
        let mut any_trace = false;
        let mut best: Option<f64> = None;
        for tr in r.probes.iter().filter(|p| p.pop == q.pop && p.state == state) {
            if q.neurons.is_some() && !selected.contains(&tr.neuron) {
                continue;
            }
            any_trace = true;
            for &(t, x) in &tr.samples {
                if q.window.contains(t) {
                    let x = x as f64;
                    best = Some(best.map_or(x, |b: f64| b.max(x)));
                }
            }
        }
        if !any_trace {
            return Err(MetricError::NoProbe { pop: q.pop.clone(), state: state.to_string() });
        }
        return Ok(best);
    }
    let trains = spike_trains(r, &q.pop, &selected, q);
    let total: usize = trains.iter().map(|t| t.len()).sum();
    Ok(match q.metric {
        Metric::SpikeCount => Some(total as f64),
        Metric::MeanRate => {
            if selected.is_empty() {
                None
            } else {
                Some(total as f64 / (selected.len() as f64 * q.window.duration_ms() / 1000.0))
            }
        }
        Metric::FirstSpikeTime => trains.iter().filter_map(|t| t.first().copied()).min_by(|a, b| a.total_cmp(b)),
        Metric::IsiCv => {
            let cvs: Vec<f64> = trains.iter().filter_map(|t| cv_of_train(t)).collect();
            if cvs.is_empty() {
                None
            } else {
                Some(cvs.iter().sum::<f64>() / cvs.len() as f64)
            }
        }
        Metric::VMax => unreachable!(),
    })
}

/// Sorted spike times in the window, one Vec per selected neuron (same order as `selected`).
fn spike_trains(r: &SimResults, pop: &str, selected: &[u32], q: &MetricQuery) -> Vec<Vec<f64>> {
    let mut trains = vec![Vec::new(); selected.len()];
    if let Some(sp) = r.spikes.get(pop) {
        for &(n, t) in sp {
            if !q.window.contains(t) {
                continue;
            }
            if let Some(k) = selected.iter().position(|&s| s == n) {
                trains[k].push(t);
            }
        }
    }
    for t in &mut trains {
        t.sort_by(|a, b| a.total_cmp(b));
    }
    trains
}

/// CV of the inter-spike intervals of a sorted train; None if fewer than 2 ISIs.
fn cv_of_train(t: &[f64]) -> Option<f64> {
    if t.len() < 3 {
        return None;
    }
    let isi: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let n = isi.len() as f64;
    let mean = isi.iter().sum::<f64>() / n;
    if mean <= 0.0 {
        return None;
    }
    let var = isi.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
    Some(var.sqrt() / mean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Window;
    use crate::results::ProbeTrace;

    fn q(metric: Metric, neurons: Option<Vec<u32>>, a: f64, b: f64) -> MetricQuery {
        MetricQuery { metric, pop: "p".into(), neurons, window: Window { t_start_ms: a, t_end_ms: b }, state: None }
    }

    fn results() -> SimResults {
        let mut r = SimResults::default();
        // neuron 0: 10, 20, 30, 45 ms; neuron 1: 5 ms. Deliberately unsorted.
        r.spikes.insert("p".into(), vec![(0, 20.0), (1, 5.0), (0, 10.0), (0, 45.0), (0, 30.0)]);
        r.probes.push(ProbeTrace {
            pop: "p".into(),
            state: "v".into(),
            neuron: 0,
            samples: vec![(0.0, -65.0), (0.1, -60.0), (0.2, -49.5), (0.3, -65.0)],
        });
        r
    }

    fn approx(x: Option<f64>, want: f64) {
        let x = x.expect("metric undefined");
        assert!((x - want).abs() < 1e-4, "got {x}, want {want}");
    }

    #[test]
    fn single_neuron_metrics() {
        let r = results();
        let one = Some(vec![0]);
        approx(evaluate(&q(Metric::SpikeCount, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 4.0);
        approx(evaluate(&q(Metric::MeanRate, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 80.0);
        approx(evaluate(&q(Metric::FirstSpikeTime, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 10.0);
        // ISIs 10, 10, 15: mean 11.6667, population std 2.3570, cv 0.20203
        approx(evaluate(&q(Metric::IsiCv, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 0.20203);
        // window [15, 50): spikes 20, 30, 45
        approx(evaluate(&q(Metric::SpikeCount, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 3.0);
        approx(evaluate(&q(Metric::MeanRate, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 85.714_285);
        approx(evaluate(&q(Metric::FirstSpikeTime, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 20.0);
        approx(evaluate(&q(Metric::IsiCv, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 0.2);
        // half-open: spike at exactly 45.0 excluded from [0, 45)
        approx(evaluate(&q(Metric::SpikeCount, one, 0.0, 45.0), &r, 2).unwrap(), 3.0);
    }

    #[test]
    fn population_metrics() {
        let r = results();
        approx(evaluate(&q(Metric::SpikeCount, None, 0.0, 50.0), &r, 2).unwrap(), 5.0);
        approx(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &r, 2).unwrap(), 50.0);
        approx(evaluate(&q(Metric::FirstSpikeTime, None, 0.0, 50.0), &r, 2).unwrap(), 5.0);
        // neuron 1 has no ISIs, so the cv is neuron 0's
        approx(evaluate(&q(Metric::IsiCv, None, 0.0, 50.0), &r, 2).unwrap(), 0.20203);
        // a silent third neuron lowers the mean rate: 5 / (3 * 0.05 s)
        approx(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &r, 3).unwrap(), 33.333_333);
    }

    #[test]
    fn undefined_cases() {
        let r = results();
        let two = Some(vec![1]);
        assert_eq!(evaluate(&q(Metric::IsiCv, two.clone(), 0.0, 50.0), &r, 2).unwrap(), None);
        assert_eq!(evaluate(&q(Metric::FirstSpikeTime, two, 6.0, 50.0), &r, 2).unwrap(), None);
        let empty = SimResults::default();
        assert_eq!(evaluate(&q(Metric::SpikeCount, None, 0.0, 50.0), &empty, 2).unwrap(), Some(0.0));
        assert_eq!(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &empty, 2).unwrap(), Some(0.0));
    }

    #[test]
    fn v_max() {
        let r = results();
        approx(evaluate(&q(Metric::VMax, None, 0.0, 0.25), &r, 2).unwrap(), -49.5);
        approx(evaluate(&q(Metric::VMax, None, 0.25, 1.0), &r, 2).unwrap(), -65.0);
        assert_eq!(evaluate(&q(Metric::VMax, None, 5.0, 6.0), &r, 2).unwrap(), None);
        assert_eq!(
            evaluate(&q(Metric::VMax, Some(vec![1]), 0.0, 1.0), &r, 2),
            Err(MetricError::NoProbe { pop: "p".into(), state: "v".into() })
        );
        let mut other = q(Metric::VMax, None, 0.0, 1.0);
        other.state = Some("g".into());
        assert!(matches!(evaluate(&other, &r, 2), Err(MetricError::NoProbe { .. })));
    }

    #[test]
    fn errors() {
        let r = results();
        assert_eq!(evaluate(&q(Metric::SpikeCount, None, 5.0, 5.0), &r, 2), Err(MetricError::BadWindow));
        assert_eq!(
            evaluate(&q(Metric::SpikeCount, Some(vec![2]), 0.0, 5.0), &r, 2),
            Err(MetricError::NeuronOutOfRange { pop: "p".into(), neuron: 2, size: 2 })
        );
    }
}
