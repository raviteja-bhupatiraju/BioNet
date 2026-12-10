//! `compute(spec, env) -> Figure`: every instrument kind as a pure function of its data.
use super::data::{InstrumentData, PopModel, SweepData};
use super::figure::*;
use super::overlay::{overlay_series, RefStore};
use super::phase::{self, PhaseOpts};
use super::spec::{HistSource, Instrument, SweepMeasure, TraceRef, Window as SpecWindow};
use super::sweep::{lif_rate_hz, measure_point};
use bionet_analysis::{histogram, isi_cv, isi_mean, isis, psth, rate_hz, Trace, Window};
use egui::Color32;
use std::collections::BTreeMap;

/// Everything an instrument may read.
pub struct Env<'a> {
    pub data: &'a InstrumentData,
    /// Equations per population id.
    pub models: &'a BTreeMap<String, PopModel>,
    pub sweep: Option<&'a SweepData>,
    pub refs: &'a RefStore,
    pub pop_colors: &'a BTreeMap<String, Color32>,
}

/// Maximum number of time columns of a space-time heatmap.
pub const MAX_COLUMNS: usize = 800;

fn win(w: &Option<SpecWindow>, d: &InstrumentData) -> Window {
    match w {
        Some(w) => Window::new(w.t_start_ms, w.t_end_ms),
        None => Window::new(f64::NEG_INFINITY, d.t_end_ms + d.dt_ms.max(1e-9) * 0.5),
    }
}

/// Empty-state text of the spike plots: before a run, press Run; after a run, the group is silent.
fn no_spikes_text(d: &InstrumentData, pops: &[String]) -> String {
    if d.t_end_ms > 0.0 {
        format!("No spikes from {} in 0-{} ms. The group is silent: connect an input to it or raise its input current, then run again.", pops.join(", "), trim_num(d.t_end_ms))
    } else {
        "No spikes yet: press Run.".into()
    }
}

fn pop_color(env: &Env, pop: &str, k: usize) -> SeriesColor {
    env.pop_colors.get(pop).map(|c| SeriesColor::from_color(*c)).unwrap_or(SeriesColor::Palette(k))
}

fn add_overlays(fig: &mut Figure, env: &Env, spec: &Instrument) {
    // reference curves go under the simulated ones so both stay visible where they coincide
    for (k, o) in spec.overlays().iter().enumerate() {
        match overlay_series(env.refs, o) {
            Ok(s) => fig.lines.insert(k, s),
            Err(e) => fig.notes.push(format!("Published curve not shown: {e}")),
        }
    }
}

/// The unit in an axis label such as `cell.i_e (pA)` (None when the label has none).
pub fn unit_in_label(label: &str) -> Option<String> {
    let (a, b) = (label.rfind('(')?, label.rfind(')')?);
    (b > a + 1).then(|| label[a + 1..b].to_string())
}

/// A number with at most 2 decimals and no trailing zeros: 200.0 -> "200", 135.142 -> "135.14".
pub fn trim_num(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

/// A number with 3 significant figures and no trailing zeros: 0.003710 -> "0.00371", 1.0 -> "1", 135.14 -> "135".
pub fn sig3(v: f64) -> String {
    if !v.is_finite() {
        return v.to_string();
    }
    if v == 0.0 {
        return "0".into();
    }
    let d = (2 - v.abs().log10().floor() as i32).max(0) as usize;
    let s = format!("{:.*}", d, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

/// "v (mV)", or the bare name for a missing or dimensionless ("1") unit.
pub fn axis_label(name: &str, unit: Option<&str>) -> String {
    match unit.filter(|u| !u.is_empty() && *u != "1") {
        Some(u) => format!("{name} ({u})"),
        None => name.to_string(),
    }
}

/// Unit label of `pop.state` from the group's component (None for dimensionless states).
/// (Without a model, the membrane potential `v` is in mV, BioNet's unit convention.)
fn state_unit(env: &Env, pop: &str, state: &str) -> Option<String> {
    let Some(m) = env.models.get(pop) else { return (state == "v").then(|| "mV".to_string()) };
    let u = m.component.states.iter().find(|s| s.name == state)?.unit_label.clone();
    (!u.is_empty() && u != "1").then_some(u)
}

fn no_model(fig: &mut Figure, pop: &str) {
    fig.empty = Some(format!("No equations for \"{pop}\": pick a group whose component changes over time (it has differential equations)."));
}

pub fn compute(spec: &Instrument, env: &Env) -> Figure {
    let title = spec.title();
    let d = env.data;
    match spec {
        Instrument::Trace { traces, .. } => {
            let weights = traces.iter().any(|t| t.proj.is_some() && t.state == "w");
            let y_label = match traces.first() {
                Some(t) if !weights => axis_label(&t.state, state_unit(env, t.target(), &t.state).as_deref()),
                _ => String::new(),
            };
            let mut fig = Figure::new(&title, "t (ms)", y_label);
            let mut k = 0;
            for sel in traces {
                let target = sel.target();
                let Some(map) = d.traces_of(target, &sel.state) else { continue };
                let many = map.len() > 1 || traces.len() > 1;
                for (n, tr) in map {
                    if sel.neurons.as_ref().is_some_and(|v| !v.contains(n)) {
                        continue;
                    }
                    let pts: Vec<[f64; 2]> = tr.t.iter().zip(&tr.y).map(|(t, y)| [*t, *y]).collect();
                    let s = if weights {
                        // one colour for every synapse: the spread matters, not one line (review D13)
                        let s = LineSeries::new("each line = one synapse", pts, SeriesColor::Palette(0), LineStyle::Solid).width(1.0);
                        if k == 0 {
                            s
                        } else {
                            s.quiet()
                        }
                    } else {
                        let color = if sel.pop.is_some() && !many { pop_color(env, target, k) } else { SeriesColor::Palette(k) };
                        let s = LineSeries::new(format!("{target}, neuron {n}"), pts, color, if many { palette_style(k) } else { LineStyle::Solid });
                        if k < 8 {
                            s
                        } else {
                            s.quiet()
                        }
                    };
                    fig.lines.push(s);
                    k += 1;
                }
            }
            if k == 0 {
                let t = traces.first();
                fig.empty = Some(match t {
                    Some(t) if t.proj.is_some() => format!("No weight recording of {} yet. Synapse weights are recorded only during lesson experiments; a normal Run does not record them.", t.target()),
                    Some(t) => format!("No recorded trace of {}.{} yet: select a neuron of that group and press Run.", t.target(), t.state),
                    None => "No traces selected.".into(),
                });
            }
            if weights {
                fig.y_label = "weight".into();
                let finals: Vec<f64> = traces.iter().filter_map(|t| d.traces_of(t.target(), &t.state)).flat_map(|m| m.values().filter_map(|tr| tr.y.last().copied())).collect();
                if let Some(line) = weight_summary(&finals) {
                    fig.readout.push(line);
                }
            }
            add_overlays(&mut fig, env, spec);
            fig
        }
        Instrument::Raster { pops, .. } => {
            let mut fig = Figure::new(&title, "t (ms)", "neuron");
            let mut offset = 0u32;
            for (k, p) in pops.iter().enumerate() {
                let Some(pd) = d.pops.get(p) else { continue };
                fig.scatter.push(Scatter { label: p.clone(), points: pd.spikes.iter().map(|(n, t)| [*t, (offset + n) as f64 + 0.5]).collect(), color: pop_color(env, p, k) });
                offset += pd.size;
            }
            if fig.scatter.iter().all(|s| s.points.is_empty()) {
                fig.empty = Some(no_spikes_text(d, pops));
            } else {
                fig.y_range = Some((0.0, offset.max(1) as f64));
            }
            fig
        }
        Instrument::Phase { x, y, nullclines, vector_field, fixed_points, x_range, y_range, seeds, hybrid, .. } => {
            let pop = x.target();
            let Some(pm) = env.models.get(pop) else {
                let mut fig = Figure::new(&title, &x.state, &y.state);
                no_model(&mut fig, pop);
                return fig;
            };
            let o = PhaseOpts {
                x: x.state.clone(),
                y: y.state.clone(),
                nullclines: *nullclines,
                vector_field: *vector_field,
                fixed_points: *fixed_points,
                x_range: x_range.map(|r| (r[0], r[1])),
                y_range: y_range.map(|r| (r[0], r[1])),
                seeds: seeds.clone(),
                hybrid: *hybrid,
                t_max: 300.0,
            };
            let mut fig = match phase::phase_plane(pm, &o, &title) {
                Ok(r) => r.figure,
                Err(e) => {
                    let mut f = Figure::new(&title, &x.state, &y.state);
                    f.empty = Some(e);
                    return f;
                }
            };
            if let Some(pts) = recorded_xy(d, x, y) {
                fig.lines.push(LineSeries::new("recorded", pts, SeriesColor::Palette(4), LineStyle::Dashed).width(1.4));
            }
            add_overlays(&mut fig, env, spec);
            fig
        }
        Instrument::SpaceTime { pop, state, .. } => {
            let mut f = space_time(d, pop, state, &title);
            // the colour bar and the readout carry the unit, not the state name (P3-24)
            if let Some(u) = state_unit(env, pop, state) {
                if let Some(h) = f.heatmap.as_mut() {
                    h.label = u.clone();
                }
                for r in f.readout.iter_mut() {
                    r.push(' ');
                    r.push_str(&u);
                }
            }
            f
        }
        Instrument::Profile { pop, state, t_ms, .. } => {
            let mut fig = Figure::new(&title, "neuron (compartment)", axis_label(state, state_unit(env, pop, state).as_deref()));
            let Some(map) = d.traces_of(pop, state).filter(|m| m.len() >= 2) else {
                fig.empty = Some(format!("Press Run: BioNet records every neuron of {pop} while this tab is open."));
                return fig;
            };
            let times: Vec<f64> = if t_ms.is_empty() { (1..=4).map(|k| d.t_end_ms * k as f64 / 4.0).collect() } else { t_ms.clone() };
            for (k, t) in times.iter().enumerate() {
                let pts: Vec<[f64; 2]> = map.iter().filter_map(|(n, tr)| nearest_sample(tr, *t).map(|v| [*n as f64, v])).collect();
                if !pts.is_empty() {
                    fig.lines.push(LineSeries::palette(format!("t = {t:.1} ms"), pts, k).width(2.0));
                }
            }
            if fig.lines.is_empty() {
                fig.empty = Some("No samples at these times yet.".into());
            }
            fig
        }
        Instrument::Histogram { source, pop, proj, state, bins, window, .. } => histogram_fig(env, *source, pop.as_deref(), proj.as_deref(), state.as_deref(), *bins, window, &title),
        Instrument::Rate { pops, bin_ms, .. } => rate_fig(env, pops, *bin_ms, &title),
        Instrument::Difference { a, b, abs, .. } => {
            let u = state_unit(env, a.target(), &a.state);
            let base = if *abs { "|A - B|" } else { "A - B" };
            let mut fig = Figure::new(&title, "t (ms)", axis_label(base, u.as_deref()));
            match (d.trace(a.target(), &a.state, a.neuron), d.trace(b.target(), &b.state, b.neuron)) {
                (Some(ta), Some(tb)) => {
                    let pts = difference(ta, tb, *abs);
                    if let Some(m) = pts.iter().copied().reduce(|p, q| if q[1].abs() > p[1].abs() { q } else { p }) {
                        let us = u.as_deref().map(|u| format!(" {u}")).unwrap_or_default();
                        fig.readout.push(format!("largest gap {}{us} at t = {} ms", sig3(m[1].abs()), trim_num(m[0])));
                    }
                    fig.readout.push(format!("A = neuron {} of {}, B = neuron {} of {}", a.neuron, a.target(), b.neuron, b.target()));
                    fig.lines.push(LineSeries::palette(base, pts, 0).width(1.8));
                    fig.ref_lines.push(RefLine { vertical: false, at: 0.0, label: String::new() });
                }
                _ => {
                    fig.empty = Some(if a.target() == b.target() {
                        format!("Press Run to record neuron {} and neuron {} of {}.", a.neuron, b.neuron, a.target())
                    } else {
                        format!("Press Run to record neuron {} of {} and neuron {} of {}.", a.neuron, a.target(), b.neuron, b.target())
                    })
                }
            }
            fig
        }
        Instrument::SweepCurve { pop, name, measure, window_from_ms, .. } => sweep_fig(env, spec, pop.as_deref(), name.as_deref(), *measure, window_from_ms.unwrap_or(0.0), &title),
        Instrument::Bifurcation { pop, state, window, param, range, y, .. } => {
            let mut fig = Figure::new(&title, param.clone().unwrap_or_else(|| "parameter".into()), state.clone());
            if let (Some(sw), None) = (env.sweep, param) {
                return sweep_bifurcation(sw, pop, state, window, &title);
            }
            let Some(pm) = env.models.get(pop) else {
                no_model(&mut fig, pop);
                return fig;
            };
            let Some(p) = param.clone().or_else(|| phase::default_bif_param(pm)) else {
                fig.empty = Some("This component has no parameter to scan.".into());
                return fig;
            };
            let values = match range {
                Some(r) => r.values(),
                None => {
                    let decl = pm.component.params.iter().find(|q| q.name == p);
                    let (lo, hi) = match decl.and_then(|q| q.min.zip(q.max)) {
                        Some((lo, hi)) if p == "I" => (lo.max(-2.0), hi.min(1.0)),
                        Some(r) => r,
                        None => {
                            let v = pm.param(&p).unwrap_or(0.0);
                            (v - 1.0, v + 1.0)
                        }
                    };
                    (0..41).map(|k| lo + (hi - lo) * k as f64 / 40.0).collect()
                }
            };
            let ys = y.clone().or_else(|| pm.ode_states().into_iter().find(|s| s != state)).unwrap_or_default();
            match phase::bifurcation_scan(pm, &p, &values, state, &ys, &title) {
                Ok(r) => r.figure,
                Err(e) => {
                    fig.empty = Some(e);
                    fig
                }
            }
        }
        Instrument::Gating { pop, x, x_range, tau, .. } => {
            let Some(pm) = env.models.get(pop) else {
                let mut fig = Figure::new(&title, "v", "fraction open (0 to 1)");
                no_model(&mut fig, pop);
                return fig;
            };
            match phase::gating(pm, x.as_deref(), x_range.map(|r| (r[0], r[1])), *tau, &title) {
                Ok((f, _)) => f,
                Err(e) => {
                    let mut f = Figure::new(&title, "v", "fraction open (0 to 1)");
                    f.empty = Some(e);
                    f
                }
            }
        }
    }
}

/// Recorded (x, y) pairs of two probed traces with common samples.
pub fn recorded_xy(d: &InstrumentData, x: &TraceRef, y: &TraceRef) -> Option<Vec<[f64; 2]>> {
    let tx = d.trace(x.target(), &x.state, x.neuron)?;
    let ty = d.trace(y.target(), &y.state, y.neuron)?;
    let pts: Vec<[f64; 2]> = tx.t.iter().zip(&tx.y).filter_map(|(t, a)| ty.value_at(*t).map(|b| [*a, b])).collect();
    (pts.len() >= 2).then_some(pts)
}

/// "40 synapses: 21 ended strong (above 0.5), 19 weak" (strong = above the middle of the final weights).
pub fn weight_summary(finals: &[f64]) -> Option<String> {
    if finals.is_empty() {
        return None;
    }
    let lo = finals.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = finals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    if hi - lo <= 1e-9 * (1.0 + hi.abs()) {
        return Some(format!("{} synapses, all ending at {}", finals.len(), sig3(lo)));
    }
    let mid = 0.5 * (lo + hi);
    let strong = finals.iter().filter(|w| **w > mid).count();
    Some(format!("{} synapses: {strong} ended strong (above {}), {} weak", finals.len(), sig3(mid), finals.len() - strong))
}

fn nearest_sample(tr: &Trace, t: f64) -> Option<f64> {
    if tr.t.is_empty() {
        return None;
    }
    let i = tr.t.partition_point(|x| *x < t);
    let cand = [i.saturating_sub(1), i.min(tr.t.len() - 1)];
    cand.into_iter().min_by(|a, b| (tr.t[*a] - t).abs().total_cmp(&(tr.t[*b] - t).abs())).map(|k| tr.y[k])
}

/// a(t) - b(t) at the samples of a (b linearly interpolated), optionally absolute.
pub fn difference(a: &Trace, b: &Trace, abs: bool) -> Vec<[f64; 2]> {
    a.t.iter()
        .zip(&a.y)
        .filter_map(|(t, ya)| b.value_at(*t).map(|yb| [*t, if abs { (ya - yb).abs() } else { ya - yb }]))
        .collect()
}

/// Heatmap of `pop.state` over time (columns) and neuron index (rows).
pub fn space_time(d: &InstrumentData, pop: &str, state: &str, title: &str) -> Figure {
    let mut fig = Figure::new(title, "t (ms)", "neuron (compartment)");
    let Some(map) = d.traces_of(pop, state).filter(|m| m.len() >= 2) else {
        fig.empty = Some(format!("Press Run: BioNet records every neuron of {pop} while this tab is open."));
        return fig;
    };
    let neurons: Vec<u32> = map.keys().copied().collect();
    let len = map.values().map(|t| t.t.len()).min().unwrap_or(0);
    if len < 2 {
        fig.empty = Some("Not enough samples yet: press Run.".into());
        return fig;
    }
    let first = &map[&neurons[0]];
    let (t0, t1) = (first.t[0], first.t[len - 1]);
    let nx = len.min(MAX_COLUMNS);
    let ny = neurons.len();
    let mut values = vec![f32::NAN; nx * ny];
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    for (row, n) in neurons.iter().enumerate() {
        let tr = &map[n];
        let rest = tr.y[0];
        for col in 0..nx {
            let (a, b) = (col * len / nx, ((col + 1) * len / nx).max(col * len / nx + 1).min(len));
            // keep the sample farthest from the neuron's first value, so a spike inside a bucket is never lost
            let v = tr.y[a..b].iter().copied().max_by(|p, q| (p - rest).abs().total_cmp(&(q - rest).abs())).unwrap_or(f64::NAN) as f32;
            values[row * nx + col] = v;
            if v.is_finite() {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
    }
    if !(lo.is_finite() && hi.is_finite()) {
        fig.empty = Some("No finite samples.".into());
        return fig;
    }
    let (y0, y1) = (neurons[0] as f64, neurons[ny - 1] as f64 + 1.0);
    fig.heatmap = Some(Heatmap { x: (t0, t1), y: (y0, y1), nx, ny, values, lo, hi, label: state.to_string() });
    fig.readout.push(format!("{ny} neurons, {len} samples, {state} from {lo:.1} to {hi:.1}"));
    fig
}

#[allow(clippy::too_many_arguments)]
fn histogram_fig(env: &Env, source: HistSource, pop: Option<&str>, proj: Option<&str>, state: Option<&str>, bins: u32, window: &Option<SpecWindow>, title: &str) -> Figure {
    let d = env.data;
    let w = win(window, d);
    let bins = bins.clamp(1, 1000) as usize;
    match source {
        HistSource::Isi => {
            let mut fig = Figure::new(title, "time between spikes (ms)", "count");
            let p = pop.unwrap_or("");
            let Some(pd) = d.pops.get(p) else {
                fig.empty = Some("Pick a group in the Group menu above.".into());
                return fig;
            };
            let v = isis(&pd.spikes, None, w);
            if v.is_empty() {
                fig.empty = Some(if d.t_end_ms > 0.0 {
                    format!("{p} fired fewer than 2 spikes per neuron, so there are no gaps to measure yet. Run longer or give it more input.")
                } else {
                    format!("No interspike intervals of {p} yet: it needs two spikes per neuron.")
                });
                return fig;
            }
            let mut s = v.clone();
            s.sort_by(f64::total_cmp);
            let hi = s[((s.len() as f64 * 0.99) as usize).min(s.len() - 1)] * 1.05 + 1e-9;
            let h = histogram(&v, 0.0, hi, bins);
            fig.bars.push(Bars { label: format!("{p}: time between spikes"), edges: h.edges, heights: h.counts, color: pop_color(env, p, 0) });
            let mean = isi_mean(&pd.spikes, None, w).unwrap_or(f64::NAN);
            let rw = Window::new(w.t0.max(0.0), w.t1);
            fig.readout.push(format!("{} intervals between spikes, mean {mean:.2} ms", v.len()));
            match isi_cv(&pd.spikes, None, w) {
                Some(cv) => fig.readout.push(format!("CV = {cv:.2} (0 = clock-like, 1 = random)")),
                None => fig.readout.push("CV (spread of the gaps) needs at least 2 gaps".into()),
            }
            fig.readout.push(format!("firing rate {:.2} Hz per neuron", rate_hz(&pd.spikes, None, pd.size as usize, rw)));
            fig
        }
        HistSource::TraceLast => {
            let target = proj.or(pop).unwrap_or("");
            let st = state.unwrap_or(if proj.is_some() { "w" } else { "v" });
            let mut fig = Figure::new(title, if proj.is_some() { "final weight".to_string() } else { axis_label(st, state_unit(env, target, st).as_deref()) }, "count");
            let vals: Vec<f64> = d
                .traces_of(target, st)
                .map(|m| m.values().filter_map(|tr| tr.t.iter().zip(&tr.y).rev().find(|(t, _)| w.contains(**t)).map(|(_, y)| *y)).collect())
                .unwrap_or_default();
            if vals.is_empty() {
                fig.empty = Some(if proj.is_some() {
                    format!("No weight recording of {target} yet. Synapse weights are recorded only during lesson experiments.")
                } else {
                    format!("No traces of {target}.{st} yet.")
                });
                return fig;
            }
            let lo = vals.iter().cloned().fold(f64::INFINITY, f64::min);
            let hi = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let (lo, hi) = if hi > lo { (lo, hi + (hi - lo) * 1e-9) } else { (lo - 0.5, hi + 0.5) };
            let h = histogram(&vals, lo, hi, bins);
            fig.bars.push(Bars { label: format!("{target}.{st}"), edges: h.edges, heights: h.counts, color: SeriesColor::Palette(3) });
            let mean = vals.iter().sum::<f64>() / vals.len() as f64;
            fig.readout.push(format!("{} values, mean {}, range {} to {}", vals.len(), sig3(mean), sig3(lo), sig3(hi)));
            fig
        }
    }
}

fn rate_fig(env: &Env, pops: &[String], bin_ms: f64, title: &str) -> Figure {
    let d = env.data;
    let mut fig = Figure::new(title, "t (ms)", "firing rate (Hz)");
    let bin = if bin_ms > 0.0 { bin_ms } else { 10.0 };
    let w = Window::new(0.0, (d.t_end_ms / bin).ceil().max(1.0) * bin);
    for (k, p) in pops.iter().enumerate() {
        let Some(pd) = d.pops.get(p) else { continue };
        let h = psth(&pd.spikes, pd.size as usize, w, bin);
        let col = pop_color(env, p, k);
        let label = format!("{p}: spikes per neuron per second");
        if k == 0 {
            fig.bars.push(Bars { label: label.clone(), edges: h.edges.clone(), heights: h.counts.clone(), color: col });
        }
        let pts: Vec<[f64; 2]> = h.counts.iter().enumerate().map(|(i, c)| [0.5 * (h.edges[i] + h.edges[i + 1]), *c]).collect();
        let line = LineSeries::new(label, pts, col, palette_style(k)).width(1.8);
        // the first group's bars already carry its legend chip: one chip per measurement (review D13)
        fig.lines.push(if k == 0 { line.quiet() } else { line });
        let mean = rate_hz(&pd.spikes, None, pd.size as usize, Window::new(0.0, d.t_end_ms.max(bin)));
        fig.readout.push(format!("{p}: mean {mean:.2} Hz per neuron ({} neurons, {bin:.0} ms bins)", pd.size));
    }
    if fig.lines.iter().all(|l| l.points.iter().all(|p| p[1] == 0.0)) {
        fig.empty = Some(no_spikes_text(d, pops));
    }
    fig
}

/// LIF-shaped components get the closed-form f-I curve.
pub fn lif_analytic(pm: &PopModel, param: &str, xs: (f64, f64)) -> Option<LineSeries> {
    if param != "i_e" {
        return None;
    }
    let g = |n: &str| pm.param(n);
    let (tau, c, vr, vre, vth, tref) = (g("tau_m")?, g("c_m")?, g("v_rest")?, g("v_reset")?, g("v_th")?, g("t_ref")?);
    let pts = (0..=200).map(|k| xs.0 + (xs.1 - xs.0) * k as f64 / 200.0).map(|i| [i, lif_rate_hz(i, tau, c, vr, vre, vth, tref)]).collect();
    Some(LineSeries::new("formula (closed form)", pts, SeriesColor::Analytic, LineStyle::Dashed).width(1.6))
}

#[allow(clippy::too_many_arguments)]
fn sweep_fig(env: &Env, spec: &Instrument, pop: Option<&str>, name: Option<&str>, m: SweepMeasure, window_from: f64, title: &str) -> Figure {
    let label = env.sweep.map(|s| s.param.clone()).or_else(|| Some(format!("{}.{}", pop?, name?))).unwrap_or_else(|| "parameter".into());
    let ylabel = m.label();
    let mut fig = Figure::new(title, label, ylabel);
    let Some(sw) = env.sweep else {
        fig.empty = Some("Press Run sweep to measure the curve.".into());
        add_overlays(&mut fig, env, spec);
        return fig;
    };
    let p = pop.map(|s| s.to_string()).or_else(|| sw.points.first().and_then(|(_, d)| d.pops.keys().next().cloned())).unwrap_or_default();
    let pts: Vec<[f64; 2]> = sw.points.iter().filter_map(|(x, d)| measure_point(d, &p, m, window_from).map(|y| [*x, y])).collect();
    for q in &pts {
        fig.markers.push(Marker { at: *q, shape: MarkerShape::Filled, color: SeriesColor::Palette(0), label: String::new() });
    }
    if let (Some((lo, hi)), Some(pm), Some(n)) = (pts.first().zip(pts.last()).map(|(a, b)| (a[0], b[0])), env.models.get(&p), name) {
        if m != SweepMeasure::Count {
            if let Some(a) = lif_analytic(pm, n, (lo, hi)) {
                fig.lines.push(a);
            }
        }
    }
    // readouts with units (P3-24): "first firing at 200 pA", "highest rate 135.1 Hz"
    let with_unit = |v: f64, unit: Option<String>| match unit {
        Some(u) => format!("{} {u}", trim_num(v)),
        None => trim_num(v),
    };
    if let Some(first) = pts.iter().find(|q| q[1] > 0.0) {
        fig.readout.push(format!("first firing at {} (the rheobase)", with_unit(first[0], unit_in_label(&fig.x_label))));
    }
    if let Some(mx) = pts.iter().map(|q| q[1]).reduce(f64::max) {
        let what = if m == SweepMeasure::Count { "most spikes" } else { "highest rate" };
        fig.readout.push(format!("{what} {}", with_unit(mx, unit_in_label(ylabel))));
    }
    let xu = unit_in_label(&fig.x_label).map(|u| format!(" {u}")).unwrap_or_default();
    for (x, e) in sw.errors.iter().take(3) {
        fig.notes.push(if x.is_finite() { format!("value {}{xu}: {e}", trim_num(*x)) } else { e.clone() });
    }
    let failed = sw.errors.iter().filter(|(x, _)| x.is_finite()).count();
    if failed > 0 {
        fig.readout.push(format!("{} of {} points worked", sw.points.len(), sw.points.len() + failed));
    }
    fig.lines.insert(0, LineSeries::palette(format!("{p} measured"), pts, 0).width(2.0));
    add_overlays(&mut fig, env, spec);
    fig
}

/// The figure of a finished sweep outside an instrument tab (the Research Sweep tab): same axes, labels and
/// readouts as the f-I instrument, without the closed-form curve (no equations at hand).
pub fn sweep_result_figure(data: &SweepData, pop: &str, m: SweepMeasure, window_from_ms: f64, title: &str) -> Figure {
    let d = InstrumentData::new(0.1);
    let models = BTreeMap::new();
    let refs = RefStore::new(None);
    let colors = BTreeMap::new();
    let env = Env { data: &d, models: &models, sweep: Some(data), refs: &refs, pop_colors: &colors };
    let spec = Instrument::SweepCurve { title: Some(title.into()), overlays: vec![], pop: Some(pop.into()), name: None, values: None, range: None, measure: m, duration_ms: None, window_from_ms: Some(window_from_ms) };
    sweep_fig(&env, &spec, Some(pop), None, m, window_from_ms, title)
}

fn sweep_bifurcation(sw: &SweepData, pop: &str, state: &str, window: &Option<SpecWindow>, title: &str) -> Figure {
    let mut fig = Figure::new(title, sw.param.clone(), state.to_string());
    let (mut xs, mut lo, mut hi) = (Vec::new(), Vec::new(), Vec::new());
    for (x, d) in &sw.points {
        let Some(tr) = d.trace(pop, state, 0) else { continue };
        let w = win(window, d);
        let v: Vec<f64> = tr.t.iter().zip(&tr.y).filter(|(t, _)| w.contains(**t)).map(|(_, y)| *y).collect();
        if v.is_empty() {
            continue;
        }
        xs.push(*x);
        lo.push(v.iter().cloned().fold(f64::INFINITY, f64::min));
        hi.push(v.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
    }
    if xs.is_empty() {
        fig.empty = Some(format!("The sweep did not record {pop}.{state}."));
        return fig;
    }
    fig.bands.push(Band { x: xs.clone(), lo: lo.clone(), hi: hi.clone(), color: SeriesColor::Palette(2) });
    fig.lines.push(LineSeries::new("max", xs.iter().zip(&hi).map(|(a, b)| [*a, *b]).collect(), SeriesColor::Palette(2), LineStyle::Solid));
    fig.lines.push(LineSeries::new("min", xs.iter().zip(&lo).map(|(a, b)| [*a, *b]).collect(), SeriesColor::Palette(1), LineStyle::Dashed));
    fig
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruments::spec::TraceSel;

    struct Fx {
        data: InstrumentData,
        models: BTreeMap<String, PopModel>,
        refs: RefStore,
        colors: BTreeMap<String, Color32>,
    }
    impl Fx {
        fn new(data: InstrumentData) -> Self {
            Fx { data, models: BTreeMap::new(), refs: RefStore::new(None), colors: BTreeMap::new() }
        }
        fn env(&self) -> Env<'_> {
            Env { data: &self.data, models: &self.models, sweep: None, refs: &self.refs, pop_colors: &self.colors }
        }
    }

    #[test]
    fn isi_hist_cv() {
        let mut d = InstrumentData::new(0.1);
        d.add_pop("cell", 1, (1..=11).map(|k| (0, 10.0 * k as f64)).collect());
        d.t_end_ms = 120.0;
        let fx = Fx::new(d);
        let spec = Instrument::Histogram { title: None, source: HistSource::Isi, pop: Some("cell".into()), proj: None, state: None, bins: 10, window: None };
        let f = compute(&spec, &fx.env());
        assert_eq!(f.bars[0].heights.iter().sum::<f64>(), 10.0);
        assert!(f.readout.iter().any(|l| l == "CV = 0.00 (0 = clock-like, 1 = random)"), "{:?}", f.readout);
        assert!(f.readout[0].starts_with("10 intervals between spikes, mean 10.00 ms"), "{:?}", f.readout);
        let none = Instrument::Histogram { title: None, source: HistSource::Isi, pop: Some("x".into()), proj: None, state: None, bins: 10, window: None };
        assert!(compute(&none, &fx.env()).empty.is_some());
    }

    #[test]
    fn psth_rate() {
        let mut d = InstrumentData::new(1.0);
        // 100 neurons, each spikes once in [0, 10) and twice in [10, 20)
        let mut sp = Vec::new();
        for n in 0..100 {
            sp.push((n, 5.0));
            sp.push((n, 12.0));
            sp.push((n, 15.0));
        }
        d.add_pop("pop", 100, sp);
        d.t_end_ms = 20.0;
        let fx = Fx::new(d);
        let f = compute(&Instrument::Rate { title: None, pops: vec!["pop".into()], bin_ms: 10.0 }, &fx.env());
        assert_eq!(f.bars[0].heights, vec![100.0, 200.0]);
        assert_eq!(f.lines[0].points, vec![[5.0, 100.0], [15.0, 200.0]]);
        assert!(f.readout[0].contains("mean 150.00 Hz"), "{:?}", f.readout);
        assert_eq!(f.lines.iter().filter(|l| l.legend).count() + f.bars.len(), 1, "one legend chip for bars and line");
        assert_eq!(f.bars[0].label, "pop: spikes per neuron per second");
        assert_eq!(f.y_label, "firing rate (Hz)");
    }

    #[test]
    fn difference_abs() {
        let mut d = InstrumentData::new(1.0);
        d.add_trace("fe", "v", 0, vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 4.0]);
        d.add_trace("ee", "v", 0, vec![0.0, 1.0, 2.0], vec![0.0, 2.0, 3.0]);
        let fx = Fx::new(d);
        let spec = Instrument::Difference { title: None, a: TraceRef::pop("fe", "v", 0), b: TraceRef::pop("ee", "v", 0), abs: true };
        let f = compute(&spec, &fx.env());
        assert_eq!(f.lines[0].points, vec![[0.0, 0.0], [1.0, 1.0], [2.0, 1.0]]);
        assert_eq!(f.readout[0], "largest gap 1 mV at t = 1 ms", "{:?}", f.readout);
        assert_eq!(f.y_label, "|A - B| (mV)");
        let signed = Instrument::Difference { title: None, a: TraceRef::pop("fe", "v", 0), b: TraceRef::pop("ee", "v", 0), abs: false };
        assert_eq!(compute(&signed, &fx.env()).lines[0].points[1], [1.0, -1.0]);
    }

    #[test]
    fn weights_trace_and_hist() {
        let mut d = InstrumentData::new(1.0);
        for s in 0..20u32 {
            let fin = if s % 2 == 0 { 0.0 } else { 1.0 };
            d.add_trace("inputs", "w", s, vec![0.0, 100.0, 200.0], vec![0.5, 0.5 + (fin - 0.5) * 0.5, fin]);
        }
        let fx = Fx::new(d);
        let tr = Instrument::Trace { title: None, traces: vec![TraceSel { pop: None, proj: Some("inputs".into()), state: "w".into(), neurons: None }], overlays: vec![] };
        let f = compute(&tr, &fx.env());
        assert_eq!(f.lines.len(), 20);
        assert_eq!(f.y_label, "weight");
        assert_eq!(f.readout[0], "20 synapses: 10 ended strong (above 0.5), 10 weak");
        assert_eq!(f.lines.iter().filter(|l| l.legend).count(), 1);
        assert_eq!(f.lines[0].label, "each line = one synapse");
        let h = Instrument::Histogram { title: None, source: HistSource::TraceLast, pop: None, proj: Some("inputs".into()), state: None, bins: 2, window: None };
        let f = compute(&h, &fx.env());
        assert_eq!(f.bars[0].heights, vec![10.0, 10.0]);
    }

    #[test]
    fn readout_units() {
        assert_eq!(unit_in_label("cell.i_e (pA)"), Some("pA".into()));
        assert_eq!(unit_in_label("rate 1/ISI (Hz)"), Some("Hz".into()));
        assert_eq!(unit_in_label("spikes"), None);
        assert_eq!(trim_num(200.0), "200");
        assert_eq!(trim_num(135.1428), "135.14");
        assert_eq!(trim_num(0.5), "0.5");
        assert_eq!(trim_num(-0.001), "0");
        assert_eq!(sig3(0.00371), "0.00371");
        assert_eq!(sig3(1.0), "1");
        assert_eq!(sig3(135.14), "135");
        assert_eq!(sig3(-1.4036), "-1.4");
        assert_eq!(sig3(0.5), "0.5");
        assert_eq!(sig3(0.0), "0");
        assert_eq!(axis_label("v", Some("mV")), "v (mV)");
        assert_eq!(axis_label("x1", Some("1")), "x1");
        assert_eq!(axis_label("x1", None), "x1");
    }

    #[test]
    fn space_time_keeps_spikes() {
        let mut d = InstrumentData::new(0.01);
        let n = 2000usize;
        for c in 0..3u32 {
            let t: Vec<f64> = (0..n).map(|k| k as f64 * 0.01).collect();
            let y: Vec<f64> = (0..n).map(|k| if k == 1000 + c as usize { 40.0 } else { -65.0 }).collect();
            d.add_trace("axon", "v", c, t, y);
        }
        let f = space_time(&d, "axon", "v", "st");
        let h = f.heatmap.unwrap();
        assert_eq!((h.nx, h.ny), (MAX_COLUMNS, 3));
        assert_eq!(h.hi, 40.0);
        for row in 0..3 {
            assert!(h.values[row * h.nx..(row + 1) * h.nx].contains(&40.0), "row {row} lost its spike");
        }
    }

    #[test]
    fn axis_labels_carry_units() {
        let mut d = InstrumentData::new(1.0);
        d.add_trace("cell", "v", 0, vec![0.0, 1.0], vec![-65.0, -64.0]);
        d.add_trace("cell", "v", 1, vec![0.0, 1.0], vec![-65.0, -63.0]);
        let fx = Fx::new(d);
        let tr = Instrument::Trace { title: None, traces: vec![TraceSel { pop: Some("cell".into()), proj: None, state: "v".into(), neurons: None }], overlays: vec![] };
        let f = compute(&tr, &fx.env());
        assert_eq!(f.y_label, "v (mV)");
        assert_eq!(f.lines[0].label, "cell, neuron 0");
        let pr = Instrument::Profile { title: None, pop: "cell".into(), state: "v".into(), t_ms: vec![1.0] };
        assert_eq!(compute(&pr, &fx.env()).y_label, "v (mV)");
        let df = Instrument::Difference { title: None, a: TraceRef::pop("cell", "v", 0), b: TraceRef::pop("cell", "v", 1), abs: false };
        let f = compute(&df, &fx.env());
        assert_eq!(f.y_label, "A - B (mV)");
        assert_eq!(f.readout[0], "largest gap 1 mV at t = 1 ms");
        assert_eq!(f.readout[1], "A = neuron 0 of cell, B = neuron 1 of cell");
    }

    #[test]
    fn sweep_error_without_nan_prefix() {
        let sw = SweepData { param: "cell.i_e (pA)".into(), points: vec![], errors: vec![(f64::NAN, "x".into()), (300.0, "y".into())] };
        let f = sweep_result_figure(&sw, "cell", SweepMeasure::Rate, 0.0, "s");
        assert_eq!(f.notes, vec!["x".to_string(), "value 300 pA: y".to_string()]);
        assert!(f.readout.iter().any(|l| l == "0 of 1 points worked"), "{:?}", f.readout);
        assert_eq!(f.y_label, "firing rate (Hz)");
        assert!(!f.notes.iter().any(|n| n.contains("NaN")));
    }

    #[test]
    fn weights_empty_message_is_plain() {
        let fx = Fx::new(InstrumentData::new(1.0));
        let tr = Instrument::Trace { title: None, traces: vec![TraceSel { pop: None, proj: Some("inputs".into()), state: "w".into(), neurons: None }], overlays: vec![] };
        let h = Instrument::Histogram { title: None, source: HistSource::TraceLast, pop: None, proj: Some("inputs".into()), state: None, bins: 10, window: None };
        for spec in [tr, h] {
            let e = compute(&spec, &fx.env()).empty.expect("an empty state");
            assert!(e.contains("lesson experiments"), "{e}");
            for bad in ["D2", "stream", "book", "probe"] {
                assert!(!e.contains(bad), "{e}");
            }
        }
    }
}
