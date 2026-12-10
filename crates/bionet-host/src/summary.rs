//! Per-run summary metrics (spike counts, rates, ISI statistics, probe extrema) used by sweeps and the app.
//!
//! Window: steps `k` with `from < k <= steps`, `from = step_at(window_from_ms, dt_ms)` (clamped to `steps`).
//! Spike time of step `k` is `k * dt_ms`. ISIs are taken between consecutive spikes of the same neuron that both lie
//! in the window, pooled over all neurons of the population.
use crate::record::{step_at, RunResult};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopSummary {
    pub pop: String,
    pub size: u32,
    /// Spikes in the window.
    pub spikes: u64,
    /// spikes / (size * window duration), in Hz (0 for an empty window).
    pub rate_hz: f64,
    pub mean_isi_ms: Option<f64>,
    /// Coefficient of variation of the pooled ISIs (population std / mean); needs >= 2 ISIs.
    pub cv_isi: Option<f64>,
    /// 1000 / mean_isi_ms: the steady firing rate of a regular neuron, free of window-edge quantisation.
    pub isi_rate_hz: Option<f64>,
    pub first_spike_ms: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeSummary {
    /// `"{pop}.{state}[{neuron}]"`
    pub key: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
    /// Value at the last recorded step in the window.
    pub last: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunSummary {
    pub content_hash: String,
    pub restarts: u32,
    pub replay_divergences: u64,
    pub pops: Vec<PopSummary>,
    pub probes: Vec<ProbeSummary>,
}

/// Column key of one probed neuron: `"{pop}.{state}[{neuron}]"` (book-gap §7.1 probe syntax).
pub fn probe_column_key(pop: &str, state: &str, neuron: u32) -> String {
    format!("{pop}.{state}[{neuron}]")
}

pub fn summarize(r: &RunResult, window_from_ms: f64) -> RunSummary {
    let from = step_at(window_from_ms, r.dt_ms).min(r.steps);
    let dur_ms = (r.steps - from) as f64 * r.dt_ms;
    let in_win = |k: u64| k > from && k <= r.steps;
    let pops = r
        .spikes
        .iter()
        .map(|p| {
            let mut last: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
            let mut isis: Vec<f64> = Vec::new();
            let mut spikes = 0u64;
            let mut first: Option<u64> = None;
            for (&k, &n) in p.steps.iter().zip(&p.neurons) {
                if !in_win(k) {
                    continue;
                }
                spikes += 1;
                first = Some(first.map_or(k, |f| f.min(k)));
                if let Some(prev) = last.insert(n, k) {
                    isis.push((k - prev) as f64 * r.dt_ms);
                }
            }
            let rate_hz = if dur_ms > 0.0 && p.size > 0 { spikes as f64 / (p.size as f64 * dur_ms) * 1000.0 } else { 0.0 };
            let mean = if isis.is_empty() { None } else { Some(isis.iter().sum::<f64>() / isis.len() as f64) };
            let cv = match mean {
                Some(m) if isis.len() >= 2 && m > 0.0 => {
                    let var = isis.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / isis.len() as f64;
                    Some(var.sqrt() / m)
                }
                _ => None,
            };
            PopSummary {
                pop: p.pop.clone(),
                size: p.size,
                spikes,
                rate_hz,
                mean_isi_ms: mean,
                cv_isi: cv,
                isi_rate_hz: mean.filter(|m| *m > 0.0).map(|m| 1000.0 / m),
                first_spike_ms: first.map(|k| k as f64 * r.dt_ms),
            }
        })
        .collect();
    let mut probes = Vec::new();
    for t in &r.probes {
        for (col, &n) in t.neurons.iter().enumerate() {
            let vals: Vec<f64> = t
                .steps
                .iter()
                .zip(&t.values)
                .filter(|(k, _)| in_win(**k))
                .filter_map(|(_, row)| row.get(col).map(|v| *v as f64))
                .collect();
            let (min, max, mean, last) = if vals.is_empty() {
                (None, None, None, None)
            } else {
                (
                    Some(vals.iter().copied().fold(f64::INFINITY, f64::min)),
                    Some(vals.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
                    Some(vals.iter().sum::<f64>() / vals.len() as f64),
                    vals.last().copied(),
                )
            };
            probes.push(ProbeSummary { key: probe_column_key(&t.pop, &t.state, n), min, max, mean, last });
        }
    }
    RunSummary {
        content_hash: r.content_hash.clone(),
        restarts: r.restarts,
        replay_divergences: r.replay_divergences,
        pops,
        probes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{PopSpikes, ProbeTrace};

    fn result() -> RunResult {
        RunResult {
            format: "bionet-result/1".into(),
            engine: "x".into(),
            engine_version: "x".into(),
            protocol: 1,
            host_version: "0".into(),
            seed: 1,
            dt_ms: 0.5,
            steps: 100,
            input_hash: String::new(),
            content_hash: "h".into(),
            restarts: 0,
            replay_divergences: 0,
            total_spikes: 0,
            spikes: vec![
                // neuron 0 at steps 10, 30, 50, 70 (ISI 10 ms); neuron 1 at 20, 60 (ISI 20 ms)
                PopSpikes { pop: "a".into(), size: 2, steps: vec![10, 20, 30, 50, 60, 70], neurons: vec![0, 1, 0, 0, 1, 0] },
                PopSpikes { pop: "b".into(), size: 3, steps: vec![], neurons: vec![] },
            ],
            probes: vec![ProbeTrace {
                pop: "a".into(),
                state: "v".into(),
                neurons: vec![4, 7],
                steps: vec![1, 2, 3],
                values: vec![vec![1.0, -1.0], vec![3.0, -2.0], vec![2.0, -3.0]],
            }],
        }
    }

    #[test]
    fn full_window() {
        let s = summarize(&result(), 0.0);
        let a = &s.pops[0];
        assert_eq!(a.spikes, 6);
        assert!((a.rate_hz - 6.0 / (2.0 * 50.0) * 1000.0).abs() < 1e-9);
        // ISIs: 10, 10, 10 (neuron 0) and 20 (neuron 1) -> mean 12.5
        assert!((a.mean_isi_ms.unwrap() - 12.5).abs() < 1e-12);
        assert!((a.isi_rate_hz.unwrap() - 80.0).abs() < 1e-9);
        let cv = (((2.5f64 * 2.5) * 3.0 + 7.5 * 7.5) / 4.0).sqrt() / 12.5;
        assert!((a.cv_isi.unwrap() - cv).abs() < 1e-12);
        assert_eq!(a.first_spike_ms, Some(5.0));
        let b = &s.pops[1];
        assert_eq!((b.spikes, b.rate_hz, b.mean_isi_ms, b.first_spike_ms), (0, 0.0, None, None));
        assert_eq!(s.probes.len(), 2);
        assert_eq!(s.probes[0].key, "a.v[4]");
        assert_eq!((s.probes[0].min, s.probes[0].max, s.probes[0].last), (Some(1.0), Some(3.0), Some(2.0)));
        assert_eq!(s.probes[1].mean, Some(-2.0));
        assert_eq!(s.content_hash, "h");
    }

    #[test]
    fn windowed() {
        // from = step 30 (15 ms): window steps 31..=100 -> spikes at 50, 60, 70
        let s = summarize(&result(), 15.0);
        let a = &s.pops[0];
        assert_eq!(a.spikes, 3);
        assert_eq!(a.mean_isi_ms, Some(10.0)); // only neuron 0's 50 -> 70 pair... 20 steps = 10 ms
        assert_eq!(a.cv_isi, None);
        assert_eq!(a.first_spike_ms, Some(25.0));
        assert!((a.rate_hz - 3.0 / (2.0 * 35.0) * 1000.0).abs() < 1e-9);
        assert!(s.probes.iter().all(|p| p.min.is_none() && p.last.is_none()));
        let s = summarize(&result(), 1e9);
        assert_eq!((s.pops[0].spikes, s.pops[0].rate_hz), (0, 0.0));
    }
}
