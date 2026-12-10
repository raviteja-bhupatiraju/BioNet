//! Simulation history: spikes, probe traces, last-spike times, with replay truncation after a seek.
use crate::ids::{NeuronRef, PopId, ProjId};
use std::collections::{BTreeMap, VecDeque};

pub const MAX_SPIKES: usize = 2_000_000;
pub const MAX_TRACE_SAMPLES: usize = 200_000;
pub const FLASH_MS: f64 = 3.0;
pub const ACTIVITY_WINDOW_MS: f64 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpikeRec {
    pub step: u64,
    pub pop: PopId,
    pub idx: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub steps: VecDeque<u64>,
    pub values: VecDeque<f32>,
}

#[derive(Clone, Debug)]
pub struct SimHistory {
    pub dt_ms: f64,
    pub latest_step: Option<u64>,
    pub max_step_seen: u64,
    pub spikes: VecDeque<SpikeRec>,
    pub traces: BTreeMap<NeuronRef, Trace>,
    /// Mean strength of each Learn link's sampled synapses, per step (R2).
    pub weights: BTreeMap<ProjId, Trace>,
    /// `u64::MAX` = never.
    pub last_spike: BTreeMap<PopId, Vec<u64>>,
    pub unknown_pop_events: u64,
    pub probe_mismatch: u64,
    /// Oldest spikes dropped because `MAX_SPIKES` was reached (since the last reset).
    pub spikes_dropped: u64,
    /// Oldest trace samples dropped because a trace reached `MAX_TRACE_SAMPLES` (summed over traces).
    pub samples_dropped: u64,
}

/// probe key -> (population, probed neurons in sample order)
pub type ProbeLayout = BTreeMap<String, (PopId, Vec<u32>)>;
/// weight probe key ("<proj>.w") -> Learn link
pub type WeightLayout = BTreeMap<String, ProjId>;

/// Drop the oldest entries above `cap`; returns how many were dropped.
pub fn enforce_cap<T>(d: &mut VecDeque<T>, cap: usize) -> usize {
    let n = d.len().saturating_sub(cap);
    d.drain(..n);
    n
}

impl SimHistory {
    pub fn new(dt_ms: f64) -> Self {
        SimHistory {
            dt_ms,
            latest_step: None,
            max_step_seen: 0,
            spikes: VecDeque::new(),
            traces: BTreeMap::new(),
            weights: BTreeMap::new(),
            last_spike: BTreeMap::new(),
            unknown_pop_events: 0,
            probe_mismatch: 0,
            spikes_dropped: 0,
            samples_dropped: 0,
        }
    }

    pub fn reset(&mut self, dt_ms: f64, sizes: &[(PopId, u32)]) {
        *self = SimHistory::new(dt_ms);
        for (p, n) in sizes {
            self.last_spike.insert(*p, vec![u64::MAX; *n as usize]);
        }
    }

    pub fn ingest_frame(&mut self, step: u64, spikes: &[(String, Vec<u32>)], probes: &[(String, Vec<f32>)], layout: &ProbeLayout) {
        // A step regression is the Seek acknowledgement Frame: keep the data at `step`, and skip the frame's
        // (empty) spike list so it cannot erase the stored spikes of that step.
        let regression = self.latest_step.is_some_and(|l| step <= l);
        if regression {
            self.truncate_after(step);
        } else {
            for (key, idxs) in spikes {
                let Some(pop) = PopId::from_engine(key) else {
                    self.unknown_pop_events += 1;
                    continue;
                };
                let Some(last) = self.last_spike.get_mut(&pop) else {
                    self.unknown_pop_events += 1;
                    continue;
                };
                for &i in idxs {
                    if (i as usize) >= last.len() {
                        continue;
                    }
                    last[i as usize] = step;
                    self.spikes.push_back(SpikeRec { step, pop, idx: i });
                }
            }
        }
        for (key, vals) in probes {
            let Some((pop, neurons)) = layout.get(key) else { continue };
            if vals.len() != neurons.len() {
                self.probe_mismatch += 1;
                continue;
            }
            for (n, v) in neurons.iter().zip(vals.iter()) {
                let t = self.traces.entry(NeuronRef { pop: *pop, index: *n }).or_default();
                if regression && t.steps.back().is_some_and(|s| *s >= step) {
                    continue;
                }
                t.steps.push_back(step);
                t.values.push_back(*v);
            }
        }
        self.latest_step = Some(step);
        self.max_step_seen = self.max_step_seen.max(step);
        self.spikes_dropped += enforce_cap(&mut self.spikes, MAX_SPIKES) as u64;
        for t in self.traces.values_mut() {
            self.samples_dropped += enforce_cap(&mut t.steps, MAX_TRACE_SAMPLES) as u64;
            enforce_cap(&mut t.values, MAX_TRACE_SAMPLES);
        }
    }

    /// Records the mean sampled strength of each Learn link in a frame (after `ingest_frame` of the same frame).
    pub fn ingest_weights(&mut self, step: u64, probes: &[(String, Vec<f32>)], layout: &WeightLayout) {
        for (key, vals) in probes {
            let (Some(j), false) = (layout.get(key), vals.is_empty()) else { continue };
            let t = self.weights.entry(*j).or_default();
            if t.steps.back().is_some_and(|s| *s >= step) {
                continue;
            }
            t.steps.push_back(step);
            t.values.push_back(vals.iter().sum::<f32>() / vals.len() as f32);
            enforce_cap(&mut t.steps, MAX_TRACE_SAMPLES);
            enforce_cap(&mut t.values, MAX_TRACE_SAMPLES);
        }
    }

    /// A Learn link's strength at the start of the run and now, once it has run.
    pub fn weight_change(&self, j: ProjId) -> Option<(f32, f32)> {
        let t = self.weights.get(&j)?;
        Some((*t.values.front()?, *t.values.back()?))
    }

    /// True once a history cap dropped data: the oldest spikes or samples are no longer in memory.
    pub fn truncated(&self) -> bool {
        self.spikes_dropped > 0 || self.samples_dropped > 0
    }

    /// The oldest step every kept stream still covers (0 until a cap dropped data): Rewind cannot go before it.
    pub fn earliest_step(&self) -> u64 {
        if !self.truncated() {
            return 0;
        }
        let spikes = (self.spikes_dropped > 0).then(|| self.spikes.front().map_or(0, |s| s.step));
        let traces = self.traces.values().filter_map(|t| t.steps.front().copied());
        spikes.into_iter().chain(traces).max().unwrap_or(0)
    }

    /// Drop spikes and trace samples with step > `step`.
    pub fn truncate_after(&mut self, step: u64) {
        while self.spikes.back().is_some_and(|s| s.step > step) {
            self.spikes.pop_back();
        }
        for t in self.traces.values_mut().chain(self.weights.values_mut()) {
            while t.steps.back().is_some_and(|s| *s > step) {
                t.steps.pop_back();
                t.values.pop_back();
            }
        }
        // Entries after `step` become "never", then fall back to the latest remaining spike of that neuron.
        let mut reset: BTreeMap<PopId, Vec<bool>> = BTreeMap::new();
        for (p, v) in self.last_spike.iter_mut() {
            let mut flags = vec![false; v.len()];
            for (i, s) in v.iter_mut().enumerate() {
                if *s != u64::MAX && *s > step {
                    *s = u64::MAX;
                    flags[i] = true;
                }
            }
            reset.insert(*p, flags);
        }
        for r in &self.spikes {
            if let (Some(v), Some(f)) = (self.last_spike.get_mut(&r.pop), reset.get(&r.pop)) {
                if f.get(r.idx as usize).copied().unwrap_or(false) {
                    v[r.idx as usize] = r.step;
                }
            }
        }
        self.latest_step = if step == 0 { None } else { Some(step) };
    }

    pub fn t_ms(&self) -> f64 {
        self.latest_step.unwrap_or(0) as f64 * self.dt_ms
    }

    /// Spikes with `t_end - window <= t <= t_end`, newest first.
    pub fn spikes_in_window(&self, t_end_ms: f64, window_ms: f64) -> impl Iterator<Item = &SpikeRec> {
        let dt = self.dt_ms;
        let eps = 1e-9;
        let lo = t_end_ms - window_ms;
        self.spikes
            .iter()
            .rev()
            .skip_while(move |s| s.step as f64 * dt > t_end_ms + eps)
            .take_while(move |s| s.step as f64 * dt + eps >= lo)
    }

    /// Spikes per population with `t > t_now - window`.
    pub fn recent_counts(&self, window_ms: f64) -> BTreeMap<PopId, u32> {
        let now = self.t_ms();
        let dt = self.dt_ms;
        let mut m = BTreeMap::new();
        // spikes come in per-population runs (one run per population per frame): count a run, then touch the map once
        let mut run: Option<(PopId, u32)> = None;
        for s in self.spikes.iter().rev().take_while(|s| s.step as f64 * dt > now - window_ms) {
            match run.as_mut() {
                Some((p, n)) if *p == s.pop => *n += 1,
                _ => {
                    if let Some((p, n)) = run.replace((s.pop, 1)) {
                        *m.entry(p).or_insert(0) += n;
                    }
                }
            }
        }
        if let Some((p, n)) = run {
            *m.entry(p).or_insert(0) += n;
        }
        m
    }

    pub fn flashing(&self, pop: PopId, idx: u32) -> bool {
        let Some(latest) = self.latest_step else { return false };
        let Some(&last) = self.last_spike.get(&pop).and_then(|v| v.get(idx as usize)) else { return false };
        if last == u64::MAX || last > latest {
            return false;
        }
        (latest - last) as f64 * self.dt_ms < FLASH_MS
    }

    /// 0..=1: 1 at the step of the last spike, falling linearly to 0 at FLASH_MS of simulated time; 0 if never spiked.
    pub fn flash_level(&self, pop: PopId, idx: u32) -> f32 {
        let Some(latest) = self.latest_step else { return 0.0 };
        let Some(&last) = self.last_spike.get(&pop).and_then(|v| v.get(idx as usize)) else { return 0.0 };
        if last == u64::MAX || last > latest {
            return 0.0;
        }
        (1.0 - (latest - last) as f64 * self.dt_ms / FLASH_MS).clamp(0.0, 1.0) as f32
    }

    /// Fraction of the population that spiked in the activity window (Blob brightness input).
    pub fn activity(&self, counts: &BTreeMap<PopId, u32>, pop: PopId, size: u32) -> f32 {
        counts.get(&pop).copied().unwrap_or(0) as f32 / size.max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hist() -> SimHistory {
        let mut h = SimHistory::new(0.1);
        h.reset(0.1, &[(PopId(1), 10), (PopId(2), 10)]);
        h
    }
    fn sp(p: &str, v: &[u32]) -> (String, Vec<u32>) {
        (p.to_string(), v.to_vec())
    }
    fn nr(p: u32, i: u32) -> NeuronRef {
        NeuronRef { pop: PopId(p), index: i }
    }

    #[test]
    fn ingest_basic() {
        let mut h = hist();
        h.ingest_frame(1, &[sp("p1", &[0, 3]), sp("p9", &[1])], &[], &ProbeLayout::new());
        assert_eq!(h.spikes.len(), 2);
        assert_eq!(h.unknown_pop_events, 1);
        assert_eq!(h.last_spike[&PopId(1)][3], 1);
    }

    #[test]
    fn ingest_probe() {
        let mut h = hist();
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![3, 5]));
        h.ingest_frame(1, &[], &[("p2.v".into(), vec![-64.0, -60.0])], &layout);
        assert_eq!(h.traces[&nr(2, 3)].steps.iter().copied().collect::<Vec<_>>(), vec![1]);
        assert_eq!(h.traces[&nr(2, 3)].values.iter().copied().collect::<Vec<_>>(), vec![-64.0]);
        assert_eq!(h.traces[&nr(2, 5)].values.iter().copied().collect::<Vec<_>>(), vec![-60.0]);
        h.ingest_frame(2, &[], &[("p2.v".into(), vec![1.0, 2.0, 3.0])], &layout);
        assert_eq!(h.probe_mismatch, 1);
    }

    #[test]
    fn replay_truncates() {
        let mut h = hist();
        let none = ProbeLayout::new();
        for s in 1..=10 {
            h.ingest_frame(s, &[sp("p1", &[0])], &[], &none);
        }
        h.ingest_frame(5, &[], &[], &none);
        assert_eq!(h.spikes.iter().map(|s| s.step).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
        assert_eq!(h.last_spike[&PopId(1)][0], 5);
        assert_eq!(h.latest_step, Some(5));
        assert_eq!(h.max_step_seen, 10);
        h.ingest_frame(6, &[sp("p1", &[0])], &[], &none);
        assert_eq!(h.spikes.iter().map(|s| s.step).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn seek_same_step() {
        let mut h = hist();
        let none = ProbeLayout::new();
        for s in 1..=3 {
            h.ingest_frame(s, &[sp("p1", &[0])], &[], &none);
        }
        h.ingest_frame(3, &[], &[], &none);
        assert_eq!(h.spikes.iter().map(|s| s.step).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(h.latest_step, Some(3));
    }

    #[test]
    fn seek_probe_no_duplicate() {
        let mut h = hist();
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![3]));
        for s in 1..=4 {
            h.ingest_frame(s, &[], &[("p2.v".into(), vec![-60.0 - s as f32])], &layout);
        }
        h.ingest_frame(2, &[], &[("p2.v".into(), vec![-70.0])], &layout);
        let t = &h.traces[&nr(2, 3)];
        assert_eq!(t.steps.iter().copied().collect::<Vec<_>>(), vec![1, 2]);
        assert_eq!(t.values.back().copied(), Some(-62.0));
    }

    #[test]
    fn window() {
        let mut h = hist();
        for s in 1..=100 {
            h.ingest_frame(s, &[sp("p1", &[0])], &[], &ProbeLayout::new());
        }
        let mut steps: Vec<u64> = h.spikes_in_window(10.0, 1.0).map(|s| s.step).collect();
        steps.sort();
        assert_eq!(steps, (90..=100).collect::<Vec<_>>());
    }

    #[test]
    fn flash() {
        let mut h = hist();
        h.ingest_frame(10, &[sp("p1", &[0])], &[], &ProbeLayout::new());
        h.ingest_frame(30, &[], &[], &ProbeLayout::new());
        assert!(h.flashing(PopId(1), 0));
        h.ingest_frame(40, &[], &[], &ProbeLayout::new());
        assert!(!h.flashing(PopId(1), 0));
        assert!(!h.flashing(PopId(1), 1));
    }

    #[test]
    fn flash_level_decays() {
        let mut h = hist();
        assert_eq!(h.flash_level(PopId(1), 0), 0.0);
        h.ingest_frame(10, &[sp("p1", &[0])], &[], &ProbeLayout::new());
        assert!((h.flash_level(PopId(1), 0) - 1.0).abs() < 1e-6);
        h.ingest_frame(25, &[], &[], &ProbeLayout::new());
        assert!((h.flash_level(PopId(1), 0) - 0.5).abs() < 1e-3, "{}", h.flash_level(PopId(1), 0));
        h.ingest_frame(40, &[], &[], &ProbeLayout::new());
        assert_eq!(h.flash_level(PopId(1), 0), 0.0);
        assert_eq!(h.flash_level(PopId(1), 1), 0.0);
    }

    #[test]
    fn truncation_counters() {
        let mut h = hist();
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![0]));
        assert!(!h.truncated());
        h.spikes.extend((0..MAX_SPIKES).map(|_| SpikeRec { step: 0, pop: PopId(1), idx: 0 }));
        h.ingest_frame(1, &[sp("p1", &[0, 1, 2])], &[("p2.v".into(), vec![1.0])], &layout);
        assert_eq!(h.spikes.len(), MAX_SPIKES);
        assert_eq!(h.spikes_dropped, 3);
        assert_eq!(h.samples_dropped, 0);
        assert!(h.truncated());
        assert_eq!(h.earliest_step(), 1, "the trace starts at step 1");
        h.spikes.pop_front();
        h.spikes.push_front(SpikeRec { step: 7, pop: PopId(1), idx: 0 });
        assert_eq!(h.earliest_step(), 7, "Rewind stops at the oldest kept spike");
        h.reset(0.1, &[(PopId(1), 10)]);
        assert_eq!(h.earliest_step(), 0);
        assert!(!h.truncated());
    }

    #[test]
    fn cap() {
        let mut d: VecDeque<u32> = (1..=5).collect();
        assert_eq!(enforce_cap(&mut d, 3), 2);
        assert_eq!(enforce_cap(&mut d, 3), 0);
        assert_eq!(d.into_iter().collect::<Vec<_>>(), vec![3, 4, 5]);
    }

    #[test]
    fn learn_link_strength_is_the_mean_of_its_samples_and_rewinds() {
        let mut h = hist();
        let layout: WeightLayout = [("j3.w".to_string(), ProjId(3))].into_iter().collect();
        assert_eq!(h.weight_change(ProjId(3)), None);
        for s in 1..=4 {
            h.ingest_frame(s, &[], &[], &ProbeLayout::new());
            h.ingest_weights(s, &[("j3.w".into(), vec![0.2 * s as f32, 0.4 * s as f32]), ("p1.v".into(), vec![-60.0])], &layout);
        }
        let (a, b) = h.weight_change(ProjId(3)).unwrap();
        assert!((a - 0.3).abs() < 1e-6 && (b - 1.2).abs() < 1e-6, "{a} {b}");
        h.truncate_after(2);
        assert!((h.weight_change(ProjId(3)).unwrap().1 - 0.6).abs() < 1e-6);
    }
}
