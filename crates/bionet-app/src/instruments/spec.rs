//! Instrument declarations: the JSON shapes of L-lessonfmt D-F11 (`kind` tag, snake_case) plus the additive fields of
//! docs/plans/l-instruments.md I2. Unknown fields are tolerated so newer lesson files keep working.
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

/// One trace: exactly one of `pop` / `proj`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub state: String,
    pub neuron: u32,
}

impl TraceRef {
    pub fn pop(pop: &str, state: &str, neuron: u32) -> Self {
        TraceRef { pop: Some(pop.into()), proj: None, state: state.into(), neuron }
    }
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).unwrap_or("")
    }
}

/// Several traces of one target; `neurons: None` = every recorded trace.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceSel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neurons: Option<Vec<u32>>,
}

impl TraceSel {
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).unwrap_or("")
    }
}

/// Textbook (reference) curve from a CSV (repository-relative path, normally `book/reference/out/*.csv`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Overlay {
    pub csv: String,
    pub x_col: String,
    pub y_col: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<String>,
    /// Long-format CSVs (one row per time and position): only the rows whose column equals the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(String, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Window {
    pub t_start_ms: f64,
    pub t_end_ms: f64,
}

impl Window {
    pub fn contains(&self, t: f64) -> bool {
        t >= self.t_start_ms && t < self.t_end_ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistSource {
    Isi,
    TraceLast,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Range {
    pub from: f64,
    pub to: f64,
    pub n: usize,
}

impl Range {
    pub fn values(&self) -> Vec<f64> {
        let n = self.n.max(2);
        (0..n).map(|i| self.from + (self.to - self.from) * i as f64 / (n - 1) as f64).collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SweepMeasure {
    /// 1000 / mean ISI (Hz): the textbook f-I definition.
    #[default]
    IsiRate,
    /// spikes / (neurons * window) (Hz).
    Rate,
    /// spike count in the window.
    Count,
}

impl SweepMeasure {
    /// Axis and menu label, shared by the f-I instrument and the Sweep tab.
    pub fn label(self) -> &'static str {
        match self {
            SweepMeasure::Rate => "firing rate (Hz)",
            SweepMeasure::IsiRate => "1 / mean gap between spikes (Hz)",
            SweepMeasure::Count => "spike count",
        }
    }
}

/// An instrument or plot (D-F11 kinds plus `gating`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Instrument {
    Trace {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        traces: Vec<TraceSel>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<Overlay>,
    },
    Raster {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pops: Vec<String>,
    },
    Phase {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        x: TraceRef,
        y: TraceRef,
        #[serde(default, skip_serializing_if = "is_false")]
        nullclines: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        vector_field: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        fixed_points: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<Overlay>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_range: Option<[f64; 2]>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        seeds: Vec<[f64; 2]>,
        #[serde(default = "yes", skip_serializing_if = "is_true")]
        hybrid: bool,
    },
    SpaceTime {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pop: String,
        state: String,
    },
    Profile {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pop: String,
        state: String,
        t_ms: Vec<f64>,
    },
    Histogram {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        source: HistSource,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pop: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        proj: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        state: Option<String>,
        bins: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window: Option<Window>,
    },
    Rate {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pops: Vec<String>,
        bin_ms: f64,
    },
    Difference {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        a: TraceRef,
        b: TraceRef,
        #[serde(default, skip_serializing_if = "is_false")]
        abs: bool,
    },
    SweepCurve {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<Overlay>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pop: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        values: Option<Vec<f64>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range: Option<Range>,
        #[serde(default)]
        measure: SweepMeasure,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration_ms: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window_from_ms: Option<f64>,
    },
    Bifurcation {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pop: String,
        state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window: Option<Window>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        param: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range: Option<Range>,
        /// Second state of the plane for the IR scan (default: the second state of the component).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y: Option<String>,
    },
    Gating {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pop: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        #[serde(default, skip_serializing_if = "is_false")]
        tau: bool,
    },
}

/// The kinds offered by the Add menu, in menu order: (kind, label). "weights" is not offered: only lesson runs
/// record synapse weights, and lessons open that instrument themselves.
pub const MENU: [(&str, &str); 10] = [
    ("phase", "Phase plane"),
    ("bifurcation", "Bifurcation scan (rest or rhythm)"),
    ("sweep_curve", "f-I curve (firing rate vs input)"),
    ("histogram", "ISI histogram (time between spikes)"),
    ("rate", "Group firing rate (PSTH)"),
    ("trace", "Traces (values over time)"),
    ("difference", "Difference of two traces"),
    ("space_time", "Space-time (cable)"),
    ("profile", "Voltage along the cable V(x)"),
    ("gating", "Gating curves (channel gates)"),
];

/// (what this instrument shows, what to try) for the "?" button, the Add menu and the tab tooltip.
pub fn help(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "phase" => (
            "Each point is one state of the model: the first value across, the second value up. Arrows show where the state moves next. On the solid orange line the across value stops changing; on the dashed blue line the up value stops changing (nullclines). Where the two lines cross, the model can rest (a fixed point).",
            "Click anywhere in the plane to start a path from there. A path that keeps circling means the model fires again and again (a limit cycle).",
        ),
        "bifurcation" => (
            "Turns one parameter step by step (across) and shows where the model ends up (up). A single line means it rests there: solid if it is stable, dashed if not. A shaded band means it swings between the band's top and bottom (an oscillation).",
            "The vertical dashed lines mark where resting and swinging switch (a Hopf point). Pick another parameter in the Scan list; the plot redraws by itself.",
        ),
        "sweep_curve" => (
            "Runs the network once for each input value and plots how fast the group fires. The first point above zero is the smallest input that makes the cell fire (the rheobase).",
            "Press Run sweep. Change the range with from and to, and the number of runs with points.",
        ),
        "histogram" => (
            "How long the gaps between spikes are (interspike intervals). The CV is the spread of the gaps: near 0 means clock-like firing, near 1 means random firing.",
            "Change Bins for more or less detail. Run longer to collect more gaps.",
        ),
        "rate" => (
            "How many spikes each neuron of the group fires per second, counted in short time bins (a PSTH, peri-stimulus time histogram).",
            "Bigger bins give a smoother curve; smaller bins show fast changes.",
        ),
        "trace" => ("A recorded value over time, for example the membrane voltage of one neuron.", "Zoom in on a group, click a neuron to record it, then press Run."),
        "difference" => (
            "The recording of neuron A minus the recording of neuron B, over time. A flat line at zero means the two match.",
            "Pick the two neurons with A # and B # (counting from 0). Tick |A - B| to see only the size of the gap.",
        ),
        "space_time" => (
            "The voltage of every compartment along a cable over time, as colours: time runs across, position along the cable runs up. A spike that travels shows up as a slanted stripe.",
            "Press Run. BioNet records every compartment while this tab is open.",
        ),
        "profile" => ("The voltage along the cable at a few moments: position along the cable across, voltage up.", "Press Run, then compare the curves to see how the voltage spreads along the cable."),
        "gating" => (
            "Each gate (m, h, n) is a door in the membrane that is between 0 (shut) and 1 (open). The curves show how far each door ends up open at each voltage, if the voltage stays put.",
            "Tick Time constants to see how fast each door moves instead.",
        ),
        "weights" => (
            "How the strength (weight) of each learning synapse changes during a run. A line that climbs is a synapse that got stronger.",
            "Synapse weights are recorded only in the learning lessons (Learn > Course).",
        ),
        "raster" => ("Every dot is one spike: time runs across, one row per neuron.", "Press Run to fill it."),
        _ => ("", ""),
    }
}

impl Instrument {
    pub fn kind(&self) -> &'static str {
        match self {
            Instrument::Trace { .. } => "trace",
            Instrument::Raster { .. } => "raster",
            Instrument::Phase { .. } => "phase",
            Instrument::SpaceTime { .. } => "space_time",
            Instrument::Profile { .. } => "profile",
            Instrument::Histogram { .. } => "histogram",
            Instrument::Rate { .. } => "rate",
            Instrument::Difference { .. } => "difference",
            Instrument::SweepCurve { .. } => "sweep_curve",
            Instrument::Bifurcation { .. } => "bifurcation",
            Instrument::Gating { .. } => "gating",
        }
    }

    /// Key for `help`: the kind, except that weight traces are "weights".
    pub fn help_key(&self) -> &'static str {
        match self {
            Instrument::Trace { traces, .. } if traces.iter().any(|t| t.proj.is_some() && t.state == "w") => "weights",
            other => other.kind(),
        }
    }

    pub fn explicit_title(&self) -> Option<&str> {
        match self {
            Instrument::Trace { title, .. }
            | Instrument::Raster { title, .. }
            | Instrument::Phase { title, .. }
            | Instrument::SpaceTime { title, .. }
            | Instrument::Profile { title, .. }
            | Instrument::Histogram { title, .. }
            | Instrument::Rate { title, .. }
            | Instrument::Difference { title, .. }
            | Instrument::SweepCurve { title, .. }
            | Instrument::Bifurcation { title, .. }
            | Instrument::Gating { title, .. } => title.as_deref(),
        }
    }

    /// Short title for tabs and the card header.
    pub fn title(&self) -> String {
        if let Some(t) = self.explicit_title() {
            return t.to_string();
        }
        match self {
            Instrument::Trace { traces, .. } => {
                if traces.iter().any(|t| t.proj.is_some() && t.state == "w") {
                    "Weights".into()
                } else {
                    "Traces".into()
                }
            }
            Instrument::Raster { .. } => "Raster".into(),
            Instrument::Phase { .. } => "Phase plane".into(),
            Instrument::SpaceTime { .. } => "Space-time".into(),
            Instrument::Profile { .. } => "Voltage along the cable".into(),
            Instrument::Histogram { source: HistSource::Isi, .. } => "ISI histogram".into(),
            Instrument::Histogram { .. } => "Histogram".into(),
            Instrument::Rate { .. } => "Group firing rate".into(),
            Instrument::Difference { abs: true, .. } => "|A - B|".into(),
            Instrument::Difference { .. } => "A - B".into(),
            Instrument::SweepCurve { .. } => "f-I curve".into(),
            Instrument::Bifurcation { .. } => "Bifurcation".into(),
            Instrument::Gating { .. } => "Gating curves".into(),
        }
    }

    pub fn overlays(&self) -> &[Overlay] {
        match self {
            Instrument::Trace { overlays, .. } | Instrument::Phase { overlays, .. } | Instrument::SweepCurve { overlays, .. } => overlays,
            _ => &[],
        }
    }

    /// Population ids this instrument reads (used to bind it to the live model).
    pub fn pops(&self) -> Vec<String> {
        let mut v: Vec<String> = match self {
            Instrument::Trace { traces, .. } => traces.iter().filter_map(|t| t.pop.clone()).collect(),
            Instrument::Raster { pops, .. } | Instrument::Rate { pops, .. } => pops.clone(),
            Instrument::Phase { x, y, .. } => [x.pop.clone(), y.pop.clone()].into_iter().flatten().collect(),
            Instrument::SpaceTime { pop, .. } | Instrument::Profile { pop, .. } | Instrument::Bifurcation { pop, .. } | Instrument::Gating { pop, .. } => vec![pop.clone()],
            Instrument::Histogram { pop, .. } => pop.iter().cloned().collect(),
            Instrument::Difference { a, b, .. } => [a.pop.clone(), b.pop.clone()].into_iter().flatten().collect(),
            Instrument::SweepCurve { pop, .. } => pop.iter().cloned().collect(),
        };
        v.dedup();
        v
    }

    /// A sensible instrument of `kind` for population `pop` whose component has states `states`.
    pub fn default_for(kind: &str, pop: &str, states: &[String], proj: Option<&str>) -> Option<Instrument> {
        let s0 = states.first().cloned().unwrap_or_else(|| "v".into());
        let s1 = states.get(1).cloned().unwrap_or_else(|| s0.clone());
        Some(match kind {
            "phase" => Instrument::Phase {
                title: None,
                x: TraceRef::pop(pop, &s0, 0),
                y: TraceRef::pop(pop, &s1, 0),
                nullclines: true,
                vector_field: true,
                fixed_points: true,
                overlays: vec![],
                x_range: None,
                y_range: None,
                seeds: vec![],
                hybrid: true,
            },
            "bifurcation" => Instrument::Bifurcation { title: None, pop: pop.into(), state: s0, window: None, param: None, range: None, y: Some(s1) },
            "sweep_curve" => Instrument::SweepCurve {
                title: None,
                overlays: vec![],
                pop: Some(pop.into()),
                name: None,
                values: None,
                range: None,
                measure: SweepMeasure::IsiRate,
                duration_ms: None,
                window_from_ms: None,
            },
            "histogram" => Instrument::Histogram { title: None, source: HistSource::Isi, pop: Some(pop.into()), proj: None, state: None, bins: 30, window: None },
            "rate" => Instrument::Rate { title: None, pops: vec![pop.into()], bin_ms: 10.0 },
            "trace" => Instrument::Trace { title: None, traces: vec![TraceSel { pop: Some(pop.into()), proj: None, state: s0, neurons: None }], overlays: vec![] },
            "difference" => Instrument::Difference { title: None, a: TraceRef::pop(pop, &s0, 0), b: TraceRef::pop(pop, &s0, 1), abs: false },
            "space_time" => Instrument::SpaceTime { title: None, pop: pop.into(), state: s0 },
            "profile" => Instrument::Profile { title: None, pop: pop.into(), state: s0, t_ms: vec![] },
            "gating" => Instrument::Gating { title: None, pop: pop.into(), x: None, x_range: None, tau: false },
            "weights" => Instrument::Trace { title: None, traces: vec![TraceSel { pop: None, proj: Some(proj?.into()), state: "w".into(), neurons: None }], overlays: vec![] },
            _ => return None,
        })
    }

    pub fn from_json(s: &str) -> Result<Instrument, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Instrument objects of L-lessonfmt's fixture `crates/bionet-lesson/tests/fixtures/book_ext.json` and its D-F11 list.
    #[test]
    fn lessonfmt_fixture_shapes() {
        let samples = [
            r#"{"kind": "raster", "pops": ["cell"]}"#,
            r#"{"kind": "sweep_curve", "overlays": [{"csv": "book/reference/out/fig4_10.csv", "x_col": "i", "y_col": "spikes", "label": "book", "figure": "4.10"}]}"#,
            r#"{"kind": "trace", "traces": [{"pop": "cell", "state": "v", "neurons": [0]}], "title": "V"}"#,
            r#"{"kind": "phase", "x": {"pop": "osc", "state": "x1", "neuron": 0}, "y": {"pop": "osc", "state": "x2", "neuron": 0}, "nullclines": true, "vector_field": true, "fixed_points": true}"#,
            r#"{"kind": "space_time", "pop": "axon", "state": "v"}"#,
            r#"{"kind": "profile", "pop": "axon", "state": "v", "t_ms": [2.5, 10]}"#,
            r#"{"kind": "histogram", "source": "isi", "pop": "cell", "bins": 40, "window": {"t_start_ms": 0, "t_end_ms": 1000}}"#,
            r#"{"kind": "histogram", "source": "trace_last", "proj": "inputs", "state": "w", "bins": 50}"#,
            r#"{"kind": "rate", "pops": ["e", "i"], "bin_ms": 5}"#,
            r#"{"kind": "difference", "a": {"pop": "fe", "state": "v", "neuron": 0}, "b": {"pop": "ee", "state": "v", "neuron": 0}, "abs": true}"#,
            r#"{"kind": "bifurcation", "pop": "osc", "state": "x1", "window": {"t_start_ms": 200, "t_end_ms": 400}}"#,
        ];
        for s in samples {
            let i = Instrument::from_json(s).unwrap_or_else(|e| panic!("{s}: {e}"));
            let back = serde_json::to_value(&i).unwrap();
            let orig: serde_json::Value = serde_json::from_str(s).unwrap();
            // every key of the original survives the round trip with the same value (numbers compared as f64)
            for (k, v) in orig.as_object().unwrap() {
                let b = &back[k];
                assert!(b == v || (v.as_f64().is_some() && v.as_f64() == b.as_f64()) || v.to_string().replace(".0", "") == b.to_string().replace(".0", ""), "{s}: key {k}: {v} vs {b}");
            }
        }
        assert!(Instrument::from_json(r#"{"kind": "nope"}"#).is_err());
    }

    #[test]
    fn titles_and_defaults() {
        let st = vec!["x1".to_string(), "x2".to_string()];
        for (k, _) in MENU {
            let i = Instrument::default_for(k, "osc", &st, Some("j1")).unwrap();
            assert!(!i.title().is_empty());
        }
        assert_eq!(Instrument::default_for("weights", "osc", &st, None), None);
        assert_eq!(Instrument::default_for("weights", "osc", &st, Some("j1")).unwrap().title(), "Weights");
        assert_eq!(Range { from: 0.0, to: 1.0, n: 3 }.values(), vec![0.0, 0.5, 1.0]);
    }

    #[test]
    fn every_menu_kind_has_help() {
        for k in MENU.iter().map(|(k, _)| *k).chain(["raster", "weights"]) {
            let (what, tip) = help(k);
            assert!(!what.is_empty() && !tip.is_empty(), "{k}");
            assert!(what.ends_with('.') && tip.ends_with('.'), "{k}");
            for bad in ["book", "D2", "nullcline:"] {
                assert!(!what.contains(bad), "{k}: {what}");
            }
        }
        assert_eq!(help("nope"), ("", ""));
    }

    #[test]
    fn weights_is_not_offered_in_the_add_menu() {
        assert!(!MENU.iter().any(|(k, _)| *k == "weights"));
        let w = Instrument::default_for("weights", "", &[], Some("inputs")).unwrap();
        assert_eq!(w.help_key(), "weights");
        assert_eq!(SweepMeasure::IsiRate.label(), "1 / mean gap between spikes (Hz)");
    }
}
