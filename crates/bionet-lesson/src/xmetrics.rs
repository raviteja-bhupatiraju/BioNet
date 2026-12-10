//! Extended metrics (D-F8) and sweep-curve measures (D-F10). Definitions: docs/plans/l-lessonfmt.md.
//!
//! Window semantics as in `metrics.rs` (half-open, absolute ms). "Per trace, then averaged" means
//! the mean over the selected traces of the per-trace value, skipping traces with no sample in the
//! window; undefined (`Ok(None)`) if no trace contributes.
use crate::ext::*;
use crate::format::{Metric, MetricQuery, Window};
use crate::metrics::{evaluate, MetricError};
use crate::refdata::{interp, CheckContext};
use crate::results::{ProbeTrace, SimResults};

fn invalid(m: impl Into<String>) -> MetricError {
    MetricError::Invalid(m.into())
}

fn base_metric(m: XMetric) -> Option<Metric> {
    Some(match m {
        XMetric::MeanRate => Metric::MeanRate,
        XMetric::SpikeCount => Metric::SpikeCount,
        XMetric::IsiCv => Metric::IsiCv,
        XMetric::FirstSpikeTime => Metric::FirstSpikeTime,
        _ => return None,
    })
}

fn mean(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        None
    } else {
        Some(v.iter().sum::<f64>() / v.len() as f64)
    }
}

/// Selected traces of a query, in neuron order of the recording. Error if none is recorded.
fn traces<'a>(q: &XQuery, r: &'a SimResults) -> Result<Vec<&'a ProbeTrace>, MetricError> {
    let target = q.target();
    let state = q.state_or_default();
    let all: Vec<&ProbeTrace> = r.probes.iter().filter(|p| p.pop == target && p.state == state).collect();
    if all.is_empty() {
        return Err(MetricError::NoProbe { pop: target.to_string(), state: state.to_string() });
    }
    match &q.neurons {
        None => Ok(all),
        Some(list) => list
            .iter()
            .map(|n| {
                all.iter().copied().find(|t| t.neuron == *n).ok_or_else(|| invalid(format!("{target}.{state}[{n}] is not probed")))
            })
            .collect(),
    }
}

fn in_window(t: &ProbeTrace, w: &Window) -> Vec<(f64, f64)> {
    t.samples.iter().filter(|(s, _)| w.contains(*s)).map(|&(s, x)| (s, x as f64)).collect()
}

/// Upward crossings of `level` in the window: for consecutive samples y[k-1] < level <= y[k] with
/// t[k] in the window, the linearly interpolated time between t[k-1] and t[k] (same rule as
/// L-harness `crossing_time`).
fn crossings(t: &ProbeTrace, w: &Window, level: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for k in 1..t.samples.len() {
        let (tp, xp) = (t.samples[k - 1].0, t.samples[k - 1].1 as f64);
        let (tc, xc) = (t.samples[k].0, t.samples[k].1 as f64);
        if xp < level && xc >= level && w.contains(tc) {
            out.push(tp + (tc - tp) * (level - xp) / (xc - xp));
        }
    }
    out
}

fn one_trace<'a>(q: &XQuery, r: &'a SimResults, n: usize) -> Result<Vec<&'a ProbeTrace>, MetricError> {
    let tr = traces(q, r)?;
    if tr.len() != n {
        return Err(invalid(format!("{} needs exactly {n} trace(s), {} selected", q.metric.name(), tr.len())));
    }
    Ok(tr)
}

/// Value of a trace at time t: linear interpolation between samples, exact at a sample; None
/// outside [first sample, last sample] (same rule as L-harness `probe_at`).
pub fn trace_value_at(t: &ProbeTrace, at: f64) -> Option<f64> {
    let pts: Vec<(f64, f64)> = t.samples.iter().map(|&(s, x)| (s, x as f64)).collect();
    interp(&pts, at)
}

/// Value of a decimated trace (PF6) at time t: the last sample at or before t (a sample within
/// 1e-9 ms of t counts as at t); None before the first sample or after the last.
pub fn trace_value_held(t: &ProbeTrace, at: f64) -> Option<f64> {
    let last = t.samples.last()?;
    if !at.is_finite() || at > last.0 + 1e-9 {
        return None;
    }
    let k = t.samples.partition_point(|&(s, _)| s <= at + 1e-9);
    (k > 0).then(|| t.samples[k - 1].1 as f64)
}

/// Evaluate an extended metric. `pop_size` is the population's size (ignored for projection targets).
pub fn evaluate_x(q: &XQuery, r: &SimResults, pop_size: u32) -> Result<Option<f64>, MetricError> {
    let need_window = || q.window.ok_or_else(|| invalid(format!("{} needs a window", q.metric.name())));
    if q.metric.is_spike() {
        let pop = q.pop.as_deref().ok_or_else(|| invalid(format!("{} needs a population", q.metric.name())))?;
        let w = need_window()?;
        if let Some(m) = base_metric(q.metric) {
            let mq = MetricQuery { metric: m, pop: pop.to_string(), neurons: q.neurons.clone(), window: w, state: None };
            return evaluate(&mq, r, pop_size);
        }
        // Validate window and neuron list exactly like the base metrics.
        let probe = MetricQuery { metric: Metric::SpikeCount, pop: pop.to_string(), neurons: q.neurons.clone(), window: w, state: None };
        evaluate(&probe, r, pop_size)?;
        let selected: Vec<u32> = q.neurons.clone().unwrap_or_else(|| (0..pop_size).collect());
        let mut trains = vec![Vec::new(); selected.len()];
        if let Some(sp) = r.spikes.get(pop) {
            for &(n, t) in sp {
                if w.contains(t) {
                    if let Some(k) = selected.iter().position(|&s| s == n) {
                        trains[k].push(t);
                    }
                }
            }
        }
        for t in &mut trains {
            t.sort_by(|a, b| a.total_cmp(b));
        }
        let mut merged: Vec<f64> = trains.iter().flatten().copied().collect();
        merged.sort_by(|a, b| a.total_cmp(b));
        return Ok(match q.metric {
            XMetric::IsiMean => {
                let pooled: Vec<f64> = trains.iter().flat_map(|t| t.windows(2).map(|p| p[1] - p[0])).collect();
                mean(&pooled)
            }
            XMetric::SpikeTime => {
                let k = q.index.ok_or_else(|| invalid("spike_time needs an index"))? as usize;
                merged.get(k).copied()
            }
            XMetric::LastSpikeTime => merged.last().copied(),
            XMetric::ActiveFraction => {
                if selected.is_empty() {
                    None
                } else {
                    Some(trains.iter().filter(|t| !t.is_empty()).count() as f64 / selected.len() as f64)
                }
            }
            _ => unreachable!("spike metric"),
        });
    }
    if q.metric == XMetric::TraceAt {
        let at = q.t_ms.ok_or_else(|| invalid("trace_at needs t_ms"))?;
        let v: Vec<f64> = traces(q, r)?
            .iter()
            .filter_map(|t| if r.every(&format!("{}.{}", t.pop, t.state)) > 1 { trace_value_held(t, at) } else { trace_value_at(t, at) })
            .collect();
        return Ok(mean(&v));
    }
    let w = need_window()?;
    if !(w.t_end_ms > w.t_start_ms) {
        return Err(MetricError::BadWindow);
    }
    let level = || q.level.ok_or_else(|| invalid(format!("{} needs a level", q.metric.name())));
    Ok(match q.metric {
        XMetric::TraceMax | XMetric::TraceMin => {
            let xs: Vec<f64> = traces(q, r)?.iter().flat_map(|t| in_window(t, &w)).map(|(_, x)| x).collect();
            if xs.is_empty() {
                None
            } else if q.metric == XMetric::TraceMax {
                xs.iter().copied().reduce(f64::max)
            } else {
                xs.iter().copied().reduce(f64::min)
            }
        }
        XMetric::TraceMean | XMetric::TraceFirst | XMetric::TraceLast => {
            let per: Vec<f64> = traces(q, r)?
                .iter()
                .filter_map(|t| {
                    let s = in_window(t, &w);
                    match q.metric {
                        XMetric::TraceMean => mean(&s.iter().map(|p| p.1).collect::<Vec<_>>()),
                        XMetric::TraceFirst => s.first().map(|p| p.1),
                        _ => s.last().map(|p| p.1),
                    }
                })
                .collect();
            mean(&per)
        }
        XMetric::FracIn => {
            let ranges = q.ranges.as_ref().ok_or_else(|| invalid("frac_in needs ranges"))?;
            let lasts: Vec<f64> = traces(q, r)?.iter().filter_map(|t| in_window(t, &w).last().map(|p| p.1)).collect();
            if lasts.is_empty() {
                None
            } else {
                let hit = lasts.iter().filter(|x| ranges.iter().any(|[lo, hi]| **x >= *lo && **x <= *hi)).count();
                Some(hit as f64 / lasts.len() as f64)
            }
        }
        XMetric::CrossingTime => crossings(one_trace(q, r, 1)?[0], &w, level()?).first().copied(),
        XMetric::CrossingCount => Some(crossings(one_trace(q, r, 1)?[0], &w, level()?).len() as f64),
        XMetric::CrossingPeriod => {
            let c = crossings(one_trace(q, r, 1)?[0], &w, level()?);
            if c.len() < 2 {
                None
            } else {
                Some((c[c.len() - 1] - c[0]) / (c.len() - 1) as f64)
            }
        }
        XMetric::CrossingVelocity => {
            let tr = one_trace(q, r, 2)?;
            let d = q.distance.ok_or_else(|| invalid("crossing_velocity needs a distance"))?;
            let lv = level()?;
            match (crossings(tr[0], &w, lv).first(), crossings(tr[1], &w, lv).first()) {
                (Some(a), Some(b)) if b != a => Some(d / (b - a)),
                _ => None,
            }
        }
        _ => return Err(invalid(format!("metric {} is not supported here", q.metric.name()))),
    })
}

/// Measured value of a `reference` condition.
pub fn evaluate_reference(c: &XCondition, r: &SimResults, ctx: &CheckContext) -> Result<Option<f64>, String> {
    let XCondition::Reference { trace, csv, t_col, y_col, window, stat, .. } = c else {
        return Err("not a reference condition".into());
    };
    let table = ctx.references.get(csv).ok_or_else(|| format!("reference data not loaded: {csv}"))?;
    let series = table.series(t_col, y_col)?;
    let tr = r
        .probes
        .iter()
        .find(|p| p.pop == trace.target() && p.state == trace.state && p.neuron == trace.neuron)
        .ok_or_else(|| format!("no probe recorded for {}.{}[{}]", trace.target(), trace.state, trace.neuron))?;
    let pts: Vec<(f64, f64)> = tr.samples.iter().map(|&(t, x)| (t, x as f64)).collect();
    let mut diffs = Vec::new();
    for (t, yref) in series {
        if window.is_some_and(|w| !w.contains(t)) {
            continue;
        }
        if let Some(y) = interp(&pts, t) {
            diffs.push(y - yref);
        }
    }
    if diffs.is_empty() {
        return Ok(None);
    }
    Ok(Some(match stat {
        RefStat::MaxAbs => diffs.iter().map(|d| d.abs()).fold(0.0, f64::max),
        RefStat::Rms => (diffs.iter().map(|d| d * d).sum::<f64>() / diffs.len() as f64).sqrt(),
    }))
}

/// Grid point equality used by `y_at` and `max_dev`.
pub(crate) fn same_x(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// Measured value of a curve condition over the defined points of a sweep curve.
pub fn evaluate_curve(c: &CurveCondition, x: &[f64], y: &[Option<f64>], ctx: &CheckContext) -> Result<Option<f64>, String> {
    let pts: Vec<(f64, f64)> = x.iter().zip(y).filter_map(|(&a, b)| b.map(|b| (a, b))).collect();
    let y_at = |x0: f64| pts.iter().find(|p| same_x(p.0, x0)).map(|p| p.1);
    let max_dev = |pairs: Vec<(f64, f64)>, relative: bool| -> Option<f64> {
        let devs: Vec<f64> = pairs
            .into_iter()
            .filter(|(_, want)| !relative || *want != 0.0)
            .filter_map(|(x0, want)| y_at(x0).map(|got| if relative { (got - want).abs() / want.abs() } else { (got - want).abs() }))
            .collect();
        devs.into_iter().reduce(f64::max)
    };
    Ok(match c {
        CurveCondition::CrossingX { level, .. } => {
            let k = pts.iter().position(|p| p.1 >= *level);
            match k {
                None => None,
                Some(0) => Some(pts[0].0),
                Some(k) => {
                    let (a, b) = (pts[k - 1], pts[k]);
                    Some(a.0 + (b.0 - a.0) * (level - a.1) / (b.1 - a.1))
                }
            }
        }
        CurveCondition::FirstAbove { level, .. } => pts.iter().find(|p| p.1 > *level).map(|p| p.0),
        CurveCondition::YAt { x, .. } => y_at(*x),
        CurveCondition::YMax { .. } => pts.iter().map(|p| p.1).reduce(f64::max),
        CurveCondition::YMin { .. } => pts.iter().map(|p| p.1).reduce(f64::min),
        CurveCondition::XAtMax { .. } => pts.iter().copied().reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|p| p.0),
        CurveCondition::Slope { x_from, x_to, .. } => {
            let sel: Vec<(f64, f64)> = pts.iter().copied().filter(|p| p.0 >= *x_from && p.0 <= *x_to).collect();
            if sel.len() < 2 {
                None
            } else {
                let n = sel.len() as f64;
                let mx = sel.iter().map(|p| p.0).sum::<f64>() / n;
                let my = sel.iter().map(|p| p.1).sum::<f64>() / n;
                let sxx: f64 = sel.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
                let sxy: f64 = sel.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
                if sxx == 0.0 {
                    None
                } else {
                    Some(sxy / sxx)
                }
            }
        }
        CurveCondition::Monotonic { direction, .. } => {
            let bad = pts
                .windows(2)
                .filter(|w| match direction {
                    Direction::Increasing => w[1].1 < w[0].1,
                    Direction::Decreasing => w[1].1 > w[0].1,
                })
                .count();
            Some(bad as f64)
        }
        CurveCondition::MaxDev { expect, relative, .. } => max_dev(expect.iter().map(|p| (p[0], p[1])).collect(), *relative),
        CurveCondition::ReferenceCurve { csv, x_col, y_col, relative, .. } => {
            let table = ctx.references.get(csv).ok_or_else(|| format!("reference data not loaded: {csv}"))?;
            let series = table.series(x_col, y_col)?;
            max_dev(pts.iter().filter_map(|p| interp(&series, p.0).map(|r| (p.0, r))).collect(), *relative)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Test;
    use crate::refdata::RefTable;

    fn w(a: f64, b: f64) -> Option<Window> {
        Some(Window { t_start_ms: a, t_end_ms: b })
    }

    fn xq(metric: XMetric) -> XQuery {
        XQuery {
            metric,
            pop: Some("p".into()),
            pop_any: None,
            proj: None,
            neurons: None,
            state: None,
            window: w(0.0, 50.0),
            t_ms: None,
            index: None,
            level: None,
            distance: None,
            ranges: None,
        }
    }

    fn results() -> SimResults {
        let mut r = SimResults::default();
        r.spikes.insert("p".into(), vec![(0, 20.0), (1, 5.0), (0, 10.0), (0, 45.0), (0, 30.0)]);
        r.probes.push(ProbeTrace {
            pop: "p".into(),
            state: "v".into(),
            neuron: 0,
            samples: vec![(1.0, -65.0), (2.0, -50.0), (3.0, -70.0), (4.0, -40.0), (5.0, -60.0), (6.0, -45.0)],
        });
        r.probes.push(ProbeTrace {
            pop: "p".into(),
            state: "v".into(),
            neuron: 1,
            samples: vec![(1.0, -65.0), (2.0, -65.0), (3.0, -65.0), (4.0, -65.0), (5.0, -50.0), (6.0, -65.0)],
        });
        for (n, ws) in [(0u32, [1.0f32, 2.0, 3.0]), (1, [1.0, 1.0, 0.125]), (2, [1.0, 4.5, 4.875])] {
            r.probes.push(ProbeTrace { pop: "stdp".into(), state: "w".into(), neuron: n, samples: vec![(10.0, ws[0]), (20.0, ws[1]), (30.0, ws[2])] });
        }
        r
    }

    fn ev(q: &XQuery) -> Option<f64> {
        evaluate_x(q, &results(), 2).unwrap()
    }

    fn close(x: Option<f64>, want: f64) {
        let x = x.expect("undefined");
        assert!((x - want).abs() < 1e-9, "got {x}, want {want}");
    }

    #[test]
    fn spike_metrics() {
        close(ev(&xq(XMetric::SpikeCount)), 5.0);
        close(ev(&xq(XMetric::MeanRate)), 50.0);
        // neuron 0: 10 20 30 45 -> mean ISI 35/3; neuron 1 has one spike
        close(ev(&xq(XMetric::IsiMean)), 35.0 / 3.0);
        let mut q = xq(XMetric::SpikeTime);
        q.index = Some(1);
        close(ev(&q), 10.0);
        q.index = Some(9);
        assert_eq!(ev(&q), None);
        close(ev(&xq(XMetric::LastSpikeTime)), 45.0);
        close(ev(&xq(XMetric::ActiveFraction)), 1.0);
        let mut q = xq(XMetric::ActiveFraction);
        q.window = w(6.0, 50.0);
        close(ev(&q), 0.5);
        assert_eq!(evaluate_x(&xq(XMetric::ActiveFraction), &results(), 4).unwrap(), Some(0.5));
        let mut q = xq(XMetric::SpikeCount);
        q.window = None;
        assert!(evaluate_x(&q, &results(), 2).is_err());
        let mut q = xq(XMetric::IsiMean);
        q.neurons = Some(vec![5]);
        assert!(matches!(evaluate_x(&q, &results(), 2), Err(MetricError::NeuronOutOfRange { .. })));
    }

    #[test]
    fn trace_metrics() {
        let mut q = xq(XMetric::TraceMin);
        close(ev(&q), -70.0);
        q.metric = XMetric::TraceMax;
        close(ev(&q), -40.0);
        q.neurons = Some(vec![1]);
        close(ev(&q), -50.0);
        q.neurons = None;
        q.metric = XMetric::TraceMean;
        q.window = w(1.0, 3.0); // n0: -65,-50 -> -57.5; n1: -65 -> mean -61.25
        close(ev(&q), -61.25);
        q.metric = XMetric::TraceFirst;
        close(ev(&q), -65.0);
        q.metric = XMetric::TraceLast;
        close(ev(&q), -57.5);
        q.window = w(100.0, 200.0);
        assert_eq!(ev(&q), None);
        let mut q = xq(XMetric::TraceAt);
        q.window = None;
        q.t_ms = Some(3.5); // n0 halfway from -70 to -40, n1 -65
        close(ev(&q), -60.0);
        q.t_ms = Some(0.5);
        assert_eq!(ev(&q), None);
        // decimated key (PF6): the sample at or before t, no interpolation
        let mut dec = results();
        dec.sample_every.insert("p.v".into(), 10);
        q.t_ms = Some(3.5); // n0 -70 (at 3), n1 -65
        close(evaluate_x(&q, &dec, 2).unwrap(), -67.5);
        q.t_ms = Some(4.0); // exact at a sample: -40, -65
        close(evaluate_x(&q, &dec, 2).unwrap(), -52.5);
        q.t_ms = Some(0.5);
        assert_eq!(evaluate_x(&q, &dec, 2).unwrap(), None);
        q.t_ms = Some(6.5);
        assert_eq!(evaluate_x(&q, &dec, 2).unwrap(), None);
        let mut q = xq(XMetric::TraceMax);
        q.state = Some("g".into());
        assert!(matches!(evaluate_x(&q, &results(), 2), Err(MetricError::NoProbe { .. })));
        q.state = None;
        q.neurons = Some(vec![7]);
        assert!(matches!(evaluate_x(&q, &results(), 2), Err(MetricError::Invalid(_))));
    }

    #[test]
    fn weight_metrics() {
        let mut q = xq(XMetric::TraceLast);
        q.pop = None;
        q.proj = Some("stdp".into());
        close(ev(&q), (3.0 + 0.125 + 4.875) / 3.0);
        q.metric = XMetric::TraceFirst;
        close(ev(&q), 1.0);
        q.metric = XMetric::FracIn;
        q.ranges = Some(vec![[0.0, 0.5], [4.5, 5.0]]);
        close(ev(&q), 2.0 / 3.0);
        q.ranges = None;
        assert!(evaluate_x(&q, &results(), 2).is_err());
    }

    #[test]
    fn crossings_metrics() {
        let mut q = xq(XMetric::CrossingTime);
        q.neurons = Some(vec![0]);
        q.level = Some(-55.0);
        close(ev(&q), 1.0 + 10.0 / 15.0); // interpolated between (1, -65) and (2, -50)
        q.metric = XMetric::CrossingCount;
        close(ev(&q), 3.0); // at 1.667, 3.5, 5.333
        q.metric = XMetric::CrossingPeriod;
        close(ev(&q), (5.0 + 5.0 / 15.0 - 1.0 - 10.0 / 15.0) / 2.0);
        q.window = w(3.0, 5.0);
        assert_eq!(ev(&q), None); // one crossing
        q.metric = XMetric::CrossingVelocity;
        q.window = w(0.0, 50.0);
        q.neurons = Some(vec![0, 1]);
        q.distance = Some(1.5);
        close(ev(&q), 1.5 / 3.0); // n0 at 1.667, n1 at 4.667
        let mut q1 = q.clone();
        q1.neurons = None;
        q1.metric = XMetric::CrossingTime;
        assert!(evaluate_x(&q1, &results(), 2).is_err()); // two traces selected
        q.level = None;
        assert!(evaluate_x(&q, &results(), 2).is_err());
    }

    #[test]
    fn curves() {
        let ctx = CheckContext::default();
        let x = [100.0, 150.0, 200.0, 250.0, 300.0];
        let y = [Some(0.0), Some(0.0), Some(10.0), None, Some(30.0)];
        let t = Test::Ge { value: 0.0 };
        let m = |c: CurveCondition| evaluate_curve(&c, &x, &y, &ctx).unwrap();
        close(m(CurveCondition::CrossingX { level: 5.0, test: t.clone() }), 175.0);
        close(m(CurveCondition::CrossingX { level: 0.0, test: t.clone() }), 100.0);
        assert_eq!(m(CurveCondition::CrossingX { level: 99.0, test: t.clone() }), None);
        close(m(CurveCondition::FirstAbove { level: 0.0, test: t.clone() }), 200.0);
        assert_eq!(m(CurveCondition::FirstAbove { level: 30.0, test: t.clone() }), None);
        close(m(CurveCondition::YAt { x: 200.0, test: t.clone() }), 10.0);
        assert_eq!(m(CurveCondition::YAt { x: 250.0, test: t.clone() }), None);
        close(m(CurveCondition::YMax { test: t.clone() }), 30.0);
        close(m(CurveCondition::YMin { test: t.clone() }), 0.0);
        close(m(CurveCondition::XAtMax { test: t.clone() }), 300.0);
        close(m(CurveCondition::Slope { x_from: 200.0, x_to: 300.0, test: t.clone() }), 0.2);
        assert_eq!(m(CurveCondition::Slope { x_from: 210.0, x_to: 290.0, test: t.clone() }), None);
        close(m(CurveCondition::Monotonic { direction: Direction::Increasing, test: t.clone() }), 0.0);
        close(m(CurveCondition::Monotonic { direction: Direction::Decreasing, test: t.clone() }), 2.0);
        close(m(CurveCondition::MaxDev { expect: vec![[200.0, 11.0], [300.0, 27.0]], relative: false, test: t.clone() }), 3.0);
        close(m(CurveCondition::MaxDev { expect: vec![[200.0, 8.0]], relative: true, test: t.clone() }), 0.25);
        let rc = CurveCondition::ReferenceCurve { csv: "r.csv".into(), x_col: "i".into(), y_col: "f".into(), relative: false, test: t.clone() };
        assert!(evaluate_curve(&rc, &x, &y, &ctx).is_err());
        let mut ctx2 = CheckContext::default();
        ctx2.references.insert("r.csv".into(), RefTable::parse("i,f\n100,0\n300,40\n").unwrap());
        // ref at 100: 0, 150: 10, 200: 20, 300: 40 -> devs 0, 10, 10, 10
        close(evaluate_curve(&rc, &x, &y, &ctx2).unwrap(), 10.0);
    }

    #[test]
    fn reference_trace() {
        let c = XCondition::Reference {
            trace: TraceRef { pop: Some("p".into()), proj: None, state: "v".into(), neuron: 0 },
            csv: "f.csv".into(),
            t_col: "t".into(),
            y_col: "v".into(),
            window: None,
            stat: RefStat::MaxAbs,
            test: Test::Le { value: 1.0 },
            say: None,
        };
        assert!(evaluate_reference(&c, &results(), &CheckContext::default()).is_err());
        let mut ctx = CheckContext::default();
        ctx.references.insert("f.csv".into(), RefTable::parse("t,v\n0,0\n1.5,-57.5\n2,-52\n9,0\n").unwrap());
        close(evaluate_reference(&c, &results(), &ctx).unwrap(), 2.0);
        let XCondition::Reference { trace, csv, t_col, y_col, window, test, .. } = c else { unreachable!() };
        let rms = XCondition::Reference { trace, csv, t_col, y_col, window, stat: RefStat::Rms, test, say: None };
        close(evaluate_reference(&rms, &results(), &ctx).unwrap(), 2.0f64.sqrt());
    }
}
