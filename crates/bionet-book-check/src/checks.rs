//! Evaluation of `book_checks` and of the v1 `expected` block on recorded runs.
use crate::plan::{parse_probe, RunPlan};
use crate::schema::{BookCheck, Expected};
use crate::session::RunData;
use bionet_analysis as an;
use bionet_analysis::{Csv, Trace, Window};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Every metric of schema v0 (book/schema/book_checks.v0.json keeps the same list).
pub const METRICS: [&str; 20] = [
    "spike_count", "rate_hz", "spike_times", "first_spike_ms", "isi_mean", "isi_cv", "probe_at", "probe_max", "probe_min", "probe_mean",
    "crossing_count", "crossing_time", "crossing_velocity", "trace_diff", "reference_trace", "ratio", "difference", "sweep", "run_error",
    "weight_mean",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    Skipped,
    Error,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckResult {
    pub index: usize,
    pub metric: String,
    pub run: usize,
    pub items: Vec<String>,
    pub status: Status,
    /// Scalar value, or list (spike_times, sweep) as JSON.
    pub measured: serde_json::Value,
    pub expected: String,
    pub message: String,
}

/// Why a metric has no value.
#[derive(Clone, Debug, PartialEq)]
pub enum NoValue {
    Error(String),
    Skipped(String),
}

impl From<String> for NoValue {
    fn from(s: String) -> Self {
        NoValue::Error(s)
    }
}

/// Everything a check can read: the runs of one example (plans aligned with data) and the root.
pub struct Ctx<'a> {
    pub plans: &'a [RunPlan],
    pub runs: &'a [RunData],
    pub root: &'a Path,
}

impl Ctx<'_> {
    fn run(&self, i: usize) -> Result<&RunData, NoValue> {
        // regular runs come first and are not sweep runs
        let regular: Vec<usize> = (0..self.plans.len()).filter(|&k| self.plans[k].sweep.is_none()).collect();
        regular.get(i).map(|&k| &self.runs[k]).ok_or_else(|| NoValue::Error(format!("no run {i}")))
    }

    fn sweep_runs(&self, id: &str) -> Vec<(f64, &RunData)> {
        let mut v: Vec<(usize, f64, &RunData)> = self
            .plans
            .iter()
            .zip(self.runs)
            .filter_map(|(p, d)| p.sweep.as_ref().filter(|s| s.0 == id).map(|s| (s.1, s.2, d)))
            .collect();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|(_, x, d)| (x, d)).collect()
    }
}

/// Half-open [t0, t1); a window that reaches the end of the run (t1 >= duration - dt/2) also
/// includes the last step (t = duration), so `[0, duration]` means "the whole run".
fn window_in(c: &BookCheck, r: &RunData) -> Window {
    match c.window_ms {
        Some([a, b]) if b >= r.steps_planned as f64 * r.dt_ms - 0.5 * r.dt_ms => Window::new(a, f64::INFINITY),
        Some([a, b]) => Window::new(a, b),
        None => Window::all(),
    }
}

fn need<T: Clone>(v: &Option<T>, what: &str, metric: &str) -> Result<T, NoValue> {
    v.clone().ok_or_else(|| NoValue::Error(format!("{metric} needs `{what}`")))
}

/// (spike list, selected neurons or None for all, number of selected neurons)
type Selection<'r> = (&'r [(u32, f64)], Option<Vec<u32>>, usize);

fn spikes<'r>(r: &'r RunData, c: &BookCheck) -> Result<Selection<'r>, NoValue> {
    let pop = need(&c.pop, "pop", &c.metric)?;
    let size = *r.pop_sizes.get(&pop).ok_or_else(|| NoValue::Error(format!("unknown population {pop}")))? as usize;
    let sel = c.neuron.map(|n| vec![n]).or_else(|| c.neurons.clone());
    let n = sel.as_ref().map_or(size, |v| v.len());
    Ok((r.spikes.get(&pop).map(|v| v.as_slice()).unwrap_or(&[]), sel, n))
}

fn trace_of(r: &RunData, probe: &str) -> Result<Trace, NoValue> {
    let (pop, state, i) = parse_probe(probe)?;
    r.trace(&format!("{pop}.{state}"), i).map_err(|e| {
        if !r.pop_sizes.contains_key(&pop) && state == "w" {
            NoValue::Skipped(format!("projection probe {probe} not available (needs D2 projection probes, L-plasticity): {e}"))
        } else {
            NoValue::Error(e)
        }
    })
}

fn level(c: &BookCheck) -> Result<f64, NoValue> {
    c.level.or(c.level_mv).ok_or_else(|| NoValue::Error(format!("{} needs `level`", c.metric)))
}

fn two_probes(c: &BookCheck) -> Result<(String, String), NoValue> {
    match c.probes.as_deref() {
        Some([a, b]) => Ok((a.clone(), b.clone())),
        _ => Err(NoValue::Error(format!("{} needs `probes: [a, b]`", c.metric))),
    }
}

fn reference(ctx: &Ctx, c: &BookCheck) -> Result<Trace, NoValue> {
    let rel = need(&c.csv, "csv", &c.metric)?;
    let text = std::fs::read_to_string(ctx.root.join(&rel)).map_err(|e| NoValue::Error(format!("{rel}: {e}")))?;
    let csv = Csv::parse(&text).map_err(|e| NoValue::Error(format!("{rel}: {e}")))?;
    let col = |name: &Option<String>, default: usize| -> Result<Vec<f64>, NoValue> {
        match name {
            Some(n) => csv.column(n).ok_or_else(|| NoValue::Error(format!("{rel}: no column {n}"))),
            None if csv.header.len() > default => Ok(csv.col(default)),
            None => Err(NoValue::Error(format!("{rel}: needs at least two columns"))),
        }
    };
    let off = c.t_offset_ms.unwrap_or(0.0);
    let t = col(&c.time_column, 0)?.into_iter().map(|t| t + off).collect();
    Ok(Trace { t, y: col(&c.column, 1)? })
}

/// Scalar value of a check's metric on run data. Ok(None) = undefined.
pub fn scalar(c: &BookCheck, r: &RunData) -> Result<Option<f64>, NoValue> {
    let w = window_in(c, r);
    let m = c.metric.as_str();
    Ok(match m {
        "spike_count" => {
            let (sp, sel, _) = spikes(r, c)?;
            Some(an::spike_count(sp, sel.as_deref(), w) as f64)
        }
        "rate_hz" => {
            let (sp, sel, n) = spikes(r, c)?;
            // rate over the stated window, or over the run where the window is open-ended
            let end = r.steps_planned as f64 * r.dt_ms;
            let len_s = (w.t1.min(end) - w.t0.max(0.0)) / 1000.0;
            Some(an::spike_count(sp, sel.as_deref(), w) as f64 / (n.max(1) as f64 * len_s))
        }
        "first_spike_ms" => {
            let (sp, sel, _) = spikes(r, c)?;
            an::first_spike(sp, sel.as_deref(), w)
        }
        "isi_mean" => {
            let (sp, sel, _) = spikes(r, c)?;
            an::isi_mean(sp, sel.as_deref(), w)
        }
        "isi_cv" => {
            let (sp, sel, _) = spikes(r, c)?;
            an::isi_cv(sp, sel.as_deref(), w)
        }
        "probe_at" => {
            let t = need(&c.t_ms, "t_ms", m)?;
            trace_of(r, &need(&c.probe, "probe", m)?)?.value_at(t)
        }
        "probe_max" => trace_of(r, &need(&c.probe, "probe", m)?)?.window(w).max(),
        "probe_min" => trace_of(r, &need(&c.probe, "probe", m)?)?.window(w).min(),
        "probe_mean" => trace_of(r, &need(&c.probe, "probe", m)?)?.window(w).mean(),
        "crossing_count" => Some(trace_of(r, &need(&c.probe, "probe", m)?)?.window(w).crossings_up(level(c)?).len() as f64),
        "crossing_time" => {
            let k = c.nth.unwrap_or(1).max(1);
            trace_of(r, &need(&c.probe, "probe", m)?)?.window(w).crossings_up(level(c)?).get(k - 1).copied()
        }
        "crossing_velocity" => {
            let (a, b) = two_probes(c)?;
            let lv = level(c)?;
            let dist = need(&c.distance_mm, "distance_mm", m)?;
            let ta = trace_of(r, &a)?.window(w).crossings_up(lv).first().copied();
            let tb = trace_of(r, &b)?.window(w).crossings_up(lv).first().copied();
            match (ta, tb) {
                (Some(ta), Some(tb)) if tb != ta => Some(an::conduction_velocity(ta, tb, dist)),
                _ => None,
            }
        }
        "trace_diff" => {
            let (a, b) = two_probes(c)?;
            an::max_abs_diff(&trace_of(r, &a)?.window(w), &trace_of(r, &b)?.window(w))
        }
        "weight_mean" => {
            let proj = need(&c.proj, "proj", m)?;
            let ns = c.neurons.clone().unwrap_or_else(|| vec![0]);
            let vals = ns
                .iter()
                .map(|n| trace_of(r, &format!("{proj}.w[{n}]")).map(|t| *t.y.last().unwrap_or(&f64::NAN)))
                .collect::<Result<Vec<f64>, NoValue>>()?;
            an::spikes::mean(&vals)
        }
        "ratio" | "difference" => {
            let a = scalar(&*need(&c.a, "a", m)?, r)?;
            let b = scalar(&*need(&c.b, "b", m)?, r)?;
            match (a, b) {
                (Some(a), Some(b)) if m == "ratio" => Some(a / b),
                (Some(a), Some(b)) => Some(a - b),
                _ => None,
            }
        }
        other => return Err(NoValue::Error(format!("unknown or non-scalar metric {other:?}"))),
    })
}

/// Scalar expectation: (passed, description). Err if the check states none.
fn expect_scalar(c: &BookCheck, x: Option<f64>) -> Result<(bool, String), String> {
    if c.undefined == Some(true) {
        return Ok((x.is_none(), "undefined".into()));
    }
    let mut parts: Vec<(bool, String)> = Vec::new();
    if let Some(v) = c.approx {
        let tol = match (c.tol, c.rel_tol) {
            (Some(t), _) => t,
            (None, Some(r)) => r * v.abs(),
            (None, None) => return Err("`approx` needs `tol` or `rel_tol`".into()),
        };
        parts.push((x.is_some_and(|x| (x - v).abs() <= tol), format!("{v} ± {tol}")));
    }
    if let Some([lo, hi]) = c.between {
        parts.push((x.is_some_and(|x| x >= lo && x <= hi), format!("in [{lo}, {hi}]")));
    }
    if let Some(m) = c.max_abs {
        parts.push((x.is_some_and(|x| x.abs() <= m), format!("|x| <= {m}")));
    }
    for (b, op, f) in [
        (c.ge, ">=", (|x: f64, v: f64| x >= v) as fn(f64, f64) -> bool),
        (c.gt, ">", |x, v| x > v),
        (c.le, "<=", |x, v| x <= v),
        (c.lt, "<", |x, v| x < v),
    ] {
        if let Some(v) = b {
            parts.push((x.is_some_and(|x| f(x, v)), format!("{op} {v}")));
        }
    }
    if parts.is_empty() {
        return Err(format!("{}: no expectation (approx, between, ge/gt/le/lt, max_abs, undefined)", c.metric));
    }
    Ok((parts.iter().all(|p| p.0), parts.into_iter().map(|p| p.1).collect::<Vec<_>>().join(" and ")))
}

fn num(x: Option<f64>) -> serde_json::Value {
    x.and_then(|v| serde_json::Number::from_f64(v).map(serde_json::Value::Number)).unwrap_or(serde_json::Value::Null)
}

fn list(v: &[f64]) -> serde_json::Value {
    serde_json::Value::Array(v.iter().map(|x| num(Some(*x))).collect())
}

/// Evaluates one check.
pub fn evaluate(ctx: &Ctx, index: usize, c: &BookCheck, default_items: &[String], declared_errors: &[usize]) -> CheckResult {
    let run = c.run.unwrap_or(0);
    let mut res = CheckResult {
        index,
        metric: c.metric.clone(),
        run,
        items: c.items.clone().unwrap_or_else(|| default_items.to_vec()),
        status: Status::Error,
        measured: serde_json::Value::Null,
        expected: String::new(),
        message: c.note.clone().unwrap_or_default(),
    };
    let set = |res: &mut CheckResult, nv: NoValue| match nv {
        NoValue::Error(m) => {
            res.status = Status::Error;
            res.message = m;
        }
        NoValue::Skipped(m) => {
            res.status = Status::Skipped;
            res.message = m;
        }
    };
    let pass = |b: bool| if b { Status::Pass } else { Status::Fail };

    if c.metric == "sweep" {
        match sweep(ctx, c) {
            Ok((st, measured, exp, msg)) => {
                res.status = st;
                res.measured = measured;
                res.expected = exp;
                if !msg.is_empty() {
                    res.message = msg;
                }
            }
            Err(nv) => set(&mut res, nv),
        }
        return res;
    }
    let r = match ctx.run(run) {
        Ok(r) => r,
        Err(nv) => {
            set(&mut res, nv);
            return res;
        }
    };
    if c.metric == "run_error" {
        let want = c.code.clone().unwrap_or_default();
        res.expected = format!("engine error {want}");
        res.measured = r.error.as_ref().map(|(code, _)| serde_json::Value::String(code.clone())).unwrap_or(serde_json::Value::Null);
        res.status = pass(r.error.as_ref().is_some_and(|(code, _)| *code == want));
        if let Some((code, msg)) = &r.error {
            res.message = format!("{code}: {msg}");
        }
        return res;
    }
    if let Some((code, msg)) = &r.error {
        // an expected engine error is declared with a run_error check on the same run
        if !declared_errors.contains(&run) {
            res.status = Status::Fail;
            res.message = format!("run {run} stopped with engine error {code}: {msg}");
            return res;
        }
    }
    match c.metric.as_str() {
        "spike_times" => match spikes(r, c) {
            Ok((sp, _, _)) => {
                let Some(neuron) = c.neuron.or(c.neurons.as_ref().and_then(|v| (v.len() == 1).then(|| v[0]))) else {
                    set(&mut res, NoValue::Error("spike_times needs a single `neuron`".into()));
                    return res;
                };
                let got = an::spike_times(sp, neuron, window_in(c, r));
                res.measured = list(&got);
                match (&c.expect, c.tol_ms) {
                    (Some(want), Some(tol)) => {
                        res.expected = format!("{want:?} ± {tol} ms");
                        res.status = pass(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() <= tol));
                        if got.len() != want.len() {
                            res.message = format!("{} spikes, expected {}", got.len(), want.len());
                        }
                    }
                    _ => set(&mut res, NoValue::Error("spike_times needs `expect` and `tol_ms`".into())),
                }
            }
            Err(nv) => set(&mut res, nv),
        },
        "reference_trace" => {
            let sim = c.probe.as_deref().ok_or_else(|| NoValue::Error("reference_trace needs `probe`".into())).and_then(|p| trace_of(r, p));
            match sim.and_then(|s| Ok((s, reference(ctx, c)?))) {
                Ok((s, rf)) => match an::compare_to_reference(&s, &rf, window_in(c, r)) {
                    Some(d) => {
                        res.measured = serde_json::json!({"max_abs": num(Some(d.max_abs)), "rms": num(Some(d.rms)), "t_max": num(Some(d.t_max)), "n": d.n});
                        let mut ok = true;
                        let mut ex = Vec::new();
                        if let Some(m) = c.max_abs {
                            ok &= d.max_abs <= m;
                            ex.push(format!("max_abs <= {m}"));
                        }
                        if let Some(m) = c.rms {
                            ok &= d.rms <= m;
                            ex.push(format!("rms <= {m}"));
                        }
                        if ex.is_empty() {
                            set(&mut res, NoValue::Error("reference_trace needs `max_abs` and/or `rms`".into()));
                        } else {
                            res.expected = ex.join(" and ");
                            res.status = pass(ok);
                        }
                    }
                    None => set(&mut res, NoValue::Error("no reference sample inside the simulated time range and window".into())),
                },
                Err(nv) => set(&mut res, nv),
            }
        }
        _ => match scalar(c, r) {
            Ok(x) => {
                res.measured = num(x);
                match expect_scalar(c, x) {
                    Ok((ok, desc)) => {
                        res.expected = desc;
                        res.status = pass(ok);
                        if x.is_none() && res.message.is_empty() {
                            res.message = "metric undefined".into();
                        }
                    }
                    Err(e) => set(&mut res, NoValue::Error(e)),
                }
            }
            Err(nv) => set(&mut res, nv),
        },
    }
    res
}

/// Evaluates every check of an example. A run with an engine error fails all its checks unless
/// the example declares the error with a `run_error` check on that run.
pub fn evaluate_all(ctx: &Ctx, checks: &[BookCheck], default_items: &[String]) -> Vec<CheckResult> {
    let declared: Vec<usize> = checks.iter().filter(|c| c.metric == "run_error").map(|c| c.run.unwrap_or(0)).collect();
    checks.iter().enumerate().map(|(i, c)| evaluate(ctx, i, c, default_items, &declared)).collect()
}

type SweepOutcome = (Status, serde_json::Value, String, String);

fn sweep(ctx: &Ctx, c: &BookCheck) -> Result<SweepOutcome, NoValue> {
    let id = need(&c.sweep, "sweep", "sweep")?;
    let of = need(&c.of, "of", "sweep")?;
    let runs = ctx.sweep_runs(&id);
    if runs.is_empty() {
        return Err(NoValue::Error(format!("no runs for sweep {id}")));
    }
    let mut rows = Vec::new();
    for (v, r) in &runs {
        if let Some((code, msg)) = &r.error {
            return Err(NoValue::Error(format!("sweep {id} point {v}: engine error {code}: {msg}")));
        }
        rows.push((*v, scalar(&of, r)?));
    }
    let table = an::SweepTable { param: id.clone(), rows };
    let measured = serde_json::Value::Array(table.rows.iter().map(|(v, m)| serde_json::json!([num(Some(*v)), num(*m)])).collect());
    if let Some(want) = &c.expect {
        let tol = |w: f64| c.tol.unwrap_or(0.0).max(c.rel_tol.unwrap_or(0.0) * w.abs());
        if want.len() != table.rows.len() {
            return Ok((Status::Fail, measured, format!("{want:?}"), format!("{} points, expected {}", table.rows.len(), want.len())));
        }
        let ok = table.rows.iter().zip(want).all(|((_, m), w)| m.is_some_and(|m| (m - w).abs() <= tol(*w)));
        return Ok((if ok { Status::Pass } else { Status::Fail }, measured, format!("{want:?} pointwise"), String::new()));
    }
    if let Some(kind) = c.monotone {
        let ok = an::monotone(&table, kind);
        return Ok((if ok { Status::Pass } else { Status::Fail }, measured, format!("{kind:?}").to_lowercase(), String::new()));
    }
    if let Some(fa) = &c.first_above {
        let x = an::first_above(&table, fa.level);
        let ok = x.is_some_and(|x| x >= fa.between[0] && x <= fa.between[1]);
        let msg = format!("first value above {}: {x:?}", fa.level);
        return Ok((if ok { Status::Pass } else { Status::Fail }, measured, format!("first_above {} in {:?}", fa.level, fa.between), msg));
    }
    Err(NoValue::Error("sweep needs `expect`, `monotone` or `first_above`".into()))
}

/// Result line for the v1 `expected` block.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExpectedResult {
    pub what: String,
    pub status: Status,
    pub message: String,
}

/// Counts over the whole run, relations; STDP weights are skipped (they need D2 probes).
pub fn check_expected(ex: &Expected, r: &RunData) -> Vec<ExpectedResult> {
    let mut out = Vec::new();
    if let Some((code, msg)) = &r.error {
        out.push(ExpectedResult { what: "run".into(), status: Status::Fail, message: format!("engine error {code}: {msg}") });
        return out;
    }
    let counts: BTreeMap<&str, u64> = r.pop_sizes.keys().map(|p| (p.as_str(), r.spikes.get(p).map_or(0, |v| v.len() as u64))).collect();
    for b in &ex.pops {
        let Some(&c) = counts.get(b.pop.as_str()) else {
            out.push(ExpectedResult { what: format!("pop {}", b.pop), status: Status::Error, message: "unknown population".into() });
            continue;
        };
        let mut ok = c >= b.count_min && c <= b.count_max;
        let mut msg = format!("count {c} in [{}, {}]", b.count_min, b.count_max);
        if let Some(x) = b.exact {
            ok &= c == x;
            msg.push_str(&format!(", exact {x}"));
        }
        out.push(ExpectedResult { what: format!("pop {}", b.pop), status: if ok { Status::Pass } else { Status::Fail }, message: msg });
    }
    for rel in &ex.relations {
        let (m, l) = (counts.get(rel.more.as_str()).copied().unwrap_or(0), counts.get(rel.less.as_str()).copied().unwrap_or(0));
        let ok = m as f64 >= rel.factor * l as f64;
        out.push(ExpectedResult {
            what: format!("relation {} >= {} * {}", rel.more, rel.factor, rel.less),
            status: if ok { Status::Pass } else { Status::Fail },
            message: format!("{m} vs {l}"),
        });
    }
    for w in &ex.weights {
        out.push(ExpectedResult {
            what: format!("weights {}", w.proj),
            status: Status::Skipped,
            message: "mean STDP weight needs D2 projection probes (L-plasticity)".into(),
        });
    }
    out
}
