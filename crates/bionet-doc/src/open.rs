//! Open instruments (LI1): the analysis instruments of lane L-instruments stored in a document.
//!
//! The JSON of an `InstrumentKind::Open` instrument is `{"type": "open", "spec": {"kind": "phase", ...}}` where
//! `spec` has exactly the shape of `bionet-app`'s `instruments::spec::Instrument` and of L-lessonfmt D-F11 (`kind`
//! tag, snake_case, same field names, plus the LI3 fields and `gating`), so it can be handed to the app as is.
//! Populations and projections are referenced by document id; the plain structs reject unknown fields (D19).
use crate::{canon_f64, catalog::Catalog, error::DocError, model::Document, validate::*};
use serde::{Deserialize, Serialize};

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_true(b: &bool) -> bool {
    *b
}
fn yes() -> bool {
    true
}
fn is_default_measure(m: &OpenSweepMeasure) -> bool {
    *m == OpenSweepMeasure::IsiRate
}

/// Maximum number of extra phase-plane seeds.
pub const MAX_OPEN_SEEDS: usize = 16;
/// Maximum number of points of an in-instrument sweep or scan.
pub const MAX_OPEN_POINTS: usize = 200;

/// One trace: exactly one of `pop` / `proj`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenTraceRef {
    /// Population id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    /// Projection id (state `w` or a synapse state; `neuron` is the synapse index).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    /// State name.
    pub state: String,
    /// Neuron (or synapse) index.
    pub neuron: u32,
}

/// Several traces of one target; `neurons: None` = every recorded trace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenTraceSel {
    /// Population id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    /// Projection id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    /// State name.
    pub state: String,
    /// Selected neurons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neurons: Option<Vec<u32>>,
}

/// Reference curve from a CSV (repository-relative path).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenOverlay {
    /// Repository-relative `.csv` path.
    pub csv: String,
    /// X column.
    pub x_col: String,
    /// Y column.
    pub y_col: String,
    /// Legend label.
    pub label: String,
    /// Book figure id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<String>,
}

/// Half-open time window in ms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenWindow {
    /// Start.
    pub t_start_ms: f64,
    /// End.
    pub t_end_ms: f64,
}

/// Histogram data source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenHistSource {
    /// Inter-spike intervals of a population.
    Isi,
    /// Last sample of every probed trace.
    TraceLast,
}

/// Inclusive linear grid of `n` points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRange {
    /// First value.
    pub from: f64,
    /// Last value.
    pub to: f64,
    /// Number of points.
    pub n: usize,
}

/// Quantity of a self-contained `sweep_curve`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenSweepMeasure {
    /// 1000 / mean ISI (Hz).
    #[default]
    IsiRate,
    /// Spikes per neuron and second.
    Rate,
    /// Spike count in the window.
    Count,
}

/// An open instrument: D-F11 kinds plus `gating`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OpenInstrument {
    /// Time series.
    Trace {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Traces.
        traces: Vec<OpenTraceSel>,
        /// Reference overlays.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<OpenOverlay>,
    },
    /// Spike raster of populations.
    Raster {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population ids.
        pops: Vec<String>,
    },
    /// Phase plane.
    Phase {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Abscissa trace.
        x: OpenTraceRef,
        /// Ordinate trace.
        y: OpenTraceRef,
        /// Draw nullclines.
        #[serde(default, skip_serializing_if = "is_false")]
        nullclines: bool,
        /// Draw the vector field.
        #[serde(default, skip_serializing_if = "is_false")]
        vector_field: bool,
        /// Draw fixed points.
        #[serde(default, skip_serializing_if = "is_false")]
        fixed_points: bool,
        /// Reference overlays.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<OpenOverlay>,
        /// Fixed x range `[lo, hi]`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        /// Fixed y range `[lo, hi]`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_range: Option<[f64; 2]>,
        /// Extra trajectory starts `[x, y]`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        seeds: Vec<[f64; 2]>,
        /// Apply event rules to trajectories (default true).
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        hybrid: bool,
    },
    /// Space-time heatmap.
    SpaceTime {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population id.
        pop: String,
        /// State name.
        state: String,
    },
    /// V(x) snapshots.
    Profile {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population id.
        pop: String,
        /// State name.
        state: String,
        /// Snapshot times.
        t_ms: Vec<f64>,
    },
    /// Histogram (ISI or last sample).
    Histogram {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Source.
        source: OpenHistSource,
        /// Population id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pop: Option<String>,
        /// Projection id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        proj: Option<String>,
        /// State name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        state: Option<String>,
        /// Number of bins, 1..=1000.
        bins: u32,
        /// Window.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window: Option<OpenWindow>,
    },
    /// Population rate / PSTH.
    Rate {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population ids.
        pops: Vec<String>,
        /// Bin width in ms.
        bin_ms: f64,
    },
    /// Difference of two traces.
    Difference {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Minuend.
        a: OpenTraceRef,
        /// Subtrahend.
        b: OpenTraceRef,
        /// Absolute difference.
        #[serde(default, skip_serializing_if = "is_false")]
        abs: bool,
    },
    /// f-I style curve; self-contained when `pop` and `name` are given.
    SweepCurve {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Reference overlays.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<OpenOverlay>,
        /// Swept population id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pop: Option<String>,
        /// Swept parameter.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Explicit values.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        values: Option<Vec<f64>>,
        /// Value grid.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range: Option<OpenRange>,
        /// Quantity plotted.
        #[serde(default, skip_serializing_if = "is_default_measure")]
        measure: OpenSweepMeasure,
        /// Run length per point.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration_ms: Option<f64>,
        /// Measure from this time on.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window_from_ms: Option<f64>,
    },
    /// Bifurcation diagram; an IR scan when `param` and `range` are given.
    Bifurcation {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population id.
        pop: String,
        /// State on the diagram's ordinate.
        state: String,
        /// Window for sweep data.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window: Option<OpenWindow>,
        /// Scanned parameter.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        param: Option<String>,
        /// Scan grid.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range: Option<OpenRange>,
        /// Second state of the plane.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y: Option<String>,
    },
    /// Steady states and time constants of the gating-like states of a population.
    Gating {
        /// Title.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        /// Population id.
        pop: String,
        /// Abscissa state (default: the first state).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<String>,
        /// Abscissa range `[lo, hi]`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        /// Also draw the time constants.
        #[serde(default, skip_serializing_if = "is_false")]
        tau: bool,
    },
}

impl OpenInstrument {
    /// Kind name as in the JSON tag.
    pub fn kind(&self) -> &'static str {
        match self {
            OpenInstrument::Trace { .. } => "trace",
            OpenInstrument::Raster { .. } => "raster",
            OpenInstrument::Phase { .. } => "phase",
            OpenInstrument::SpaceTime { .. } => "space_time",
            OpenInstrument::Profile { .. } => "profile",
            OpenInstrument::Histogram { .. } => "histogram",
            OpenInstrument::Rate { .. } => "rate",
            OpenInstrument::Difference { .. } => "difference",
            OpenInstrument::SweepCurve { .. } => "sweep_curve",
            OpenInstrument::Bifurcation { .. } => "bifurcation",
            OpenInstrument::Gating { .. } => "gating",
        }
    }

    /// Ids of the populations and projections this instrument refers to.
    pub fn referenced_nodes(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        fn add<'a>(v: &mut Vec<&'a str>, p: &'a Option<String>) {
            if let Some(p) = p {
                v.push(p.as_str());
            }
        }
        match self {
            OpenInstrument::Trace { traces, .. } => {
                for t in traces {
                    add(&mut v, &t.pop);
                    add(&mut v, &t.proj);
                }
            }
            OpenInstrument::Raster { pops, .. } | OpenInstrument::Rate { pops, .. } => {
                for p in pops {
                    v.push(p.as_str());
                }
            }
            OpenInstrument::Phase { x, y, .. } => {
                add(&mut v, &x.pop);
                add(&mut v, &x.proj);
                add(&mut v, &y.pop);
                add(&mut v, &y.proj);
            }
            OpenInstrument::Difference { a, b, .. } => {
                add(&mut v, &a.pop);
                add(&mut v, &a.proj);
                add(&mut v, &b.pop);
                add(&mut v, &b.proj);
            }
            OpenInstrument::Histogram { pop, proj, .. } => {
                add(&mut v, pop);
                add(&mut v, proj);
            }
            OpenInstrument::SweepCurve { pop, .. } => add(&mut v, pop),
            OpenInstrument::SpaceTime { pop, .. }
            | OpenInstrument::Profile { pop, .. }
            | OpenInstrument::Bifurcation { pop, .. }
            | OpenInstrument::Gating { pop, .. } => {
                v.push(pop.as_str());
            }
        }
        v
    }

    /// (population id, neuron) pairs this instrument selects explicitly.
    pub fn neuron_refs(&self) -> Vec<(&str, u32)> {
        let mut v = Vec::new();
        fn tr<'a>(v: &mut Vec<(&'a str, u32)>, t: &'a OpenTraceRef) {
            if let Some(p) = &t.pop {
                v.push((p.as_str(), t.neuron));
            }
        }
        match self {
            OpenInstrument::Trace { traces, .. } => {
                for t in traces {
                    if let (Some(p), Some(l)) = (&t.pop, &t.neurons) {
                        v.extend(l.iter().map(|n| (p.as_str(), *n)));
                    }
                }
            }
            OpenInstrument::Phase { x, y, .. } => {
                tr(&mut v, x);
                tr(&mut v, y);
            }
            OpenInstrument::Difference { a, b, .. } => {
                tr(&mut v, a);
                tr(&mut v, b);
            }
            _ => {}
        }
        v
    }

    /// Normalises `-0.0` to `0.0` in every float (D17).
    pub fn canonicalize(&mut self) {
        let c = |x: &mut f64| *x = canon_f64(*x);
        let c2 = |r: &mut Option<[f64; 2]>| {
            if let Some(r) = r {
                r[0] = canon_f64(r[0]);
                r[1] = canon_f64(r[1]);
            }
        };
        let cr = |r: &mut Option<OpenRange>| {
            if let Some(r) = r {
                r.from = canon_f64(r.from);
                r.to = canon_f64(r.to);
            }
        };
        let cw = |w: &mut Option<OpenWindow>| {
            if let Some(w) = w {
                w.t_start_ms = canon_f64(w.t_start_ms);
                w.t_end_ms = canon_f64(w.t_end_ms);
            }
        };
        match self {
            OpenInstrument::Phase { x_range, y_range, seeds, .. } => {
                c2(x_range);
                c2(y_range);
                for s in seeds {
                    c(&mut s[0]);
                    c(&mut s[1]);
                }
            }
            OpenInstrument::Profile { t_ms, .. } => t_ms.iter_mut().for_each(c),
            OpenInstrument::Histogram { window, .. } => cw(window),
            OpenInstrument::Rate { bin_ms, .. } => c(bin_ms),
            OpenInstrument::SweepCurve { values, range, duration_ms, window_from_ms, .. } => {
                if let Some(v) = values {
                    v.iter_mut().for_each(c);
                }
                cr(range);
                duration_ms.iter_mut().for_each(c);
                window_from_ms.iter_mut().for_each(c);
            }
            OpenInstrument::Bifurcation { window, range, .. } => {
                cw(window);
                cr(range);
            }
            OpenInstrument::Gating { x_range, .. } => c2(x_range),
            _ => {}
        }
    }
}

fn invalid(id: &str, field: &str, reason: &str) -> DocError {
    DocError::InvalidValue { what: format!("instruments.{id}.spec.{field}"), reason: reason.to_string() }
}

fn range2(id: &str, field: &str, r: &Option<[f64; 2]>) -> Result<(), DocError> {
    if let Some([a, b]) = r {
        check_finite(format!("instruments.{id}.spec.{field}"), *a)?;
        check_finite(format!("instruments.{id}.spec.{field}"), *b)?;
        if a >= b {
            return Err(invalid(id, field, "must be [lo, hi] with lo < hi"));
        }
    }
    Ok(())
}

fn grid(id: &str, field: &str, r: &OpenRange) -> Result<(), DocError> {
    check_finite(format!("instruments.{id}.spec.{field}.from"), r.from)?;
    check_finite(format!("instruments.{id}.spec.{field}.to"), r.to)?;
    if !(2..=MAX_OPEN_POINTS).contains(&r.n) {
        return Err(invalid(id, field, &format!("n must be within 2..={MAX_OPEN_POINTS}")));
    }
    Ok(())
}

fn window(id: &str, w: &Option<OpenWindow>) -> Result<(), DocError> {
    if let Some(w) = w {
        check_finite(format!("instruments.{id}.spec.window"), w.t_start_ms)?;
        check_finite(format!("instruments.{id}.spec.window"), w.t_end_ms)?;
        if w.t_start_ms < 0.0 || w.t_end_ms <= w.t_start_ms {
            return Err(invalid(id, "window", "must satisfy 0 <= t_start_ms < t_end_ms"));
        }
    }
    Ok(())
}

fn overlays(id: &str, o: &[OpenOverlay]) -> Result<(), DocError> {
    for o in o {
        let ok_path = !o.csv.is_empty()
            && o.csv.ends_with(".csv")
            && !o.csv.starts_with('/')
            && !o.csv.contains(['\\', ':'])
            && o.csv.split('/').all(|s| !s.is_empty() && s != ".." && s != ".");
        if !ok_path {
            return Err(invalid(id, "overlays.csv", "must be a repository-relative .csv path"));
        }
        if o.x_col.is_empty() || o.y_col.is_empty() || o.label.is_empty() || o.figure.as_ref().is_some_and(|f| f.is_empty()) {
            return Err(invalid(id, "overlays", "columns and label must not be empty"));
        }
    }
    Ok(())
}

/// Population `pop` must exist; its component must have `state` (when given).
fn pop_state(doc: &Document, cat: &Catalog, id: &str, pop: &str, state: Option<&str>) -> Result<u32, DocError> {
    let Some(p) = doc.populations.get(pop) else {
        return Err(DocError::DanglingReference { from: id.to_string(), to: pop.to_string() });
    };
    let comp = pop_component(doc, cat, pop)?;
    if let Some(s) = state {
        if find_state(comp, s).is_none() {
            return Err(DocError::UnknownState { node: pop.to_string(), state: s.to_string() });
        }
    }
    Ok(p.size)
}

/// Exactly one of pop/proj; the target and state must exist. Returns the population size if it is one.
fn target(doc: &Document, cat: &Catalog, id: &str, pop: &Option<String>, proj: &Option<String>, state: &str) -> Result<Option<u32>, DocError> {
    match (pop, proj) {
        (Some(p), None) => pop_state(doc, cat, id, p, Some(state)).map(Some),
        (None, Some(q)) => {
            let Some(pr) = doc.projections.get(q) else {
                return Err(DocError::DanglingReference { from: id.to_string(), to: q.clone() });
            };
            if state != "w" {
                let syn = cat.get(&pr.synapse).ok_or_else(|| DocError::UnknownComponent { node: q.clone(), component: pr.synapse.clone() })?;
                if find_state(syn, state).is_none() {
                    return Err(DocError::UnknownState { node: q.clone(), state: state.to_string() });
                }
            }
            Ok(None)
        }
        _ => Err(invalid(id, "pop/proj", "exactly one of pop and proj is required")),
    }
}

fn trace_ref(doc: &Document, cat: &Catalog, id: &str, t: &OpenTraceRef) -> Result<(), DocError> {
    if let Some(size) = target(doc, cat, id, &t.pop, &t.proj, &t.state)? {
        if t.neuron >= size {
            return Err(DocError::NeuronOutOfRange { instrument: id.to_string(), neuron: t.neuron, size });
        }
    }
    Ok(())
}

fn pops(doc: &Document, cat: &Catalog, id: &str, list: &[String]) -> Result<(), DocError> {
    if list.is_empty() {
        return Err(invalid(id, "pops", "must not be empty"));
    }
    for p in list {
        pop_state(doc, cat, id, p, None)?;
    }
    Ok(())
}

/// Validates an open instrument against the document and the catalog.
pub fn check_open_instrument(doc: &Document, cat: &Catalog, id: &str, i: &OpenInstrument) -> Result<(), DocError> {
    match i {
        OpenInstrument::Trace { traces, overlays: o, .. } => {
            if traces.is_empty() {
                return Err(invalid(id, "traces", "must not be empty"));
            }
            for t in traces {
                if let Some(size) = target(doc, cat, id, &t.pop, &t.proj, &t.state)? {
                    if let Some(n) = t.neurons.as_ref().and_then(|l| l.iter().find(|n| **n >= size)) {
                        return Err(DocError::NeuronOutOfRange { instrument: id.to_string(), neuron: *n, size });
                    }
                }
                if t.neurons.as_ref().is_some_and(|l| l.is_empty()) {
                    return Err(invalid(id, "traces.neurons", "must not be empty (omit it for all)"));
                }
            }
            overlays(id, o)
        }
        OpenInstrument::Raster { pops: p, .. } => pops(doc, cat, id, p),
        OpenInstrument::Rate { pops: p, bin_ms, .. } => {
            pops(doc, cat, id, p)?;
            check_finite(format!("instruments.{id}.spec.bin_ms"), *bin_ms)?;
            if *bin_ms <= 0.0 {
                return Err(invalid(id, "bin_ms", "must be > 0"));
            }
            Ok(())
        }
        OpenInstrument::Phase { x, y, x_range, y_range, seeds, overlays: o, .. } => {
            trace_ref(doc, cat, id, x)?;
            trace_ref(doc, cat, id, y)?;
            range2(id, "x_range", x_range)?;
            range2(id, "y_range", y_range)?;
            if seeds.len() > MAX_OPEN_SEEDS {
                return Err(invalid(id, "seeds", &format!("at most {MAX_OPEN_SEEDS}")));
            }
            for s in seeds {
                check_finite(format!("instruments.{id}.spec.seeds"), s[0])?;
                check_finite(format!("instruments.{id}.spec.seeds"), s[1])?;
            }
            overlays(id, o)
        }
        OpenInstrument::SpaceTime { pop, state, .. } => pop_state(doc, cat, id, pop, Some(state)).map(|_| ()),
        OpenInstrument::Profile { pop, state, t_ms, .. } => {
            pop_state(doc, cat, id, pop, Some(state))?;
            if t_ms.is_empty() {
                return Err(invalid(id, "t_ms", "must not be empty"));
            }
            for t in t_ms {
                check_finite(format!("instruments.{id}.spec.t_ms"), *t)?;
                if *t < 0.0 {
                    return Err(invalid(id, "t_ms", "must be >= 0"));
                }
            }
            Ok(())
        }
        OpenInstrument::Histogram { source, pop, proj, state, bins, window: w, .. } => {
            if !(1..=1000).contains(bins) {
                return Err(invalid(id, "bins", "must be within 1..=1000"));
            }
            window(id, w)?;
            match source {
                OpenHistSource::Isi => {
                    if proj.is_some() || state.is_some() {
                        return Err(invalid(id, "source", "isi takes a pop and no proj or state"));
                    }
                    let Some(p) = pop else { return Err(invalid(id, "pop", "isi needs a pop")) };
                    pop_state(doc, cat, id, p, None).map(|_| ())
                }
                OpenHistSource::TraceLast => {
                    let st = state.as_deref().unwrap_or(if proj.is_some() { "w" } else { "v" });
                    target(doc, cat, id, pop, proj, st).map(|_| ())
                }
            }
        }
        OpenInstrument::Difference { a, b, .. } => {
            trace_ref(doc, cat, id, a)?;
            trace_ref(doc, cat, id, b)
        }
        OpenInstrument::SweepCurve { overlays: o, pop, name, values, range, duration_ms, window_from_ms, .. } => {
            overlays(id, o)?;
            match (pop, name) {
                (Some(p), Some(n)) => {
                    pop_state(doc, cat, id, p, None)?;
                    let comp = pop_component(doc, cat, p)?;
                    if find_param(comp, n).is_none() {
                        return Err(DocError::UnknownParam { node: p.clone(), param: n.clone() });
                    }
                    match (values, range) {
                        (Some(v), None) => {
                            if !(2..=MAX_OPEN_POINTS).contains(&v.len()) {
                                return Err(invalid(id, "values", &format!("needs 2..={MAX_OPEN_POINTS} values")));
                            }
                            for x in v {
                                check_finite(format!("instruments.{id}.spec.values"), *x)?;
                            }
                        }
                        (None, Some(r)) => grid(id, "range", r)?,
                        _ => return Err(invalid(id, "values/range", "exactly one is required")),
                    }
                    if let Some(d) = duration_ms {
                        check_finite(format!("instruments.{id}.spec.duration_ms"), *d)?;
                        if *d <= 0.0 {
                            return Err(invalid(id, "duration_ms", "must be > 0"));
                        }
                    }
                    if let Some(w) = window_from_ms {
                        check_finite(format!("instruments.{id}.spec.window_from_ms"), *w)?;
                        if *w < 0.0 || duration_ms.is_some_and(|d| *w >= d) {
                            return Err(invalid(id, "window_from_ms", "must satisfy 0 <= window_from_ms < duration_ms"));
                        }
                    }
                    Ok(())
                }
                (None, None) if values.is_none() && range.is_none() && duration_ms.is_none() && window_from_ms.is_none() => Ok(()),
                _ => Err(invalid(id, "pop/name", "pop and name are needed together, and by values/range/duration_ms/window_from_ms")),
            }
        }
        OpenInstrument::Bifurcation { pop, state, window: w, param, range, y, .. } => {
            pop_state(doc, cat, id, pop, Some(state))?;
            window(id, w)?;
            match (param, range) {
                (Some(pm), Some(r)) => {
                    let comp = pop_component(doc, cat, pop)?;
                    if find_param(comp, pm).is_none() {
                        return Err(DocError::UnknownParam { node: pop.clone(), param: pm.clone() });
                    }
                    grid(id, "range", r)?;
                    if r.from == r.to {
                        return Err(invalid(id, "range", "from and to must differ"));
                    }
                    if let Some(y) = y {
                        if find_state(comp, y).is_none() {
                            return Err(DocError::UnknownState { node: pop.clone(), state: y.clone() });
                        }
                        if y == state {
                            return Err(invalid(id, "y", "must differ from state"));
                        }
                    }
                    Ok(())
                }
                (None, None) if y.is_none() => Ok(()),
                _ => Err(invalid(id, "param/range", "param and range are needed together (and by y)")),
            }
        }
        OpenInstrument::Gating { pop, x, x_range, .. } => {
            pop_state(doc, cat, id, pop, x.as_deref())?;
            if pop_component(doc, cat, pop)?.odes.is_empty() {
                return Err(invalid(id, "pop", "the component has no ODEs"));
            }
            range2(id, "x_range", x_range)
        }
    }
}
