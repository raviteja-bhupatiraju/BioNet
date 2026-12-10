//! Parameter sweeps (book-gap D5): batches of headless runs over a grid of build-time parameters.
//!
//! Axis targets:
//! - `"network"`: `dt_ms`, or `seed` (an integer in [0, 2^53]).
//! - a population id: upserts `PopSpec.params[param]`.
//! - a projection id: `weight` sets `ProjSpec.weight`, `delay_ms` sets `ProjSpec.delay_ms`, any other name upserts
//!   `ProjSpec.params[param]`.
//! - `"protocol[i]"`: `value` or `at_ms` of protocol step i (amplitude, paired-pulse and pairing-interval sweeps).
//!
//! Point order: `Grid` is the cartesian product with the last axis varying fastest; `Zip` takes the i-th value of
//! every axis (all axes must have the same length). Each point runs `step_at(duration_ms, dt_ms)` steps.
//! Results are ordered by point index and contain no timestamps, so they do not depend on `jobs`.
use crate::client::{EngineClient, HostEvent};
use crate::error::HostError;
use crate::record::{step_at, RunInput, RunResult};
use crate::runner::{run_headless, RunError, RunOptions};
use crate::summary::{probe_column_key, summarize, RunSummary};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepAxis {
    pub target: String,
    pub param: String,
    pub values: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SweepMode {
    #[default]
    Grid,
    Zip,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SweepSpec {
    /// "bionet-sweep/1"
    pub format: String,
    pub input: RunInput,
    pub duration_ms: f64,
    pub axes: Vec<SweepAxis>,
    #[serde(default)]
    pub mode: SweepMode,
    /// Start of the summary window (transient cut), ms.
    #[serde(default)]
    pub window_from_ms: f64,
}

/// One expanded point, ready to run.
#[derive(Clone, Debug)]
pub struct SweepPointInput {
    pub index: usize,
    pub values: Vec<f64>,
    pub input: RunInput,
    pub steps: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepAxisInfo {
    pub target: String,
    pub param: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepPoint {
    pub index: usize,
    pub values: Vec<f64>,
    pub dt_ms: f64,
    pub steps: u64,
    pub error: Option<String>,
    pub summary: Option<RunSummary>,
    /// Full result (in memory; the CLI writes it to `--results-dir` and leaves it out of the summary file).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<RunResult>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepResult {
    /// "bionet-sweep-result/1"
    pub format: String,
    pub axes: Vec<SweepAxisInfo>,
    pub duration_ms: f64,
    pub window_from_ms: f64,
    pub points: Vec<SweepPoint>,
}

impl SweepResult {
    pub fn failed_points(&self) -> usize {
        self.points.iter().filter(|p| p.error.is_some()).count()
    }

    pub fn to_json_bytes(&self) -> Vec<u8> {
        let mut v = serde_json::to_vec_pretty(self).unwrap_or_default();
        v.push(b'\n');
        v
    }
}

#[derive(Clone, Debug)]
pub struct SweepOptions {
    /// `steps` is ignored (taken from `duration_ms` per point).
    pub run: RunOptions,
    /// Parallel engine processes (>= 1); each worker reuses its client across points.
    pub jobs: usize,
}

impl Default for SweepOptions {
    fn default() -> Self {
        SweepOptions { run: RunOptions::default(), jobs: 1 }
    }
}

fn upsert(params: &mut Vec<(String, f64)>, name: &str, value: f64) {
    match params.iter_mut().find(|(n, _)| n == name) {
        Some(slot) => slot.1 = value,
        None => params.push((name.to_string(), value)),
    }
}

/// Applies one axis value to `input`.
pub fn apply_axis(input: &mut RunInput, target: &str, param: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() {
        return Err(format!("{target}.{param}: value {value} is not finite"));
    }
    if target == "network" {
        return match param {
            "dt_ms" => {
                input.network.dt_ms = value;
                Ok(())
            }
            "seed" => {
                if value < 0.0 || value.fract() != 0.0 || value > 9_007_199_254_740_992.0 {
                    return Err(format!("network.seed: {value} is not an integer in [0, 2^53]"));
                }
                input.network.seed = value as u64;
                Ok(())
            }
            _ => Err(format!("network.{param}: only dt_ms and seed can be swept")),
        };
    }
    if let Some(idx) = target.strip_prefix("protocol[").and_then(|r| r.strip_suffix(']')) {
        let i: usize = idx.parse().map_err(|_| format!("bad protocol index in {target}"))?;
        let n = input.protocol.len();
        let st = input.protocol.get_mut(i).ok_or_else(|| format!("{target}: protocol has {n} steps"))?;
        return match param {
            "value" => {
                st.value = value;
                Ok(())
            }
            "at_ms" => {
                st.at_ms = value;
                Ok(())
            }
            _ => Err(format!("{target}.{param}: only value and at_ms can be swept")),
        };
    }
    let net = &mut input.network;
    let pop = net.pops.iter().position(|p| p.id == target);
    let proj = net.projs.iter().position(|p| p.id == target);
    match (pop, proj) {
        (Some(_), Some(_)) => Err(format!("{target} is both a population and a projection id")),
        (Some(i), None) => {
            upsert(&mut net.pops[i].params, param, value);
            Ok(())
        }
        (None, Some(i)) => {
            let pr = &mut net.projs[i];
            match param {
                "weight" => pr.weight = value,
                "delay_ms" => pr.delay_ms = value,
                _ => upsert(&mut pr.params, param, value),
            }
            Ok(())
        }
        (None, None) => Err(format!("unknown sweep target {target}")),
    }
}

/// Validates the spec and expands it into points (each input validated, steps >= 1).
pub fn expand(spec: &SweepSpec) -> Result<Vec<SweepPointInput>, String> {
    if spec.format != "bionet-sweep/1" {
        return Err(format!("unsupported sweep format {:?} (expected \"bionet-sweep/1\")", spec.format));
    }
    spec.input.validate()?;
    if !spec.duration_ms.is_finite() || spec.duration_ms <= 0.0 {
        return Err(format!("duration_ms must be finite and > 0, got {}", spec.duration_ms));
    }
    if !spec.window_from_ms.is_finite() || spec.window_from_ms < 0.0 {
        return Err(format!("window_from_ms must be finite and >= 0, got {}", spec.window_from_ms));
    }
    if spec.axes.is_empty() {
        return Err("a sweep needs at least one axis".into());
    }
    if let Some(a) = spec.axes.iter().find(|a| a.values.is_empty()) {
        return Err(format!("axis {}.{} has no values", a.target, a.param));
    }
    let combos: Vec<Vec<f64>> = match spec.mode {
        SweepMode::Zip => {
            let n = spec.axes[0].values.len();
            if spec.axes.iter().any(|a| a.values.len() != n) {
                return Err("zip mode needs axes of equal length".into());
            }
            (0..n).map(|i| spec.axes.iter().map(|a| a.values[i]).collect()).collect()
        }
        SweepMode::Grid => {
            let mut out: Vec<Vec<f64>> = vec![Vec::new()];
            for a in &spec.axes {
                out = out.into_iter().flat_map(|prefix| a.values.iter().map(move |v| {
                    let mut p = prefix.clone();
                    p.push(*v);
                    p
                })).collect();
            }
            out
        }
    };
    let mut points = Vec::with_capacity(combos.len());
    for (index, values) in combos.into_iter().enumerate() {
        let mut input = spec.input.clone();
        for (a, v) in spec.axes.iter().zip(&values) {
            apply_axis(&mut input, &a.target, &a.param, *v).map_err(|e| format!("point {index}: {e}"))?;
        }
        input.validate().map_err(|e| format!("point {index}: {e}"))?;
        let steps = step_at(spec.duration_ms, input.network.dt_ms);
        if steps == 0 {
            return Err(format!("point {index}: duration_ms {} is shorter than one step", spec.duration_ms));
        }
        points.push(SweepPointInput { index, values, input, steps });
    }
    Ok(points)
}

/// Engine factory for sweep workers; called once per worker (and again after a point failed with a host error).
pub type ClientFactory<'a> = dyn Fn() -> Result<Box<dyn EngineClient>, HostError> + Sync + 'a;

/// Runs every point. Point failures are recorded in `SweepPoint::error`; Err only for an invalid spec.
/// `on_event(point_index, event)` sees every event the runner drains (logging); called from worker threads.
pub fn run_sweep(
    spec: &SweepSpec,
    opts: &SweepOptions,
    make_client: &ClientFactory<'_>,
    on_event: &(dyn Fn(usize, &HostEvent) + Sync),
) -> Result<SweepResult, String> {
    let points = expand(spec)?;
    let jobs = opts.jobs.max(1).min(points.len().max(1));
    let next = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel::<(usize, Result<RunResult, String>)>();
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            let tx = tx.clone();
            let points = &points;
            let next = &next;
            scope.spawn(move || {
                let mut client: Option<Box<dyn EngineClient>> = None;
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(p) = points.get(i) else { break };
                    if client.is_none() {
                        match make_client() {
                            Ok(c) => client = Some(c),
                            Err(e) => {
                                let _ = tx.send((i, Err(format!("engine start failed: {e}"))));
                                continue;
                            }
                        }
                    }
                    let c = client.as_mut().expect("client present");
                    let run_opts = RunOptions { steps: p.steps, ..opts.run.clone() };
                    let r = run_headless(c.as_mut(), &p.input, &run_opts, &mut |ev| on_event(i, ev));
                    if let Err(RunError::Host(_)) = &r {
                        if let Some(mut c) = client.take() {
                            let _ = c.shutdown();
                        }
                    }
                    let _ = tx.send((i, r.map_err(|e| e.to_string())));
                }
                if let Some(mut c) = client {
                    let _ = c.shutdown();
                }
            });
        }
    });
    drop(tx);
    let mut outcomes: Vec<Option<Result<RunResult, String>>> = (0..points.len()).map(|_| None).collect();
    for (i, r) in rx {
        outcomes[i] = Some(r);
    }
    let out = points
        .into_iter()
        .zip(outcomes)
        .map(|(p, r)| {
            let r = r.unwrap_or_else(|| Err("point was not run".into()));
            let (error, summary, result) = match r {
                Ok(res) => (None, Some(summarize(&res, spec.window_from_ms)), Some(res)),
                Err(e) => (Some(e), None, None),
            };
            SweepPoint { index: p.index, values: p.values, dt_ms: p.input.network.dt_ms, steps: p.steps, error, summary, result }
        })
        .collect();
    Ok(SweepResult {
        format: "bionet-sweep-result/1".into(),
        axes: spec.axes.iter().map(|a| SweepAxisInfo { target: a.target.clone(), param: a.param.clone() }).collect(),
        duration_ms: spec.duration_ms,
        window_from_ms: spec.window_from_ms,
        points: out,
    })
}

fn opt(v: Option<f64>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

/// Summary table, one row per point. Columns: `index`, one per axis (`target.param`), `error`, then per population
/// of `base` `pop.spikes,pop.rate_hz,pop.isi_rate_hz,pop.mean_isi_ms,pop.cv_isi,pop.first_spike_ms`, then per probed
/// neuron of `base.probes` `key.min,key.max,key.mean,key.last`. Errors have commas and newlines replaced by ';'.
pub fn sweep_summary_csv(r: &SweepResult, base: &RunInput) -> String {
    let mut cols: Vec<String> = vec!["index".into()];
    cols.extend(r.axes.iter().map(|a| format!("{}.{}", a.target, a.param)));
    cols.push("error".into());
    for p in &base.network.pops {
        for m in ["spikes", "rate_hz", "isi_rate_hz", "mean_isi_ms", "cv_isi", "first_spike_ms"] {
            cols.push(format!("{}.{m}", p.id));
        }
    }
    let probe_keys: Vec<String> =
        base.probes.iter().flat_map(|p| p.neurons.iter().map(|&n| probe_column_key(&p.pop, &p.state, n))).collect();
    for k in &probe_keys {
        for m in ["min", "max", "mean", "last"] {
            cols.push(format!("{k}.{m}"));
        }
    }
    let mut out = cols.join(",");
    out.push('\n');
    for pt in &r.points {
        let mut row: Vec<String> = vec![pt.index.to_string()];
        row.extend(pt.values.iter().map(|v| v.to_string()));
        row.push(pt.error.as_deref().unwrap_or("").replace([',', '\n', '\r'], ";"));
        for p in &base.network.pops {
            let s = pt.summary.as_ref().and_then(|s| s.pops.iter().find(|x| x.pop == p.id));
            match s {
                Some(s) => {
                    row.push(s.spikes.to_string());
                    row.push(s.rate_hz.to_string());
                    row.push(opt(s.isi_rate_hz));
                    row.push(opt(s.mean_isi_ms));
                    row.push(opt(s.cv_isi));
                    row.push(opt(s.first_spike_ms));
                }
                None => row.resize(row.len() + 6, String::new()),
            }
        }
        for k in &probe_keys {
            match pt.summary.as_ref().and_then(|s| s.probes.iter().find(|x| &x.key == k)) {
                Some(s) => {
                    row.push(opt(s.min));
                    row.push(opt(s.max));
                    row.push(opt(s.mean));
                    row.push(opt(s.last));
                }
                None => row.resize(row.len() + 4, String::new()),
            }
        }
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockConfig, MockEngine};
    use crate::record::{ProbeSpec, ProtocolStep};
    use crate::testing::*;

    fn spec(axes: Vec<SweepAxis>, mode: SweepMode) -> SweepSpec {
        SweepSpec { format: "bionet-sweep/1".into(), input: sample_run_input(3), duration_ms: 200.0, axes, mode, window_from_ms: 0.0 }
    }

    fn axis(t: &str, p: &str, v: &[f64]) -> SweepAxis {
        SweepAxis { target: t.into(), param: p.into(), values: v.to_vec() }
    }

    fn mock_factory() -> Result<Box<dyn EngineClient>, HostError> {
        Ok(Box::new(MockEngine::new(MockConfig::default())))
    }

    #[test]
    fn grid_order_last_axis_fastest() {
        let pts = expand(&spec(vec![axis("exc", "a", &[1.0, 2.0]), axis("inh", "b", &[10.0, 20.0, 30.0])], SweepMode::Grid)).unwrap();
        let vals: Vec<Vec<f64>> = pts.iter().map(|p| p.values.clone()).collect();
        assert_eq!(vals, vec![vec![1.0, 10.0], vec![1.0, 20.0], vec![1.0, 30.0], vec![2.0, 10.0], vec![2.0, 20.0], vec![2.0, 30.0]]);
        assert_eq!(pts[4].input.network.pops[0].params, vec![("a".to_string(), 2.0)]);
        assert_eq!(pts[4].input.network.pops[1].params, vec![("b".to_string(), 20.0)]);
        assert!(pts.iter().all(|p| p.steps == 200));
    }

    #[test]
    fn zip_and_targets() {
        let mut s = spec(
            vec![
                axis("network", "dt_ms", &[1.0, 0.5]),
                axis("network", "seed", &[7.0, 8.0]),
                axis("e2i", "weight", &[0.1, 0.2]),
                axis("e2i", "delay_ms", &[2.0, 3.0]),
                axis("e2i", "tau", &[5.0, 6.0]),
                axis("protocol[0]", "value", &[100.0, 200.0]),
                axis("protocol[0]", "at_ms", &[10.0, 20.0]),
            ],
            SweepMode::Zip,
        );
        s.input.network.pops[0].params.push(("a".into(), 1.0));
        s.input.protocol.push(ProtocolStep { at_ms: 0.0, target: "exc".into(), name: "i_e".into(), value: 0.0 });
        let pts = expand(&s).unwrap();
        assert_eq!(pts.len(), 2);
        let p = &pts[1];
        assert_eq!((p.input.network.dt_ms, p.input.network.seed, p.steps), (0.5, 8, 400));
        let pr = &p.input.network.projs[0];
        assert_eq!((pr.weight, pr.delay_ms, pr.params.clone()), (0.2, 3.0, vec![("tau".to_string(), 6.0)]));
        assert_eq!((p.input.protocol[0].value, p.input.protocol[0].at_ms), (200.0, 20.0));
        let mut s2 = spec(vec![axis("exc", "a", &[9.0])], SweepMode::Grid);
        s2.input.network.pops[0].params.push(("a".into(), 1.0));
        assert_eq!(expand(&s2).unwrap()[0].input.network.pops[0].params, vec![("a".to_string(), 9.0)]);
    }

    #[test]
    fn expand_errors() {
        let e = |s: SweepSpec| expand(&s).unwrap_err();
        assert!(e(spec(vec![axis("nope", "a", &[1.0])], SweepMode::Grid)).contains("nope"));
        assert!(e(spec(vec![], SweepMode::Grid)).contains("axis"));
        assert!(e(spec(vec![axis("exc", "a", &[])], SweepMode::Grid)).contains("no values"));
        assert!(e(spec(vec![axis("exc", "a", &[1.0]), axis("inh", "a", &[1.0, 2.0])], SweepMode::Zip)).contains("equal"));
        assert!(e(spec(vec![axis("network", "seed", &[1.5])], SweepMode::Grid)).contains("seed"));
        assert!(e(spec(vec![axis("network", "size", &[1.0])], SweepMode::Grid)).contains("dt_ms"));
        assert!(e(spec(vec![axis("network", "dt_ms", &[0.0])], SweepMode::Grid)).contains("dt_ms"));
        assert!(e(spec(vec![axis("network", "dt_ms", &[500.0])], SweepMode::Grid)).contains("shorter"));
        assert!(e(spec(vec![axis("protocol[0]", "value", &[1.0])], SweepMode::Grid)).contains("protocol"));
        assert!(e(spec(vec![axis("exc", "a", &[f64::NAN])], SweepMode::Grid)).contains("finite"));
        let mut s = spec(vec![axis("exc", "a", &[1.0])], SweepMode::Grid);
        s.format = "x".into();
        assert!(e(s).contains("format"));
        let mut s = spec(vec![axis("exc", "a", &[1.0])], SweepMode::Grid);
        s.input.network.projs[0].id = "exc".into();
        assert!(e(s).contains("both"));
    }

    #[test]
    fn mock_rate_sweep_and_parallel_equal() {
        let mut s = spec(vec![axis("exc", "rate_hz", &[0.0, 10.0, 50.0, 200.0])], SweepMode::Grid);
        s.input.probes.push(ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0] });
        let opts = SweepOptions { run: RunOptions { chunk: 37, ..RunOptions::default() }, jobs: 1 };
        let seq = run_sweep(&s, &opts, &mock_factory, &|_, _| {}).unwrap();
        let par = run_sweep(&s, &SweepOptions { jobs: 3, ..opts.clone() }, &mock_factory, &|_, _| {}).unwrap();
        assert_eq!(seq, par);
        assert_eq!(seq.failed_points(), 0);
        let counts: Vec<u64> = seq.points.iter().map(|p| p.summary.as_ref().unwrap().pops[0].spikes).collect();
        assert_eq!(counts[0], 0);
        assert!(counts.windows(2).all(|w| w[0] < w[1]), "{counts:?}");
        // exact against the synthetic oracle
        for (pt, rate) in seq.points.iter().zip([0.0, 10.0, 50.0, 200.0]) {
            let mut inp = s.input.clone();
            inp.network.pops[0].params.push(("rate_hz".into(), rate));
            let exp = expected_spikes_with_rates(&inp, 200, 20.0);
            assert_eq!(pt.result.as_ref().unwrap().spikes, exp);
            assert_eq!(pt.summary.as_ref().unwrap().probes[0].max, Some(rate));
        }
        let csv = sweep_summary_csv(&seq, &s.input);
        let mut lines = csv.lines();
        let header = lines.next().unwrap();
        assert!(header.starts_with("index,exc.rate_hz,error,exc.spikes,exc.rate_hz,exc.isi_rate_hz"), "{header}");
        assert!(header.ends_with("exc.rate_hz[0].min,exc.rate_hz[0].max,exc.rate_hz[0].mean,exc.rate_hz[0].last"));
        let row: Vec<&str> = lines.nth(2).unwrap().split(',').collect();
        assert_eq!(row[0], "2");
        assert_eq!(row[1], "50");
        assert_eq!(row[3], counts[2].to_string());
    }

    #[test]
    fn failed_point_is_recorded_and_sweep_continues() {
        let mut s = spec(vec![axis("exc", "rate_hz", &[1.0, 2.0])], SweepMode::Grid);
        s.input.protocol.push(ProtocolStep { at_ms: 5.0, target: "exc".into(), name: "x".into(), value: 1.0 });
        // the first engine start fails; the next point gets a fresh client
        let fail_first = std::sync::atomic::AtomicBool::new(true);
        let factory = || -> Result<Box<dyn EngineClient>, HostError> {
            if fail_first.swap(false, Ordering::SeqCst) {
                Err(HostError::Closed)
            } else {
                mock_factory()
            }
        };
        let r = run_sweep(&s, &SweepOptions::default(), &factory, &|_, _| {}).unwrap();
        assert_eq!(r.failed_points(), 1);
        assert!(r.points[0].error.as_ref().unwrap().contains("engine start failed"));
        assert!(r.points[1].summary.is_some());
        let csv = sweep_summary_csv(&r, &s.input);
        assert!(csv.lines().nth(1).unwrap().starts_with("0,1,engine start failed"));
    }
}
