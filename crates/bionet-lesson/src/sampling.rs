//! Probe decimation (PF6, docs/plans/l-lessonfmt.md §8): which engine steps of a run a runner keeps
//! for each probe.
//!
//! A probe's `sample_every_ms` comes from (first set wins) the probe spec, the step, the lesson's
//! `record.sample_every_ms`. With dt the run's time step, `k = round(sample_every_ms / dt)` (at
//! least 1) and a run of `N` steps, the runner keeps the frames of steps 1, `N - 1`, `N` and every
//! step next to or on a multiple of `k` (`s mod k` in {k-1, 0, 1}; `keeps`), so final values and
//! any window boundary or time on the grid `m·k·dt` read exactly what a full recording gives (the
//! windows are half-open and frame times are `step·dt` in floating point, hence the neighbours). A probe without any value is kept at every step, unless the run
//! would hold more than `AUTO_SAMPLE_CAP` probe samples: then every such probe gets one common
//! automatic `k` that brings the run under the cap and the plan carries a note.
//!
//! Spike recording is never decimated. Metric semantics on a decimated trace (`k > 1`, listed in
//! `SimResults.sample_every`): `trace_last`/`frac_in` use the last kept sample in the window, exact
//! when the window ends at the run end or on the grid; `trace_first` likewise with the window
//! start (0 or on the grid); `trace_at` uses the kept sample at or before `t_ms` (no
//! interpolation), exact when `t_ms` is on the grid (validation L212 enforces these three); `trace_max`/`trace_min`/`trace_mean`/`v_max` see only the
//! kept samples. Crossing metrics and `reference` conditions need every sample (validation L211).
use crate::format::{Lesson, ProbeSpec, Step};
use bionet_proto::Event;
use serde::{Deserialize, Serialize};

/// Probe samples (values x kept steps) one run may hold before probes without `sample_every_ms`
/// are decimated automatically (about 0.8 GB as `(f64, f32)` samples).
pub const AUTO_SAMPLE_CAP: u64 = 50_000_000;

/// The recording rule of one probe key in one run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbeSampling {
    /// `"<pop or proj id>.<state>"`, the frame key.
    pub key: String,
    /// Keep the frames of step 1, every multiple of `every`, and the last step (1 = every step).
    pub every: u64,
    /// True if the automatic cap chose `every` (the lesson set nothing for this probe).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
}

/// `k = round(sample_every_ms / dt_ms)`, at least 1 (also for non-finite input).
pub fn stride(sample_every_ms: f64, dt_ms: f64) -> u64 {
    let k = (sample_every_ms / dt_ms).round();
    if k.is_finite() && k >= 1.0 {
        k as u64
    } else {
        1
    }
}

/// True if a runner keeps the probe values of frame `step` (1-based) of a run of `total` steps:
/// steps 1, `total - 1` and `total`, and every step `s` with `s mod k` in {k-1, 0, 1}, so that a
/// half-open window `[a, b)` or a `t_ms` on the grid (a multiple of k steps) reads exactly the
/// samples a full recording would give. Every step for `k <= 3`.
pub fn keeps(step: u64, every: u64, total: u64) -> bool {
    if every <= 3 || step <= 1 || step + 1 >= total {
        return true;
    }
    let r = step % every;
    r <= 1 || r == every - 1
}

/// The first kept step after `after` (`None` at or after the end of the run).
pub fn next_kept(after: u64, every: u64, total: u64) -> Option<u64> {
    (after + 1..=total).find(|&s| keeps(s, every, total))
}

/// Number of kept frames of a run of `total` steps.
pub fn kept_count(every: u64, total: u64) -> u64 {
    if every <= 3 || total <= 3 {
        return total;
    }
    let with_rem = |r: u64| if r == 0 { total / every } else if r <= total { (total - r) / every + 1 } else { 0 };
    let mut n = with_rem(0) + with_rem(1) + with_rem(every - 1); // step 1 has remainder 1
    for s in [total - 1, total] {
        let r = s % every;
        if !(r <= 1 || r == every - 1) {
            n += 1;
        }
    }
    n
}

impl Lesson {
    /// The `sample_every_ms` that applies to `spec` (a `probe_specs()` entry) in runs of `step`:
    /// the probe's, else the step's, else the lesson's.
    pub fn sample_every_ms_of(&self, step: &Step, spec: &ProbeSpec) -> Option<f64> {
        spec.sample_every_ms.or(step.sample_every_ms).or(self.record.sample_every_ms)
    }

    /// The recording rule of every `probe_specs()` entry (same order) for a run of `step` with time
    /// step `dt_ms` and `total_steps` steps, plus the note of the automatic cap if it applied.
    pub fn probe_sampling(&self, step: &Step, dt_ms: f64, total_steps: u64) -> (Vec<ProbeSampling>, Option<String>) {
        let specs = self.probe_specs();
        let mut out: Vec<ProbeSampling> = specs
            .iter()
            .map(|p| ProbeSampling {
                key: format!("{}.{}", p.pop, p.state),
                every: self.sample_every_ms_of(step, p).map_or(1, |ms| stride(ms, dt_ms)),
                auto: false,
            })
            .collect();
        let explicit = |p: &ProbeSpec| self.sample_every_ms_of(step, p).is_some();
        let fixed: u64 =
            specs.iter().zip(&out).filter(|(p, _)| explicit(p)).map(|(p, s)| p.neurons.len() as u64 * kept_count(s.every, total_steps)).sum();
        let free: u64 = specs.iter().filter(|p| !explicit(p)).map(|p| p.neurons.len() as u64).sum();
        let full = fixed.saturating_add(free.saturating_mul(total_steps));
        if free == 0 || full <= AUTO_SAMPLE_CAP {
            return (out, None);
        }
        let budget = AUTO_SAMPLE_CAP.saturating_sub(fixed).max(AUTO_SAMPLE_CAP / 10);
        // about 3 kept frames per k steps (`keeps`); then the exact count decides
        let mut k = free.saturating_mul(total_steps).saturating_mul(3).div_ceil(budget).max(4);
        while k < total_steps && free.saturating_mul(kept_count(k, total_steps)) > budget {
            k += k.div_ceil(100);
        }
        for (p, s) in specs.iter().zip(out.iter_mut()) {
            if !explicit(p) {
                s.every = k;
                s.auto = true;
            }
        }
        let note = format!(
            "step {}: {free} probed values x {total_steps} steps exceed the {AUTO_SAMPLE_CAP}-sample cap; probes without \
             sample_every_ms keep every {k}th step ({} ms); set sample_every_ms to choose the rate",
            step.id,
            k as f64 * dt_ms
        );
        (out, Some(note))
    }
}

/// Drop the probe values of `ev` (a Frame) that `sampling` does not keep at its step. Keys not in
/// `sampling` are kept. Returns true if the frame still carries spikes or probe values.
pub fn decimate_frame(ev: &mut Event, sampling: &[ProbeSampling], total_steps: u64) -> bool {
    let Event::Frame { step, spikes, probes, .. } = ev else { return true };
    if sampling.iter().any(|s| s.every > 1) {
        let step = *step;
        probes.retain(|(key, _)| sampling.iter().find(|s| s.key == *key).is_none_or(|s| keeps(step, s.every, total_steps)));
    }
    !spikes.is_empty() || !probes.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid() {
        assert_eq!(stride(100.0, 0.1), 1000);
        assert_eq!(stride(0.01, 0.1), 1);
        assert_eq!(stride(f64::NAN, 0.1), 1);
        assert_eq!(stride(0.25, 0.1), 3); // ties away from zero
        let kept: Vec<u64> = (1..=25).filter(|&s| keeps(s, 10, 25)).collect();
        assert_eq!(kept, vec![1, 9, 10, 11, 19, 20, 21, 24, 25]);
        assert!((1..=30).all(|s| keeps(s, 3, 30)));
        for (k, n) in [(10, 25), (10, 30), (10, 31), (10, 32), (4, 9), (7, 100), (1000, 4_000_000), (5, 4), (1, 30), (10, 1)] {
            assert_eq!(kept_count(k, n), (1..=n).filter(|&s| keeps(s, k, n)).count() as u64, "k {k} n {n}");
        }
        let mut s = 0;
        let mut walk = vec![];
        while let Some(n) = next_kept(s, 10, 25) {
            walk.push(n);
            s = n;
        }
        assert_eq!(walk, kept);
        assert_eq!(next_kept(3, 1, 5), Some(4));
    }

    #[test]
    fn frames() {
        let samp = vec![ProbeSampling { key: "a.v".into(), every: 10, auto: false }];
        let mut f = Event::Frame { step: 5, t_ms: 0.5, spikes: vec![], probes: vec![("a.v".into(), vec![1.0]), ("b.v".into(), vec![2.0])] };
        assert!(decimate_frame(&mut f, &samp, 100));
        let Event::Frame { probes, .. } = &f else { unreachable!() };
        assert_eq!(probes.len(), 1);
        assert_eq!(probes[0].0, "b.v");
        let mut f = Event::Frame { step: 15, t_ms: 1.5, spikes: vec![], probes: vec![("a.v".into(), vec![1.0])] };
        assert!(!decimate_frame(&mut f, &samp, 100));
        let mut f = Event::Frame { step: 100, t_ms: 10.0, spikes: vec![], probes: vec![("a.v".into(), vec![1.0])] };
        assert!(decimate_frame(&mut f, &samp, 100));
    }
}
