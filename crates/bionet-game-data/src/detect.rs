//! Sandbox discovery detectors (section 11). Every detector is a pure function of a `SandboxSnapshot`
//! (built by the app every 2 s while running, on Pause and at run end) and `DetectorMemory`.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Seconds of wall time between evaluations while running.
pub const DETECT_PERIOD_S: f64 = 2.0;
/// Window of spikes and traces in a snapshot, ms.
pub const WINDOW_MS: f64 = 2000.0;

pub fn due(now_s: f64, last_s: f64) -> bool {
    now_s - last_s >= DETECT_PERIOD_S
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapPop {
    pub id: String,
    /// Component id (`bionet.lif`, `book.fhn`, ...).
    pub component: String,
    pub size: u32,
    pub params: BTreeMap<String, f64>,
    /// Input-kind component (poisson, regular input, ...).
    pub input: bool,
    /// Hodgkin-Huxley family (component `bionet.hh`, CompIcon Hh, ids starting `book.hh`).
    pub hh_family: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapProj {
    pub pre: String,
    pub post: String,
    pub synapse: String,
    pub weight: f64,
    /// `links::is_inhibitory`.
    pub inhibitory: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapTrace {
    pub pop: String,
    pub state: String,
    pub neuron: u32,
    /// Sample times (ms) and values, increasing in time.
    pub t: Vec<f64>,
    pub v: Vec<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SandboxSnapshot {
    pub pops: Vec<SnapPop>,
    pub projections: Vec<SnapProj>,
    pub dt_ms: f64,
    /// Simulated time of the current run, ms.
    pub t_ms: f64,
    /// Spikes of the last `WINDOW_MS` per pop: (time ms, neuron index).
    pub spikes: BTreeMap<String, Vec<(f64, u32)>>,
    pub traces: Vec<SnapTrace>,
    pub sandbox_authored: bool,
    /// Last engine error code of this run.
    pub engine_error: Option<String>,
    /// A lesson is active (only `first_action_potential` and `kaboom` run then).
    pub in_lesson: bool,
    /// Increments with every new run (Build) in the app.
    pub run_id: u64,
    /// This snapshot is the end of the run (Pause or run length reached).
    pub run_ended: bool,
}

impl SandboxSnapshot {
    pub fn pop(&self, id: &str) -> Option<&SnapPop> {
        self.pops.iter().find(|p| p.id == id)
    }
    fn span_ms(&self) -> f64 {
        self.t_ms.min(WINDOW_MS)
    }
    fn trace(&self, pop: &str, state: &str, neuron: u32) -> Option<&SnapTrace> {
        self.traces.iter().find(|t| t.pop == pop && t.state == state && t.neuron == neuron)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FhnRun {
    pub run_id: u64,
    pub pop: String,
    pub input: f64,
    pub amplitude: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LorenzRun {
    pub run_id: u64,
    pub init: [f64; 3],
    pub t: Vec<f64>,
    pub x1: Vec<f64>,
}

/// Small cross-run facts. `examples_opened` persists in the profile; the run lists are per session.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DetectorMemory {
    pub examples_opened: BTreeSet<String>,
    #[serde(skip)]
    pub fhn_runs: Vec<FhnRun>,
    #[serde(skip)]
    pub lorenz_runs: Vec<LorenzRun>,
}

pub const HOPF_INPUT_PARAM: &str = "I";

fn is_neuron(p: &SnapPop) -> bool {
    !p.input
}
fn is_cable(c: &str) -> bool {
    c.starts_with("bionet.cable")
}
fn is_izh(c: &str) -> bool {
    c == "bionet.izhikevich" || c.starts_with("book.izhikevich2007")
}
fn is_2d(c: &str) -> bool {
    c == "book.vanderpol" || c == "book.fhn"
}

/// Amplitude (max - min) of the second half of a trace (after the transient).
fn late_amplitude(t: &SnapTrace) -> Option<f64> {
    if t.v.len() < 4 {
        return None;
    }
    let half = &t.v[t.v.len() / 2..];
    let (lo, hi) = half.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    (lo.is_finite() && hi.is_finite()).then_some(hi - lo)
}

impl DetectorMemory {
    /// Remember what later detectors compare across runs (call before `evaluate`, on run end).
    pub fn observe(&mut self, s: &SandboxSnapshot) {
        if !s.run_ended {
            return;
        }
        for p in s.pops.iter().filter(|p| p.component == "book.fhn") {
            if let (Some(tr), Some(i)) = (s.trace(&p.id, "x1", 0), p.params.get(HOPF_INPUT_PARAM)) {
                if let Some(a) = late_amplitude(tr) {
                    self.fhn_runs.retain(|r| !(r.run_id == s.run_id && r.pop == p.id));
                    self.fhn_runs.push(FhnRun { run_id: s.run_id, pop: p.id.clone(), input: *i, amplitude: a });
                }
            }
        }
        for p in s.pops.iter().filter(|p| p.component == "book.lorenz") {
            if let Some(tr) = s.trace(&p.id, "x1", 0) {
                let g = |n: &str| p.params.get(n).copied().unwrap_or(1.0);
                self.lorenz_runs.retain(|r| r.run_id != s.run_id);
                self.lorenz_runs.push(LorenzRun { run_id: s.run_id, init: [g("x1_0"), g("x2_0"), g("x3_0")], t: tr.t.clone(), x1: tr.v.clone() });
                if self.lorenz_runs.len() > 4 {
                    self.lorenz_runs.remove(0);
                }
            }
        }
        if self.fhn_runs.len() > 64 {
            self.fhn_runs.remove(0);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Detectors
// ---------------------------------------------------------------------------------------------

pub fn first_run(s: &SandboxSnapshot) -> bool {
    s.sandbox_authored && s.t_ms >= 100.0
}

pub fn first_spike_sandbox(s: &SandboxSnapshot) -> bool {
    s.sandbox_authored && s.pops.iter().filter(|p| is_neuron(p)).any(|p| s.spikes.get(&p.id).is_some_and(|v| !v.is_empty()))
}

/// A probed v of an HH-family pop rises from < -50 mV to > +20 mV within 3 ms.
pub fn first_action_potential(s: &SandboxSnapshot) -> bool {
    s.traces.iter().filter(|t| t.state == "v" && s.pop(&t.pop).is_some_and(|p| p.hh_family)).any(|t| {
        let mut last_low: Option<f64> = None;
        for (ti, vi) in t.t.iter().zip(&t.v) {
            if *vi < -50.0 {
                last_low = Some(*ti);
            } else if *vi > 20.0 && last_low.is_some_and(|l| ti - l <= 3.0) {
                return true;
            }
        }
        false
    })
}

pub fn builder(s: &SandboxSnapshot) -> bool {
    s.sandbox_authored && s.pops.len() >= 3 && s.projections.len() >= 2 && s.t_ms >= 200.0
}

fn mean_rate_hz(s: &SandboxSnapshot, p: &SnapPop) -> f64 {
    let span = s.span_ms();
    if span <= 0.0 || p.size == 0 {
        return 0.0;
    }
    s.spikes.get(&p.id).map_or(0, |v| v.len()) as f64 / p.size as f64 / (span / 1000.0)
}

pub fn refractory_ceiling(s: &SandboxSnapshot) -> bool {
    s.span_ms() >= 200.0 && s.pops.iter().filter(|p| is_neuron(p)).any(|p| mean_rate_hz(s, p) > 400.0)
}

fn active_fraction(s: &SandboxSnapshot, p: &SnapPop) -> f64 {
    let set: BTreeSet<u32> = s.spikes.get(&p.id).map(|v| v.iter().map(|(_, n)| *n).collect()).unwrap_or_default();
    if p.size == 0 {
        0.0
    } else {
        set.len() as f64 / p.size as f64
    }
}

fn first_spike_at_or_after(s: &SandboxSnapshot, pop: &str, t0: f64) -> Option<f64> {
    s.spikes.get(pop)?.iter().map(|(t, _)| *t).filter(|t| *t >= t0).fold(None, |m, t| Some(m.map_or(t, |x: f64| x.min(t))))
}

pub fn synfire_chain(s: &SandboxSnapshot) -> bool {
    if !s.sandbox_authored {
        return false;
    }
    let ok: BTreeSet<&str> = s.pops.iter().filter(|p| is_neuron(p) && p.size >= 10 && active_fraction(s, p) >= 0.5).map(|p| p.id.as_str()).collect();
    let next: BTreeMap<&str, Vec<&str>> = ok
        .iter()
        .map(|a| (*a, s.projections.iter().filter(|e| e.pre == *a && !e.inhibitory && e.weight > 0.0 && ok.contains(e.post.as_str()) && e.post != e.pre).map(|e| e.post.as_str()).collect()))
        .collect();
    fn walk(s: &SandboxSnapshot, next: &BTreeMap<&str, Vec<&str>>, path: &mut Vec<String>, t_prev: f64) -> bool {
        if path.len() >= 4 {
            return true;
        }
        let last = path.last().unwrap().clone();
        for n in next.get(last.as_str()).into_iter().flatten() {
            if path.iter().any(|p| p == n) {
                continue;
            }
            match first_spike_at_or_after(s, n, t_prev) {
                Some(t) if t > t_prev => {
                    path.push(n.to_string());
                    if walk(s, next, path, t) {
                        return true;
                    }
                    path.pop();
                }
                _ => {}
            }
        }
        false
    }
    ok.iter().any(|start| {
        let Some(t1) = first_spike_at_or_after(s, start, f64::NEG_INFINITY) else { return false };
        walk(s, &next, &mut vec![start.to_string()], t1)
    })
}

/// Pooled ISI CV of a pop over the window (None with fewer than 10 ISIs).
fn isi_cv(s: &SandboxSnapshot, pop: &str) -> Option<f64> {
    let mut per: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
    for (t, n) in s.spikes.get(pop)? {
        per.entry(*n).or_default().push(*t);
    }
    let mut isis = Vec::new();
    for (_, mut ts) in per {
        ts.sort_by(f64::total_cmp);
        isis.extend(ts.windows(2).map(|w| w[1] - w[0]));
    }
    if isis.len() < 10 {
        return None;
    }
    let m = isis.iter().sum::<f64>() / isis.len() as f64;
    let var = isis.iter().map(|x| (x - m).powi(2)).sum::<f64>() / isis.len() as f64;
    (m > 0.0).then(|| var.sqrt() / m)
}

pub fn ei_balance(s: &SandboxSnapshot) -> bool {
    if s.span_ms() < 1000.0 {
        return false;
    }
    s.projections.iter().filter(|e| e.inhibitory).any(|e| {
        let (Some(ep), Some(ip)) = (s.pop(&e.post), s.pop(&e.pre)) else { return false };
        if ep.id == ip.id || !is_neuron(ep) || ep.size < 50 || ip.size < 10 {
            return false;
        }
        let frac = ip.size as f64 / (ep.size + ip.size) as f64;
        let rate = mean_rate_hz(s, ep);
        (0.10..=0.35).contains(&frac) && (1.0..=30.0).contains(&rate) && isi_cv(s, &ep.id).is_some_and(|cv| cv >= 0.7)
    })
}

/// >= 3 groups of >= 2 spikes with every intra-group ISI < 1/4 of every inter-group ISI.
pub fn is_bursting(times: &[f64]) -> bool {
    if times.len() < 6 {
        return false;
    }
    let isis: Vec<f64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    let mut sorted = isis.clone();
    sorted.sort_by(f64::total_cmp);
    for k in 0..sorted.len() - 1 {
        let (intra_max, inter_min) = (sorted[k], sorted[k + 1]);
        if intra_max <= 0.0 || intra_max >= 0.25 * inter_min {
            continue;
        }
        let mut groups = 0;
        let mut len = 1;
        for isi in &isis {
            if *isi <= intra_max {
                len += 1;
            } else {
                if len >= 2 {
                    groups += 1;
                }
                len = 1;
            }
        }
        if len >= 2 {
            groups += 1;
        }
        if groups >= 3 {
            return true;
        }
    }
    false
}

pub fn burster(s: &SandboxSnapshot) -> bool {
    s.pops.iter().filter(|p| is_izh(&p.component)).any(|p| {
        let mut per: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
        for (t, n) in s.spikes.get(&p.id).into_iter().flatten() {
            per.entry(*n).or_default().push(*t);
        }
        per.values_mut().any(|ts| {
            ts.sort_by(f64::total_cmp);
            is_bursting(ts)
        })
    })
}

/// Amplitudes of the cycles of the last third of a trace (cycles cut at upward mean crossings).
fn cycle_amplitudes(v: &[f64]) -> Vec<f64> {
    let tail = &v[v.len() * 2 / 3..];
    if tail.len() < 8 {
        return vec![];
    }
    let mean = tail.iter().sum::<f64>() / tail.len() as f64;
    let ups: Vec<usize> = (1..tail.len()).filter(|&i| tail[i - 1] < mean && tail[i] >= mean).collect();
    ups.windows(2)
        .map(|w| {
            let seg = &tail[w[0]..w[1]];
            seg.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - seg.iter().cloned().fold(f64::INFINITY, f64::min)
        })
        .collect()
}

pub fn limit_cycle(s: &SandboxSnapshot) -> bool {
    s.pops.iter().filter(|p| is_2d(&p.component)).any(|p| {
        // The app records the first state of a probed neuron only, so x1 alone is required (plan: both).
        let Some(x1) = s.trace(&p.id, "x1", 0) else { return false };
        let a = cycle_amplitudes(&x1.v);
        if a.len() < 3 {
            return false;
        }
        let mean = a.iter().sum::<f64>() / a.len() as f64;
        let (lo, hi) = a.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
        mean > 0.5 && (hi - lo) / mean < 0.05
    })
}

pub fn hopf_found(_s: &SandboxSnapshot, m: &DetectorMemory) -> bool {
    m.fhn_runs.iter().any(|a| a.amplitude < 0.1 && m.fhn_runs.iter().any(|b| b.pop == a.pop && b.amplitude > 1.5 && (a.input - b.input).abs() <= 0.05 + 1e-12))
}

fn diverge(a: (&[f64], &[f64]), b: (&[f64], &[f64])) -> bool {
    // compare at a's sample times (nearest earlier sample of b), up to t = 40
    let mut j = 0;
    for (t, x) in a.0.iter().zip(a.1) {
        if *t > 40.0 {
            break;
        }
        while j + 1 < b.0.len() && b.0[j + 1] <= *t {
            j += 1;
        }
        if let Some(y) = b.1.get(j) {
            if (x - y).abs() > 5.0 {
                return true;
            }
        }
    }
    false
}

pub fn butterfly(s: &SandboxSnapshot, m: &DetectorMemory) -> bool {
    let close = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b.iter()).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) < 1e-3;
    let mut runs: Vec<LorenzRun> = s
        .pops
        .iter()
        .filter(|p| p.component == "book.lorenz")
        .filter_map(|p| {
            let tr = s.trace(&p.id, "x1", 0)?;
            let g = |n: &str| p.params.get(n).copied().unwrap_or(1.0);
            Some(LorenzRun { run_id: s.run_id, init: [g("x1_0"), g("x2_0"), g("x3_0")], t: tr.t.clone(), x1: tr.v.clone() })
        })
        .collect();
    runs.extend(m.lorenz_runs.iter().filter(|r| r.run_id != s.run_id).cloned());
    for i in 0..runs.len() {
        for j in i + 1..runs.len() {
            if close(runs[i].init, runs[j].init) && diverge((&runs[i].t, &runs[i].x1), (&runs[j].t, &runs[j].x1)) {
                return true;
            }
        }
    }
    false
}

pub const DIVERGENCE_CODES: &[&str] = &["nonfinite_state"];

pub fn kaboom(s: &SandboxSnapshot) -> bool {
    s.engine_error.as_deref().is_some_and(|c| DIVERGENCE_CODES.contains(&c) || c.contains("diverg"))
}

pub fn stable_cn(s: &SandboxSnapshot) -> bool {
    s.engine_error.is_none()
        && s.dt_ms >= 0.1
        && s.t_ms >= 20.0
        && s.pops.iter().filter(|p| is_cable(&p.component)).any(|p| {
            p.params.get("theta").is_some_and(|t| (t - 0.5).abs() < 1e-9)
                && s.traces.iter().filter(|t| t.pop == p.id).count() > 0
                && s.traces.iter().filter(|t| t.pop == p.id).all(|t| t.v.iter().all(|x| x.is_finite()))
        })
}

fn spikes_of(s: &SandboxSnapshot, pop: &str, n: u32) -> Vec<f64> {
    s.spikes.get(pop).map(|v| v.iter().filter(|(_, k)| *k == n).map(|(t, _)| *t).collect()).unwrap_or_default()
}

pub fn collision(s: &SandboxSnapshot) -> bool {
    s.pops.iter().filter(|p| p.component == "bionet.cable_hh" && p.size >= 50).any(|p| {
        let last = p.size - 1;
        let (a, b, m) = (spikes_of(s, &p.id, 0), spikes_of(s, &p.id, last), spikes_of(s, &p.id, p.size / 2));
        a.len() == 1 && b.len() == 1 && m.len() == 1 && a[0] < m[0] && b[0] < m[0]
    })
}

pub fn saltatory(s: &SandboxSnapshot) -> bool {
    s.pops.iter().filter(|p| is_cable(&p.component)).any(|p| {
        let nseg = p.params.get("nseg").copied().unwrap_or(1.0).round().max(1.0) as usize;
        let g: Vec<f64> = (1..=nseg).map(|k| p.params.get(&format!("seg{k}_gna_scale")).copied().unwrap_or(1.0)).collect();
        let internode = g.iter().cloned().fold(f64::INFINITY, f64::min);
        let nodes = g.iter().filter(|x| **x >= 5.0 * internode && **x > internode).count();
        nodes >= 3 && p.size > 0 && !spikes_of(s, &p.id, p.size - 1).is_empty()
    })
}

pub fn big_network(s: &SandboxSnapshot) -> bool {
    s.pops.iter().map(|p| p.size as u64).sum::<u64>() >= 10_000 && s.t_ms >= 1000.0
}

/// Detectors that may run while a lesson is active.
pub const LESSON_DETECTORS: &[&str] = &["first_action_potential", "kaboom"];

/// Run every snapshot detector whose id is in `wanted` (badges not yet earned). `figure_match`, `saver`
/// and `explorer` come from events and counters, not from snapshots.
pub fn evaluate(s: &SandboxSnapshot, m: &DetectorMemory, wanted: &BTreeSet<String>) -> BTreeSet<String> {
    let all: [(&str, &dyn Fn() -> bool); 16] = [
        ("first_run", &|| first_run(s)),
        ("first_spike_sandbox", &|| first_spike_sandbox(s)),
        ("first_action_potential", &|| first_action_potential(s)),
        ("builder", &|| builder(s)),
        ("refractory_ceiling", &|| refractory_ceiling(s)),
        ("synfire_chain", &|| synfire_chain(s)),
        ("ei_balance", &|| ei_balance(s)),
        ("burster", &|| burster(s)),
        ("limit_cycle", &|| limit_cycle(s)),
        ("hopf_found", &|| hopf_found(s, m)),
        ("butterfly", &|| butterfly(s, m)),
        ("kaboom", &|| kaboom(s)),
        ("stable_cn", &|| stable_cn(s)),
        ("collision", &|| collision(s)),
        ("saltatory", &|| saltatory(s)),
        ("big_network", &|| big_network(s)),
    ];
    all.iter()
        .filter(|(id, _)| wanted.contains(*id) && (!s.in_lesson || LESSON_DETECTORS.contains(id)))
        .filter(|(_, f)| f())
        .map(|(id, _)| id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pop(id: &str, comp: &str, size: u32) -> SnapPop {
        SnapPop { id: id.into(), component: comp.into(), size, ..Default::default() }
    }
    fn proj(pre: &str, post: &str, inh: bool) -> SnapProj {
        SnapProj { pre: pre.into(), post: post.into(), synapse: "bionet.exp_cond".into(), weight: 1.0, inhibitory: inh }
    }
    fn snap() -> SandboxSnapshot {
        SandboxSnapshot { sandbox_authored: true, dt_ms: 0.1, t_ms: 2000.0, ..Default::default() }
    }
    fn trace(pop: &str, state: &str, f: impl Fn(f64) -> f64, t_end: f64, dt: f64) -> SnapTrace {
        let n = (t_end / dt) as usize;
        let t: Vec<f64> = (0..n).map(|i| i as f64 * dt).collect();
        let v = t.iter().map(|x| f(*x)).collect();
        SnapTrace { pop: pop.into(), state: state.into(), neuron: 0, t, v }
    }

    #[test]
    fn due_timing() {
        assert!(!due(1.9, 0.0));
        assert!(due(2.0, 0.0));
    }

    #[test]
    fn first_run_and_spike_need_authoring() {
        let mut s = snap();
        s.pops = vec![pop("drive", "bionet.poisson", 10), pop("cells", "bionet.lif", 10)];
        s.pops[0].input = true;
        s.spikes.insert("drive".into(), vec![(1.0, 0)]);
        assert!(first_run(&s));
        assert!(!first_spike_sandbox(&s), "input spikes do not count");
        s.spikes.insert("cells".into(), vec![(5.0, 1)]);
        assert!(first_spike_sandbox(&s));
        s.sandbox_authored = false;
        assert!(!first_run(&s) && !first_spike_sandbox(&s));
        let mut s = snap();
        s.t_ms = 99.0;
        assert!(!first_run(&s));
    }

    #[test]
    fn action_potential() {
        let mut s = snap();
        s.pops = vec![SnapPop { hh_family: true, ..pop("hh", "bionet.hh", 1) }];
        s.traces = vec![trace("hh", "v", |t| if t < 10.0 { -65.0 } else if t < 12.0 { -65.0 + (t - 10.0) * 50.0 } else { 35.0 }, 20.0, 0.1)];
        assert!(first_action_potential(&s));
        // slow rise: 10 mV/ms takes > 3 ms from -50 to +20
        s.traces = vec![trace("hh", "v", |t| (-65.0 + t * 10.0).min(30.0), 20.0, 0.1)];
        assert!(!first_action_potential(&s));
        // not an HH cell
        s.pops[0].hh_family = false;
        s.traces = vec![trace("hh", "v", |t| if t < 10.0 { -65.0 } else { 35.0 }, 20.0, 0.1)];
        assert!(!first_action_potential(&s));
    }

    #[test]
    fn builder_counts() {
        let mut s = snap();
        s.pops = vec![pop("a", "bionet.lif", 1), pop("b", "bionet.lif", 1), pop("c", "bionet.lif", 1)];
        s.projections = vec![proj("a", "b", false), proj("b", "c", false)];
        assert!(builder(&s));
        s.projections.pop();
        assert!(!builder(&s));
    }

    #[test]
    fn rate_ceiling() {
        let mut s = snap();
        s.t_ms = 500.0;
        s.pops = vec![pop("c", "bionet.lif", 1)];
        s.spikes.insert("c".into(), (0..201).map(|i| (i as f64 * 2.4, 0)).collect());
        assert!(refractory_ceiling(&s), "201 spikes in 0.5 s = 402 Hz");
        s.spikes.insert("c".into(), (0..199).map(|i| (i as f64 * 2.5, 0)).collect());
        assert!(!refractory_ceiling(&s));
    }

    fn chain_snap(order: [f64; 4]) -> SandboxSnapshot {
        let mut s = snap();
        let ids = ["p1", "p2", "p3", "p4"];
        s.pops = ids.iter().map(|i| pop(i, "bionet.lif", 10)).collect();
        s.projections = vec![proj("p1", "p2", false), proj("p2", "p3", false), proj("p3", "p4", false)];
        for (k, id) in ids.iter().enumerate() {
            s.spikes.insert(id.to_string(), (0..6).map(|n| (order[k] + n as f64 * 0.1, n)).collect());
        }
        s
    }

    #[test]
    fn synfire() {
        assert!(synfire_chain(&chain_snap([10.0, 15.0, 20.0, 25.0])));
        assert!(!synfire_chain(&chain_snap([10.0, 15.0, 12.0, 25.0])), "p3 fires before p2's volley");
        let mut s = chain_snap([10.0, 15.0, 20.0, 25.0]);
        s.projections[1].inhibitory = true;
        assert!(!synfire_chain(&s));
        let mut s = chain_snap([10.0, 15.0, 20.0, 25.0]);
        s.spikes.insert("p4".into(), vec![(25.0, 0)]);
        assert!(!synfire_chain(&s), "p4 active fraction < 0.5");
    }

    #[test]
    fn ei() {
        let mut s = snap();
        s.pops = vec![pop("E", "bionet.lif", 80), pop("I", "bionet.lif", 20)];
        s.projections = vec![proj("I", "E", true), proj("E", "I", false)];
        // irregular-ish spikes: alternate short and long ISIs, ~5 Hz
        let mut sp = Vec::new();
        for n in 0..80u32 {
            let mut t = (n as f64) * 3.0;
            let mut k = 0;
            while t < 2000.0 {
                sp.push((t, n));
                t += if k % 3 == 0 { 20.0 } else if k % 3 == 1 { 150.0 } else { 430.0 };
                k += 1;
            }
        }
        s.spikes.insert("E".into(), sp.clone());
        let cv = isi_cv(&s, "E").unwrap();
        assert!(cv >= 0.7, "cv {cv}");
        assert!(ei_balance(&s));
        // regular firing: CV 0
        s.spikes.insert("E".into(), (0..80u32).flat_map(|n| (0..10).map(move |k| (k as f64 * 200.0, n))).collect());
        assert!(!ei_balance(&s));
        // I too big a share
        s.spikes.insert("E".into(), sp);
        s.pops[1].size = 60;
        assert!(!ei_balance(&s));
    }

    #[test]
    fn bursts() {
        let mut t = Vec::new();
        for b in 0..4 {
            for k in 0..3 {
                t.push(b as f64 * 50.0 + k as f64 * 3.0);
            }
        }
        assert!(is_bursting(&t));
        let regular: Vec<f64> = (0..12).map(|i| i as f64 * 10.0).collect();
        assert!(!is_bursting(&regular));
        let mut s = snap();
        s.pops = vec![pop("izh", "bionet.izhikevich", 1)];
        s.spikes.insert("izh".into(), t.iter().map(|x| (*x, 0)).collect());
        assert!(burster(&s));
        s.pops[0].component = "bionet.lif".into();
        assert!(!burster(&s));
    }

    #[test]
    fn limit_cycles() {
        let mut s = snap();
        s.pops = vec![pop("f", "book.fhn", 1)];
        s.traces = vec![trace("f", "x1", |t| 2.0 * (t / 5.0).sin(), 600.0, 0.05), trace("f", "x2", |t| (t / 5.0).cos(), 600.0, 0.05)];
        assert!(limit_cycle(&s));
        // decaying oscillation
        s.traces[0] = trace("f", "x1", |t| 2.0 * (-t / 100.0).exp() * (t / 5.0).sin(), 600.0, 0.05);
        assert!(!limit_cycle(&s));
    }

    fn fhn_run(run_id: u64, i: f64, amp: f64) -> SandboxSnapshot {
        let mut s = snap();
        s.run_id = run_id;
        s.run_ended = true;
        let mut p = pop("f", "book.fhn", 1);
        p.params.insert("I".into(), i);
        s.pops = vec![p];
        s.traces = vec![trace("f", "x1", move |t| amp * 0.5 * (t / 3.0).sin(), 100.0, 0.1)];
        s
    }

    #[test]
    fn hopf_across_runs() {
        let mut m = DetectorMemory::default();
        let a = fhn_run(1, -0.30, 0.0);
        m.observe(&a);
        assert!(!hopf_found(&a, &m));
        let b = fhn_run(2, -0.40, 2.0);
        m.observe(&b);
        assert!(!hopf_found(&b, &m), "inputs 0.1 apart");
        let c = fhn_run(3, -0.34, 2.0);
        m.observe(&c);
        assert!(hopf_found(&c, &m));
    }

    #[test]
    fn butterfly_two_pops() {
        let mut s = snap();
        let mut a = pop("a", "book.lorenz", 1);
        a.params.insert("x1_0".into(), 1.0);
        let mut b = pop("b", "book.lorenz", 1);
        b.params.insert("x1_0".into(), 1.0005);
        s.pops = vec![a, b];
        s.traces = vec![trace("a", "x1", |t| t.sin(), 40.0, 0.1), trace("b", "x1", |t| if t > 30.0 { t.sin() + 8.0 } else { t.sin() }, 40.0, 0.1)];
        assert!(butterfly(&s, &DetectorMemory::default()));
        s.traces[1] = trace("b", "x1", |t| t.sin() + 1.0, 40.0, 0.1);
        assert!(!butterfly(&s, &DetectorMemory::default()));
    }

    #[test]
    fn kaboom_codes() {
        let mut s = snap();
        assert!(!kaboom(&s));
        s.engine_error = Some("nonfinite_state".into());
        assert!(kaboom(&s));
        s.engine_error = Some("unknown_component".into());
        assert!(!kaboom(&s));
    }

    fn cable(size: u32) -> SnapPop {
        let mut p = pop("ax", "bionet.cable_hh", size);
        p.params.insert("theta".into(), 0.5);
        p
    }

    #[test]
    fn cable_detectors() {
        let mut s = snap();
        s.t_ms = 30.0;
        s.dt_ms = 0.2;
        s.pops = vec![cable(100)];
        s.traces = vec![trace("ax", "v", |t| -65.0 + t, 30.0, 0.2)];
        assert!(stable_cn(&s));
        s.pops[0].params.insert("theta".into(), 0.0);
        assert!(!stable_cn(&s));
        s.pops[0].params.insert("theta".into(), 0.5);
        s.traces[0].v[3] = f64::NAN;
        assert!(!stable_cn(&s));
        // collision
        s.spikes.insert("ax".into(), vec![(1.0, 0), (1.0, 99), (5.0, 50)]);
        assert!(collision(&s));
        s.spikes.insert("ax".into(), vec![(1.0, 0), (1.0, 99), (5.0, 50), (6.0, 50)]);
        assert!(!collision(&s));
        // saltatory
        let mut p = cable(60);
        p.params.insert("nseg".into(), 5.0);
        for (k, g) in [(1, 1.0), (2, 10.0), (3, 1.0), (4, 10.0), (5, 10.0)] {
            p.params.insert(format!("seg{k}_gna_scale"), g);
        }
        s.pops = vec![p];
        s.spikes.insert("ax".into(), vec![(4.0, 59)]);
        assert!(saltatory(&s));
        s.pops[0].params.insert("seg5_gna_scale".into(), 3.0);
        assert!(!saltatory(&s));
    }

    #[test]
    fn big() {
        let mut s = snap();
        s.t_ms = 1000.0;
        s.pops = vec![pop("a", "bionet.lif", 8000), pop("b", "bionet.lif", 2000)];
        assert!(big_network(&s));
        s.t_ms = 999.0;
        assert!(!big_network(&s));
    }

    #[test]
    fn lesson_mode_limits_detectors() {
        let mut s = snap();
        s.in_lesson = true;
        s.engine_error = Some("nonfinite_state".into());
        s.pops = vec![pop("a", "bionet.lif", 10000)];
        s.t_ms = 2000.0;
        let wanted: BTreeSet<String> = ["kaboom", "big_network", "first_run"].iter().map(|s| s.to_string()).collect();
        assert_eq!(evaluate(&s, &DetectorMemory::default(), &wanted).into_iter().collect::<Vec<_>>(), vec!["kaboom"]);
        s.in_lesson = false;
        assert_eq!(evaluate(&s, &DetectorMemory::default(), &wanted).len(), 3);
    }

    #[test]
    fn budget_10k_neurons() {
        // 10 000 neurons at 10 Hz for 2 s = 200 000 spikes; every detector once.
        let mut s = snap();
        s.pops = (0..10).map(|i| pop(&format!("p{i}"), "bionet.lif", 1000)).collect();
        s.projections = (0..9).map(|i| proj(&format!("p{i}"), &format!("p{}", i + 1), false)).collect();
        for i in 0..10 {
            let v: Vec<(f64, u32)> = (0..20_000u32).map(|k| ((k as f64 * 0.1) % 2000.0, k % 1000)).collect();
            s.spikes.insert(format!("p{i}"), v);
        }
        let wanted: BTreeSet<String> = DETECTOR_IDS_SNAPSHOT.iter().map(|s| s.to_string()).collect();
        let t0 = std::time::Instant::now();
        let _ = evaluate(&s, &DetectorMemory::default(), &wanted);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        // The plan's budget is 2 ms in release on dn1; debug builds get a generous bound.
        assert!(ms < if cfg!(debug_assertions) { 400.0 } else { 20.0 }, "{ms} ms");
    }

    const DETECTOR_IDS_SNAPSHOT: &[&str] = &[
        "first_run", "first_spike_sandbox", "first_action_potential", "builder", "refractory_ceiling", "synfire_chain", "ei_balance", "burster",
        "limit_cycle", "hopf_found", "butterfly", "kaboom", "stable_cn", "collision", "saltatory", "big_network",
    ];
}
