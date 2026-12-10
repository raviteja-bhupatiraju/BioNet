//! Book/tutorial extensions of the lesson format (lane L-lessonfmt, coordinator ruling D9).
//!
//! Every type here is reached only through optional schema-1 fields (`#[serde(default)]`), so old
//! lesson files parse and serialise unchanged. Specification: docs/plans/l-lessonfmt.md.
use crate::build::{ComponentMatch, PopMatch, Sign};
use crate::format::{Test, Window};
use serde::{Deserialize, Serialize};

pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}

/// Which engine a lesson's components need (D-F4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    /// Every component runs on the built-in engine (`REF_BUILTINS`); the lesson must pass on bionet-ref.
    #[default]
    Any,
    /// Needs generated or native-Julia components; checked by `bionet-book-check` on Julia.
    Julia,
}

impl Engine {
    pub fn is_any(&self) -> bool {
        *self == Engine::Any
    }
}

/// The BNSS-1 builtin component ids (bit-exact between bionet-ref and the Julia engine).
pub const BNSS1_BUILTINS: [&str; 4] = ["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp"];

/// Every component the built-in engine (bionet-ref) runs: the BNSS-1 builtins plus the redesign's parts (D8).
/// An `engine: any` lesson may use only these.
pub const REF_BUILTINS: [&str; 9] = [
    "bionet.lif",
    "bionet.poisson",
    "bionet.exp_cond",
    "bionet.exp_cond_stdp",
    "bionet.single_spike",
    "bionet.regular_input",
    "bionet.adaptive_lif",
    "bionet.exp_curr",
    "bionet.exp_curr_inh",
];

/// Citation of the book (Appendix-A item ids "N.M", figure ids "N.M" with an optional letter, pages).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookRef {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub figures: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<u32>,
}

/// Name of the projection pseudo-parameter that stands for `ProjSpec.weight`.
pub const WEIGHT: &str = "weight";

/// A projection parameter (`weight` = `ProjSpec.weight`, otherwise a synapse parameter).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjParamRef {
    pub proj: String,
    pub name: String,
}

/// A projection parameter the learner may change, with its range (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjParamControl {
    pub proj: String,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// A projection parameter value (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjParamSet {
    pub proj: String,
    pub name: String,
    pub value: f64,
}

/// A projection parameter value the learner is guided to set, with tolerance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjParamExpect {
    pub proj: String,
    pub name: String,
    pub value: f64,
    pub tol: f64,
}

/// A projection probe (A2): `Command::Probe{pop: proj, state, neurons: synapses}`, frame key "<proj>.<state>".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjProbeSpec {
    pub proj: String,
    pub state: String,
    pub synapses: Vec<u32>,
    /// Probe decimation (PF6), as `ProbeSpec::sample_every_ms`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_every_ms: Option<f64>,
}

/// A timed parameter change inside a run (D-F6). Applied after `round_ties_away(at_ms / dt)` steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolEvent {
    pub at_ms: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub name: String,
    pub value: f64,
}

impl ProtocolEvent {
    /// The pop or proj id (pop first), "" if neither.
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).unwrap_or("")
    }
}

/// Extended metrics (D-F8). Definitions: docs/plans/l-lessonfmt.md D-F8 and `xmetrics.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum XMetric {
    #[default]
    MeanRate,
    SpikeCount,
    IsiCv,
    FirstSpikeTime,
    IsiMean,
    SpikeTime,
    LastSpikeTime,
    ActiveFraction,
    TraceMax,
    TraceMin,
    TraceMean,
    TraceFirst,
    TraceLast,
    TraceAt,
    FracIn,
    CrossingTime,
    CrossingCount,
    CrossingPeriod,
    CrossingVelocity,
}

impl XMetric {
    pub fn name(self) -> &'static str {
        match self {
            XMetric::MeanRate => "mean_rate",
            XMetric::SpikeCount => "spike_count",
            XMetric::IsiCv => "isi_cv",
            XMetric::FirstSpikeTime => "first_spike_time",
            XMetric::IsiMean => "isi_mean",
            XMetric::SpikeTime => "spike_time",
            XMetric::LastSpikeTime => "last_spike_time",
            XMetric::ActiveFraction => "active_fraction",
            XMetric::TraceMax => "trace_max",
            XMetric::TraceMin => "trace_min",
            XMetric::TraceMean => "trace_mean",
            XMetric::TraceFirst => "trace_first",
            XMetric::TraceLast => "trace_last",
            XMetric::TraceAt => "trace_at",
            XMetric::FracIn => "frac_in",
            XMetric::CrossingTime => "crossing_time",
            XMetric::CrossingCount => "crossing_count",
            XMetric::CrossingPeriod => "crossing_period",
            XMetric::CrossingVelocity => "crossing_velocity",
        }
    }
    /// Spike metrics need a population and read spikes; the others read probed traces.
    pub fn is_spike(self) -> bool {
        matches!(
            self,
            XMetric::MeanRate
                | XMetric::SpikeCount
                | XMetric::IsiCv
                | XMetric::FirstSpikeTime
                | XMetric::IsiMean
                | XMetric::SpikeTime
                | XMetric::LastSpikeTime
                | XMetric::ActiveFraction
        )
    }
    /// Display unit; "" for dimensionless and for trace metrics (the probed state's unit applies).
    pub fn unit(self) -> &'static str {
        match self {
            XMetric::MeanRate => "Hz",
            XMetric::SpikeCount => "spikes",
            XMetric::FirstSpikeTime
            | XMetric::IsiMean
            | XMetric::SpikeTime
            | XMetric::LastSpikeTime
            | XMetric::CrossingTime
            | XMetric::CrossingPeriod => "ms",
            _ => "",
        }
    }
}

/// An extended measurement (D-F8). Exactly one of `pop`/`proj`/`pop_any`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XQuery {
    pub metric: XMetric,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    /// Role match (E3): the query is evaluated on every matching pop of the run (student-made ones included)
    /// and its condition passes if it passes for one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop_any: Option<ComponentMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    /// Neuron indices (pop) or synapse indices (proj); `None` = all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neurons: Option<Vec<u32>>,
    /// Probed state for trace metrics; `None` = "v" (pop) or "w" (proj).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Required except for `trace_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<Window>,
    /// `trace_at`: sample time (ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t_ms: Option<f64>,
    /// `spike_time`: 0-based spike index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    /// `crossing_*`: level crossed upward.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<f64>,
    /// `crossing_velocity`: distance between the two traces (any unit; the result is unit/ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<f64>,
    /// `frac_in`: closed ranges [lo, hi].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranges: Option<Vec<[f64; 2]>>,
}

impl XQuery {
    /// The pop or proj id (pop first), the matched component of a role match, "" if none.
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).or(self.pop_any.as_ref().map(|m| m.component.first())).unwrap_or("")
    }
    /// The query with its role match replaced by one concrete pop.
    pub fn on_pop(&self, pop: &str) -> XQuery {
        XQuery { pop: Some(pop.to_string()), pop_any: None, ..self.clone() }
    }
    /// The probed state a trace metric reads.
    pub fn state_or_default(&self) -> &str {
        match &self.state {
            Some(s) => s,
            None if self.proj.is_some() && self.pop.is_none() => "w",
            None => "v",
        }
    }
    pub fn describe(&self) -> String {
        let target = match &self.pop_any {
            Some(m) => format!("any {}", m.component),
            None => self.target().to_string(),
        };
        let who = match &self.neurons {
            None => target,
            Some(n) => format!("{target}{n:?}"),
        };
        let what = if self.metric.is_spike() {
            format!("{} of {}", self.metric.name(), who)
        } else {
            format!("{} of {}.{}", self.metric.name(), who, self.state_or_default())
        };
        match (self.window, self.t_ms) {
            (Some(w), _) => format!("{what} in [{}, {}) ms", w.t_start_ms, w.t_end_ms),
            (None, Some(t)) => format!("{what} at {t} ms"),
            (None, None) => what,
        }
    }
}

/// One probed trace: target, state and neuron (or synapse) index.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceRef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub state: String,
    pub neuron: u32,
}

impl TraceRef {
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).unwrap_or("")
    }
}

/// Several traces of one target and state; `neurons: None` = every probed one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

/// Statistic of a reference comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefStat {
    #[default]
    MaxAbs,
    Rms,
}

impl RefStat {
    pub fn is_default(&self) -> bool {
        *self == RefStat::MaxAbs
    }
}

/// Extended graded condition (D-F8; structure conditions E4). Every variant takes an optional `say`, the text
/// students read instead of the machine description (E6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum XCondition {
    Metric {
        query: XQuery,
        test: Test,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// num / den; undefined if either is undefined or den == 0.
    Ratio {
        num: XQuery,
        den: XQuery,
        test: Test,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// a - b.
    Difference {
        a: XQuery,
        b: XQuery,
        test: Test,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// Statistic of trace(t) - csv(t) over the CSV rows (trace linearly interpolated).
    Reference {
        trace: TraceRef,
        csv: String,
        t_col: String,
        y_col: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window: Option<Window>,
        #[serde(default, skip_serializing_if = "RefStat::is_default")]
        stat: RefStat,
        test: Test,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// Structure (E4): some projection from a `pre` pop to a `post` pop of the given sign. Measures the number of
    /// such projections; passes when it is at least 1.
    HasProj {
        pre: PopMatch,
        post: PopMatch,
        #[serde(default, skip_serializing_if = "Sign::is_any")]
        sign: Sign,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// Structure (E4): a chain of projections from a `from` pop to a `to` pop with at least `min_len` links
    /// (default 1) and no pop visited twice. Measures the longest such chain (0 = none).
    PathExists {
        from: PopMatch,
        to: PopMatch,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min_len: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// The circuit shows a behaviour (`crate::behaviour`) on any parts in the right roles. Measures 1 when it does,
    /// 0 when not; the report's error says what is missing, in the student's words.
    Behaviour {
        behaviour: crate::behaviour::Behaviour,
        /// The components that count as neurons; every other part is an input.
        neurons: crate::build::Components,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
    /// Structure (E4): the number of pops of a component (minus `exclude`).
    CountPops {
        component: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exclude: Vec<String>,
        test: Test,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        say: Option<String>,
    },
}

/// The implicit test of `has_proj`.
const AT_LEAST_ONE: Test = Test::Ge { value: 1.0 };

impl XCondition {
    pub fn test(&self) -> &Test {
        match self {
            XCondition::Metric { test, .. }
            | XCondition::Ratio { test, .. }
            | XCondition::Difference { test, .. }
            | XCondition::Reference { test, .. }
            | XCondition::CountPops { test, .. } => test,
            XCondition::HasProj { .. } | XCondition::PathExists { .. } | XCondition::Behaviour { .. } => &AT_LEAST_ONE,
        }
    }
    /// The effective test of a condition (`path_exists`: longest chain >= min_len).
    pub fn effective_test(&self) -> Test {
        match self {
            XCondition::PathExists { min_len, .. } => Test::Ge { value: min_len.unwrap_or(1).max(1) as f64 },
            c => c.test().clone(),
        }
    }
    /// The student-facing text, if the lesson gives one.
    pub fn say(&self) -> Option<&str> {
        match self {
            XCondition::Metric { say, .. }
            | XCondition::Ratio { say, .. }
            | XCondition::Difference { say, .. }
            | XCondition::Reference { say, .. }
            | XCondition::HasProj { say, .. }
            | XCondition::PathExists { say, .. }
            | XCondition::Behaviour { say, .. }
            | XCondition::CountPops { say, .. } => say.as_deref(),
        }
    }
    /// True for conditions on the network's structure alone (E4): graded from the topology, no run needed.
    pub fn is_structure(&self) -> bool {
        matches!(self, XCondition::HasProj { .. } | XCondition::PathExists { .. } | XCondition::CountPops { .. })
    }
    /// Every query the condition reads.
    pub fn queries(&self) -> Vec<&XQuery> {
        match self {
            XCondition::Metric { query, .. } => vec![query],
            XCondition::Ratio { num, den, .. } => vec![num, den],
            XCondition::Difference { a, b, .. } => vec![a, b],
            _ => vec![],
        }
    }
    /// The condition with every query passed through `f` (role-match expansion).
    pub fn map_queries(&self, f: impl Fn(&XQuery) -> XQuery) -> XCondition {
        let mut c = self.clone();
        match &mut c {
            XCondition::Metric { query, .. } => *query = f(query),
            XCondition::Ratio { num, den, .. } => {
                *num = f(num);
                *den = f(den);
            }
            XCondition::Difference { a, b, .. } => {
                *a = f(a);
                *b = f(b);
            }
            _ => {}
        }
        c
    }
    pub fn describe(&self) -> String {
        let body = match self {
            XCondition::Metric { query, .. } => query.describe(),
            XCondition::Ratio { num, den, .. } => format!("({}) / ({})", num.describe(), den.describe()),
            XCondition::Difference { a, b, .. } => format!("({}) - ({})", a.describe(), b.describe()),
            XCondition::Reference { trace, csv, y_col, stat, .. } => format!(
                "{} of {}.{}[{}] vs {csv}:{y_col}",
                match stat {
                    RefStat::MaxAbs => "max abs difference",
                    RefStat::Rms => "rms difference",
                },
                trace.target(),
                trace.state,
                trace.neuron
            ),
            XCondition::HasProj { pre, post, sign, .. } => {
                let s = match sign {
                    Sign::Exc => "excitatory ",
                    Sign::Inh => "inhibitory ",
                    Sign::Any => "",
                };
                format!("{s}projections {} -> {}", pre.describe(), post.describe())
            }
            XCondition::PathExists { from, to, .. } => format!("longest path {} -> {}", from.describe(), to.describe()),
            XCondition::Behaviour { behaviour, neurons, .. } => format!("behaviour {} of any {neurons}", behaviour.name()),
            XCondition::CountPops { component, exclude, .. } if exclude.is_empty() => format!("number of {component} pops"),
            XCondition::CountPops { component, exclude, .. } => format!("number of {component} pops except {}", exclude.join(", ")),
        };
        format!("{body} {}", self.effective_test().describe())
    }
}

/// Inclusive linear grid: from + (to - from) * i / (n - 1), i in 0..n.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepRange {
    pub from: f64,
    pub to: f64,
    pub n: u32,
}

/// Global (network-level) sweep targets.
pub const SWEEP_GLOBALS: [&str; 2] = ["dt_ms", "seed"];
/// Maximum number of sweep points.
pub const MAX_SWEEP_POINTS: usize = 200;

/// What a sweep varies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepTarget<'a> {
    Pop(&'a str),
    Proj(&'a str),
    Global,
}

/// An in-lesson parameter sweep (D-F10).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sweep {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compare_voltage: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<SweepRange>,
    /// Evaluated on every point's run.
    pub y: XQuery,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<CurveCondition>,
}

impl Sweep {
    pub fn target(&self) -> SweepTarget<'_> {
        match (&self.pop, &self.proj) {
            (Some(p), None) => SweepTarget::Pop(p),
            (None, Some(p)) => SweepTarget::Proj(p),
            _ => SweepTarget::Global,
        }
    }
    /// The swept values in point order (`range` wins if both are given; validation forbids that).
    pub fn points(&self) -> Vec<f64> {
        match self.range {
            Some(r) if r.n >= 2 => {
                let n = r.n as usize;
                (0..n).map(|i| if i + 1 == n { r.to } else { r.from + (r.to - r.from) * i as f64 / (n - 1) as f64 }).collect()
            }
            Some(r) if r.n == 1 => vec![r.from],
            Some(_) => vec![],
            None => self.values.clone(),
        }
    }
    pub fn describe(&self) -> String {
        let who = match self.target() {
            SweepTarget::Pop(p) | SweepTarget::Proj(p) => format!("{p}.{}", self.name),
            SweepTarget::Global => self.name.clone(),
        };
        format!("{} vs {who}", self.y.describe())
    }
}

/// Direction of a monotonicity check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Increasing,
    Decreasing,
}

/// A condition on a sweep curve (D-F10). Points with undefined y are skipped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum CurveCondition {
    /// First x where y >= level, linearly interpolated (x0 if the first point reaches it).
    CrossingX { level: f64, test: Test },
    /// x of the first point with y > level, no interpolation (L-harness `first_above`).
    FirstAbove { level: f64, test: Test },
    /// y at the grid point x.
    YAt { x: f64, test: Test },
    YMax { test: Test },
    YMin { test: Test },
    XAtMax { test: Test },
    /// Least-squares slope over points with x in [x_from, x_to].
    Slope { x_from: f64, x_to: f64, test: Test },
    /// Number of monotonicity violations.
    Monotonic { direction: Direction, test: Test },
    /// Max |y(x) - y_exp| (relative: / |y_exp|, points with y_exp = 0 skipped) over grid points x.
    MaxDev {
        expect: Vec<[f64; 2]>,
        #[serde(default, skip_serializing_if = "is_false")]
        relative: bool,
        test: Test,
    },
    /// As `max_dev`, with the CSV curve linearly interpolated at each grid x inside its span.
    ReferenceCurve {
        csv: String,
        x_col: String,
        y_col: String,
        #[serde(default, skip_serializing_if = "is_false")]
        relative: bool,
        test: Test,
    },
}

impl CurveCondition {
    pub fn test(&self) -> &Test {
        match self {
            CurveCondition::CrossingX { test, .. }
            | CurveCondition::FirstAbove { test, .. }
            | CurveCondition::YAt { test, .. }
            | CurveCondition::YMax { test }
            | CurveCondition::YMin { test }
            | CurveCondition::XAtMax { test }
            | CurveCondition::Slope { test, .. }
            | CurveCondition::Monotonic { test, .. }
            | CurveCondition::MaxDev { test, .. }
            | CurveCondition::ReferenceCurve { test, .. } => test,
        }
    }
    pub fn describe(&self) -> String {
        let m = match self {
            CurveCondition::CrossingX { level, .. } => format!("x where the curve first reaches {level}"),
            CurveCondition::FirstAbove { level, .. } => format!("first x where the curve exceeds {level}"),
            CurveCondition::YAt { x, .. } => format!("curve at x = {x}"),
            CurveCondition::YMax { .. } => "curve maximum".to_string(),
            CurveCondition::YMin { .. } => "curve minimum".to_string(),
            CurveCondition::XAtMax { .. } => "x of the curve maximum".to_string(),
            CurveCondition::Slope { x_from, x_to, .. } => format!("slope over x in [{x_from}, {x_to}]"),
            CurveCondition::Monotonic { direction, .. } => format!(
                "violations of {} order",
                match direction {
                    Direction::Increasing => "increasing",
                    Direction::Decreasing => "decreasing",
                }
            ),
            CurveCondition::MaxDev { relative, .. } => {
                format!("max {} deviation from the expected points", if *relative { "relative" } else { "absolute" })
            }
            CurveCondition::ReferenceCurve { csv, y_col, relative, .. } => {
                format!("max {} deviation from {csv}:{y_col}", if *relative { "relative" } else { "absolute" })
            }
        };
        format!("{m} {}", self.test().describe())
    }
}

/// A figure overlay: a reference series drawn on a live plot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
    pub csv: String,
    pub x_col: String,
    pub y_col: String,
    pub label: String,
    /// Book figure id, e.g. "4.11".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<String>,
}

/// Data source of a histogram instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistSource {
    /// Inter-spike intervals of a population.
    Isi,
    /// Last sample in the window of every probed trace (e.g. the weight distribution).
    TraceLast,
}

/// Quantity a self-contained `sweep_curve` plots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SweepMeasure {
    /// 1000 / mean ISI in Hz (the book's f-I definition).
    #[default]
    IsiRate,
    /// Spikes per neuron and second.
    Rate,
    /// Spike count in the window.
    Count,
}

fn is_default_measure(m: &SweepMeasure) -> bool {
    *m == SweepMeasure::IsiRate
}
fn is_true(b: &bool) -> bool {
    *b
}
fn yes() -> bool {
    true
}

/// Maximum number of extra phase-plane seeds.
pub const MAX_PHASE_SEEDS: usize = 16;

/// An instrument or plot a step shows (D-F11); kinds map to L-instruments panels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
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
        /// Fixed plane range of x as `[lo, hi]` (default: automatic).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        /// Fixed plane range of y as `[lo, hi]` (default: automatic).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_range: Option<[f64; 2]>,
        /// Extra trajectory starts `[x, y]` (L385: at most `MAX_PHASE_SEEDS`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        seeds: Vec<[f64; 2]>,
        /// Apply the component's `when` event rules to trajectories (default true).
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
    /// Without `pop`/`name` the curve comes from the step's sweep; with them it is self-contained
    /// (a live sweep of one population parameter, LI3).
    SweepCurve {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        overlays: Vec<Overlay>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pop: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Explicit parameter values (exactly one of `values`/`range` with `pop`/`name`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        values: Option<Vec<f64>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        range: Option<SweepRange>,
        #[serde(default, skip_serializing_if = "is_default_measure")]
        measure: SweepMeasure,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration_ms: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window_from_ms: Option<f64>,
    },
    /// Without `param`/`range` the diagram is simulated from the step's sweep; with them it is an
    /// IR scan of fixed points and the attractor envelope (LI3).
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
        range: Option<SweepRange>,
        /// Second state of the plane for the IR scan (default: the second state of the component).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y: Option<String>,
    },
    /// Steady states and (with `tau`) time constants of the gating-like states of a population's component.
    Gating {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        pop: String,
        /// Abscissa state (default: the first state).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_range: Option<[f64; 2]>,
        #[serde(default, skip_serializing_if = "is_false")]
        tau: bool,
    },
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
    pub fn overlays(&self) -> &[Overlay] {
        match self {
            Instrument::Trace { overlays, .. } | Instrument::Phase { overlays, .. } | Instrument::SweepCurve { overlays, .. } => overlays,
            _ => &[],
        }
    }
}

/// A reference to one equation of a component (D-F12): exactly one of `ode`/`event`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquationRef {
    pub component: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ode: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

/// What an `EquationRef` points at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EquationTarget<'a> {
    Ode(&'a bionet_core::ir::Ode),
    Event(&'a bionet_core::ir::EventRule),
}

impl EquationRef {
    /// The referenced ODE or event rule; render it with `bionet_dsl::render::{ode_latex, event_latex}`.
    pub fn resolve<'a>(&self, comps: &'a [bionet_core::ir::ComponentIr]) -> Option<EquationTarget<'a>> {
        let c = comps.iter().find(|c| c.id == self.component)?;
        match (self.ode, self.event) {
            (Some(i), None) => c.odes.get(i as usize).map(EquationTarget::Ode),
            (None, Some(i)) => c.events.get(i as usize).map(EquationTarget::Event),
            _ => None,
        }
    }
}

/// Extensions a lesson uses (D-F3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Feature {
    EngineJulia,
    StepDt,
    ProjParams,
    ProjProbes,
    Protocol,
    ExtraConditions,
    Sweep,
    Instruments,
    Equations,
    Book,
}

impl Feature {
    pub const ALL: [Feature; 10] = [
        Feature::EngineJulia,
        Feature::StepDt,
        Feature::ProjParams,
        Feature::ProjProbes,
        Feature::Protocol,
        Feature::ExtraConditions,
        Feature::Sweep,
        Feature::Instruments,
        Feature::Equations,
        Feature::Book,
    ];
    /// True if a runner that ignores the feature would run or grade the lesson wrongly.
    pub fn is_semantic(self) -> bool {
        !matches!(self, Feature::Instruments | Feature::Equations | Feature::Book)
    }
    pub fn name(self) -> &'static str {
        match self {
            Feature::EngineJulia => "engine_julia",
            Feature::StepDt => "step_dt",
            Feature::ProjParams => "proj_params",
            Feature::ProjProbes => "proj_probes",
            Feature::Protocol => "protocol",
            Feature::ExtraConditions => "extra_conditions",
            Feature::Sweep => "sweep",
            Feature::Instruments => "instruments",
            Feature::Equations => "equations",
            Feature::Book => "book",
        }
    }
}
