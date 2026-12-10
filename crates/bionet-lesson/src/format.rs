//! Lesson file format. JSON, serde. Unknown fields are rejected so typos fail loudly.
//! Book/tutorial extensions (optional fields, schema 1): `crate::ext`, docs/plans/l-lessonfmt.md.
use crate::build::*;
use crate::ext::*;
use bionet_proto::{Command, NetworkSpec};
use serde::{Deserialize, Serialize};

/// Bump on any breaking change to the types in this module.
pub const LESSON_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub schema: u32,
    pub id: String,
    pub title: String,
    pub version: String,
    pub summary: String,
    /// The misconception this lesson exists to attack (teaching principle: every lesson names one).
    pub misconception: Misconception,
    pub learning_goals: Vec<String>,
    /// Component ids (ComponentIr.id) the lesson needs loaded.
    pub components: Vec<String>,
    /// Real primary sources. Unverified details are marked "(verify)".
    pub references: Vec<String>,
    /// Base network. Every run starts from this, then applies the step's `setup`, then learner changes.
    pub network: NetworkSpec,
    pub record: RecordSpec,
    pub steps: Vec<Step>,
    /// Short bullet points shown in the end-of-lesson recap. Empty = the app shows `learning_goals`.
    #[serde(default)]
    pub recap: Vec<String>,
    /// The one sentence the end card shows after "Remember:", in the student's words. None = the first sentence of
    /// `misconception.correct_view` (which is written for the teacher).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remember: Option<String>,
    /// Multiple-choice quick check shown after the lesson. Ungraded.
    #[serde(default)]
    pub quiz: Vec<QuizQuestion>,
    /// Canvas positions (world units, body centre) by population id. Missing pops: the app runs Tidy.
    #[serde(default)]
    pub layout: std::collections::BTreeMap<String, [f64; 2]>,
    /// Which engine the components need (D-F4). Default `any` (BNSS-1 builtins only).
    #[serde(default, skip_serializing_if = "Engine::is_any")]
    pub engine: Engine,
    /// Book citation (D-F13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookRef>,
    /// Instruments shown in every step that declares none of its own (D-F11).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instruments: Vec<Instrument>,
    /// Student-facing names of pops (`"<pop>"`) and parameters (`"<pop or proj>.<param>"`), E6. Display only.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub labels: std::collections::BTreeMap<String, Label>,
    /// The complete network "Show the answer" loads on a free-build step (E2): every lesson pop and projection
    /// under its lesson id, plus the parts a student would add. Reference playthroughs run it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution_network: Option<NetworkSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Misconception {
    /// The wrong belief, phrased the way a learner would hold it.
    pub statement: String,
    /// Why a reasonable person believes it.
    pub why_plausible: String,
    /// What is actually true, with the model's honesty caveats.
    pub correct_view: String,
    /// Which steps produce the evidence that contradicts it (step ids in prose).
    pub how_attacked: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordSpec {
    /// Default run length for every run step, in ms.
    pub duration_ms: f64,
    /// State probes the runner must record for every run (sent as `Command::Probe`).
    pub probes: Vec<ProbeSpec>,
    /// Projection probes (A2, D-F7), recorded for every run like `probes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_probes: Vec<ProjProbeSpec>,
    /// Lesson default for probe decimation (PF6): keep one probe sample every this many ms
    /// (k = round(sample_every_ms / dt) steps, at least 1) for every probe without its own value
    /// and every step without its own value. `None` = every step. See `crate::sampling`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_every_ms: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbeSpec {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
    /// Probe decimation (PF6): keep one sample every this many ms; wins over the step's and the
    /// lesson's value. `None` = inherit. See `crate::sampling`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_every_ms: Option<f64>,
}

/// A parameter of a population, by population id and parameter name (ParamDecl.name).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamRef {
    pub pop: String,
    pub name: String,
}

/// A parameter the learner may change in this step, with the allowed range (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamControl {
    pub pop: String,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// A parameter value (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamSet {
    pub pop: String,
    pub name: String,
    pub value: f64,
}

/// A parameter value the learner is guided to set, with tolerance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamExpect {
    pub pop: String,
    pub name: String,
    pub value: f64,
    pub tol: f64,
}

/// What the learner sees and may change during a step. Params not listed are hidden and frozen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Controls {
    #[serde(default)]
    pub visible: Vec<ParamRef>,
    /// Must be a subset of `visible`.
    #[serde(default)]
    pub changeable: Vec<ParamControl>,
    /// Projection parameters shown in this step (D-F5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_visible: Vec<ProjParamRef>,
    /// Projection parameters the learner may change; must be a subset of `proj_visible`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_changeable: Vec<ProjParamControl>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub controls: Controls,
    /// Parameter values applied on entering the step (not cumulative across steps).
    #[serde(default)]
    pub setup: Vec<ParamSet>,
    /// Run length for this step; `None` = `record.duration_ms`.
    #[serde(default)]
    pub run_ms: Option<f64>,
    pub body: StepBody,
    /// UI tasks the app checks live (pan, zoom, run, probe, ...). Ungraded by `check`.
    #[serde(default)]
    pub tasks: Vec<UiTask>,
    /// Reference solution: values for this step's changeable params that pass it. Manipulation and
    /// challenge steps only. Used by "Show me the answer" and by playthrough tests.
    #[serde(default)]
    pub solution: Vec<ParamSet>,
    /// Scripted demo for "Watch demo", cues in non-decreasing wall-clock time.
    #[serde(default)]
    pub demo: Vec<DemoCue>,
    /// Time step for this step's runs; `None` = `network.dt_ms` (D-F14).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_ms: Option<f64>,
    /// Projection parameter values applied on entering the step, after `setup` (D-F5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_setup: Vec<ProjParamSet>,
    /// Guided projection values of a manipulation step (D-F5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expect_proj: Vec<ProjParamExpect>,
    /// Reference solution for projection knobs (manipulation and challenge steps).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_solution: Vec<ProjParamSet>,
    /// Timed parameter changes inside each run of the step (D-F6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocol: Vec<ProtocolEvent>,
    /// Extra graded conditions (manipulation, challenge, checkpoint), after the body's (D-F8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_conditions: Vec<XCondition>,
    /// Extra observed metrics of a prediction step (D-F8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_observe: Vec<XQuery>,
    /// Parameter sweep: one run per point, graded by curve conditions (D-F10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep: Option<Sweep>,
    /// Instruments for this step; empty = `Lesson.instruments` (D-F11).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instruments: Vec<Instrument>,
    /// Equations shown with the step (D-F12).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equations: Vec<EquationRef>,
    /// Book citation of the step (D-F13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookRef>,
    /// Probe decimation for this step's runs (PF6): keep one sample every this many ms for every
    /// probe without its own `sample_every_ms`; wins over `record.sample_every_ms`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_every_ms: Option<f64>,
    /// Lesson elements the student creates in this step (E1); they stay for the rest of the lesson.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub build: Vec<BuildSlot>,
    /// The student builds freely with the allowed parts (E2); lesson pops are pinned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_build: Option<FreeBuild>,
    /// Collapsed "Under the hood" text (markdown), E6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under_the_hood: Option<String>,
    /// Grade the step on the live simulation too (spike conditions only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<LiveCheck>,
    /// A pick from a short list on this step (a reflection): the picked option's checks join the graded
    /// conditions of a later step (the Open project's behaviour menu).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose: Option<Choose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer: Option<TransferQuestion>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferQuestion {
    /// Samples are (time in ms, voltage in mV).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voltage_pair: Option<[VoltageRecording; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoltageRecording {
    pub label: String,
    pub samples: Vec<(f64, f32)>,
}

/// What the student picks on a step, and what each pick makes a later step check.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choose {
    pub prompt: String,
    /// Id of the later run step the picked option's checks are added to.
    pub for_step: String,
    pub options: Vec<ChooseOption>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChooseOption {
    pub label: String,
    /// Added to `for_step`'s extra conditions when this option is picked. None = the teacher checks it from the
    /// written answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<XCondition>,
    /// The example circuit "Complete the circuit" builds for this pick, laid out by `layout`. None = the lesson's
    /// solution network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution: Option<NetworkSpec>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub layout: std::collections::BTreeMap<String, [f64; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub why: String,
    /// One line per option, aligned with `options`; the right option's entry is "". Shown after that wrong pick.
    /// Empty = the generic feedback (backlog 3; `crate::option_why`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_why: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UiTask {
    /// Pan the canvas at least once.
    Pan,
    /// Zoom until view zoom >= min_zoom (2.0 = single neurons drawn as circles).
    ZoomIn { min_zoom: f64 },
    /// The population is selected.
    SelectPop { pop: String },
    /// Simulated time advanced by at least min_ms while running (any number of runs).
    Run { min_ms: f64 },
    /// Pause pressed after running.
    Pause,
    /// Step pressed.
    Step,
    /// Speed slider changed.
    ChangeSpeed,
    /// A neuron of the population is probed (clicked).
    Probe { pop: String },
    /// A probed neuron of the population has at least min_samples voltage samples.
    SeeTrace { pop: String, min_samples: u32 },
}

impl UiTask {
    /// Beginner-facing instruction text of the task.
    pub fn describe(&self) -> String {
        match self {
            UiTask::Pan => "Move around: drag the empty background with the right mouse button".to_string(),
            UiTask::ZoomIn { .. } => "Zoom in close: scroll the mouse wheel until you see little circles".to_string(),
            UiTask::SelectPop { pop } => format!("Click the group \u{201c}{pop}\u{201d} to select it"),
            UiTask::Run { min_ms } => format!("Press \u{25b6} Run (or Space) and let time run for {min_ms} ms"),
            UiTask::Pause => "Press \u{23f8} Pause (or Space again)".to_string(),
            UiTask::Step => "Press Step (or the . key) to move one tiny time step".to_string(),
            UiTask::ChangeSpeed => "Drag the speed slider to make time faster or slower".to_string(),
            UiTask::Probe { pop } => format!("Zoom in on \u{201c}{pop}\u{201d} and click one neuron to listen to it"),
            UiTask::SeeTrace { .. } => "Run until that neuron\u{2019}s voltage line shows up in the plot".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemoCue {
    pub at_ms: f64,
    pub action: DemoAction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum DemoAction {
    /// Caption bubble.
    Say { text: String },
    /// Screen points.
    Pan { dx: f64, dy: f64 },
    /// About the canvas centre.
    Zoom { factor: f64 },
    /// Fit selection (or all).
    Fit,
    Select { pop: String },
    /// Focus and probe that neuron.
    Probe { pop: String, neuron: u32 },
    Run,
    Pause,
    Step,
    /// The transport speed slider, 0..=1.
    Speed { slider: f64 },
    SetParam { pop: String, name: String, value: f64 },
    /// The step's "Run the experiment" button.
    RunExperiment,
    /// 2.5 s pulse around the population.
    Highlight { pop: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum StepBody {
    /// Explanation text. Plain text; blank line = paragraph break.
    Narrative { text: String },
    /// Predict before observing. `observe` lists metrics the UI shows after the run; `explanation`
    /// is shown after the learner has seen the observation. Never blocks lesson completion.
    Prediction {
        prompt: String,
        answer: Answer,
        #[serde(default)]
        observe: Vec<MetricQuery>,
        explanation: String,
        /// Choice answers only: one line per option, aligned with `answer.options`; the right option's entry is "".
        /// Shown after that wrong pick ("Not quite. {why}"). Empty = the generic feedback (backlog 3).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        option_why: Vec<String>,
    },
    /// Guided manipulation: the learner sets the given parameters, runs, and the conditions must hold.
    Manipulation {
        instruction: String,
        expect_params: Vec<ParamExpect>,
        #[serde(default)]
        conditions: Vec<Condition>,
        explanation: String,
    },
    /// Open challenge with a measurable goal; the learner chooses parameter values.
    Challenge {
        goal: String,
        conditions: Vec<Condition>,
        #[serde(default)]
        hints: Vec<String>,
        explanation: String,
    },
    /// Fixed-parameter run whose recorded results must satisfy every condition.
    Checkpoint {
        conditions: Vec<Condition>,
        on_fail: String,
        explanation: String,
        /// One line on the card before the run: what this run shows, in the lesson's story (DN13). None = a generic
        /// "watch the Scope" line.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        watch: Option<String>,
    },
    /// Free-text reflection; ungraded, model answer shown after submission.
    Reflection { prompt: String, model_answer: String },
}

impl StepBody {
    pub fn kind(&self) -> &'static str {
        match self {
            StepBody::Narrative { .. } => "narrative",
            StepBody::Prediction { .. } => "prediction",
            StepBody::Manipulation { .. } => "manipulation",
            StepBody::Challenge { .. } => "challenge",
            StepBody::Checkpoint { .. } => "checkpoint",
            StepBody::Reflection { .. } => "reflection",
        }
    }
    /// True for steps whose grading needs a simulation run.
    pub fn needs_run(&self) -> bool {
        matches!(self, StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    /// Correct if |given - value| <= tol. `unit` is the display unit of `value` (e.g. "mV", "pA").
    Numeric { value: f64, tol: f64, unit: String },
    /// Correct if given index == correct (0-based).
    Choice { options: Vec<String>, correct: usize },
}

/// The minimal metrics vocabulary. Units: mean_rate Hz, spike_count spikes, isi_cv dimensionless,
/// first_spike_time ms (absolute simulation time), v_max mV (or the probed state's unit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    MeanRate,
    SpikeCount,
    IsiCv,
    FirstSpikeTime,
    VMax,
}

impl Metric {
    pub fn name(self) -> &'static str {
        match self {
            Metric::MeanRate => "mean_rate",
            Metric::SpikeCount => "spike_count",
            Metric::IsiCv => "isi_cv",
            Metric::FirstSpikeTime => "first_spike_time",
            Metric::VMax => "v_max",
        }
    }
    pub fn unit(self) -> &'static str {
        match self {
            Metric::MeanRate => "Hz",
            Metric::SpikeCount => "spikes",
            Metric::IsiCv => "",
            Metric::FirstSpikeTime => "ms",
            Metric::VMax => "mV",
        }
    }
}

/// Half-open time window [t_start_ms, t_end_ms) in absolute simulation time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub t_start_ms: f64,
    pub t_end_ms: f64,
}

impl Window {
    pub fn contains(&self, t: f64) -> bool {
        t >= self.t_start_ms && t < self.t_end_ms
    }
    pub fn duration_ms(&self) -> f64 {
        self.t_end_ms - self.t_start_ms
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricQuery {
    pub metric: Metric,
    pub pop: String,
    /// `None` = every neuron of the population (v_max: every probed neuron of the population).
    #[serde(default)]
    pub neurons: Option<Vec<u32>>,
    pub window: Window,
    /// Probed state for v_max; `None` = "v". Ignored by spike metrics.
    #[serde(default)]
    pub state: Option<String>,
}

impl MetricQuery {
    pub fn describe(&self) -> String {
        let who = match &self.neurons {
            None => self.pop.clone(),
            Some(n) => format!("{}{:?}", self.pop, n),
        };
        format!("{} of {} in [{}, {}) ms", self.metric.name(), who, self.window.t_start_ms, self.window.t_end_ms)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Test {
    Approx { value: f64, tol: f64 },
    Lt { value: f64 },
    Le { value: f64 },
    Gt { value: f64 },
    Ge { value: f64 },
    /// lo <= x <= hi
    Between { lo: f64, hi: f64 },
    /// Passes only if the metric is undefined (e.g. first_spike_time when no spike occurred).
    Undefined,
}

impl Test {
    /// Every test except `Undefined` fails on an undefined metric.
    pub fn eval(&self, x: Option<f64>) -> bool {
        match (self, x) {
            (Test::Undefined, x) => x.is_none(),
            (_, None) => false,
            (Test::Approx { value, tol }, Some(x)) => (x - value).abs() <= *tol,
            (Test::Lt { value }, Some(x)) => x < *value,
            (Test::Le { value }, Some(x)) => x <= *value,
            (Test::Gt { value }, Some(x)) => x > *value,
            (Test::Ge { value }, Some(x)) => x >= *value,
            (Test::Between { lo, hi }, Some(x)) => x >= *lo && x <= *hi,
        }
    }
    pub fn describe(&self) -> String {
        match self {
            Test::Approx { value, tol } => format!("= {value} +/- {tol}"),
            Test::Lt { value } => format!("< {value}"),
            Test::Le { value } => format!("<= {value}"),
            Test::Gt { value } => format!("> {value}"),
            Test::Ge { value } => format!(">= {value}"),
            Test::Between { lo, hi } => format!("in [{lo}, {hi}]"),
            Test::Undefined => "undefined".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub query: MetricQuery,
    pub test: Test,
    /// What the student reads instead of the machine description (E6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub say: Option<String>,
    /// What to try when this goal is not met, shown after a failed run instead of the general "Not yet" (F19).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

/// Errors from `Lesson::from_json`.
#[derive(Debug)]
pub enum LessonLoadError {
    Json(serde_json::Error),
    Invalid(Vec<crate::validate::LessonError>),
}

impl std::fmt::Display for LessonLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LessonLoadError::Json(e) => write!(f, "lesson JSON: {e}"),
            LessonLoadError::Invalid(errs) => {
                writeln!(f, "lesson invalid ({} errors):", errs.len())?;
                for e in errs {
                    writeln!(f, "  {e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LessonLoadError {}

impl Lesson {
    /// Parse and validate (structural rules only; see `validate_with_components` for IR checks).
    pub fn from_json(text: &str) -> Result<Lesson, LessonLoadError> {
        let lesson: Lesson = serde_json::from_str(text).map_err(LessonLoadError::Json)?;
        let errs = crate::validate::validate(&lesson);
        if errs.is_empty() {
            Ok(lesson)
        } else {
            Err(LessonLoadError::Invalid(errs))
        }
    }

    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|s| s.id == id)
    }

    /// The lesson as graded after option `pick` (None = no pick yet) of step `step`'s `choose`: the target step
    /// checks its own conditions plus that option's checks (and no other option's).
    pub fn with_choice(&self, step: usize, pick: Option<usize>) -> Lesson {
        let mut l = self.clone();
        let Some(c) = self.steps.get(step).and_then(|s| s.choose.as_ref()) else { return l };
        let Some(target) = l.steps.iter_mut().find(|s| s.id == c.for_step) else { return l };
        target.extra_conditions.retain(|x| !c.options.iter().any(|o| o.checks.contains(x)));
        if let Some(o) = pick.and_then(|k| c.options.get(k)) {
            target.extra_conditions.extend(o.checks.iter().cloned());
        }
        l
    }

    /// Run length of a step in ms: `run_ms`, else a live step's window, else `record.duration_ms`.
    pub fn run_ms(&self, step: &Step) -> f64 {
        step.run_ms.or(step.live.as_ref().map(|l| l.window_ms)).unwrap_or(self.record.duration_ms)
    }

    /// Time step of a run of `step`: `step.dt_ms`, else `network.dt_ms`.
    pub fn dt_ms(&self, step: &Step) -> f64 {
        step.dt_ms.unwrap_or(self.network.dt_ms)
    }

    /// Number of engine steps for a run of `step`: round(run_ms / dt_ms) with the step's dt; 0 if
    /// that is not a positive finite number.
    pub fn run_steps(&self, step: &Step) -> u64 {
        steps_for(self.run_ms(step), self.dt_ms(step))
    }
}

/// round(run_ms / dt_ms) (ties away from zero), 0 if not a positive finite number.
pub(crate) fn steps_for(run_ms: f64, dt_ms: f64) -> u64 {
    let n = (run_ms / dt_ms).round();
    if n.is_finite() && n > 0.0 {
        n as u64
    } else {
        0
    }
}

impl Lesson {
    /// Every probe a run records: `record.probes`, then the projection probes as `ProbeSpec`s
    /// whose `pop` is the projection id and `neurons` the synapse indices (D-F7). Pass this to
    /// `SimResults::from_frames`.
    pub fn probe_specs(&self) -> Vec<ProbeSpec> {
        let mut v = self.record.probes.clone();
        v.extend(
            self.record.proj_probes.iter().map(|p| ProbeSpec {
                pop: p.proj.clone(),
                state: p.state.clone(),
                neurons: p.synapses.clone(),
                sample_every_ms: p.sample_every_ms,
            }),
        );
        v
    }

    /// The `Command::Probe` messages a runner sends after `Build`, in `probe_specs()` order
    /// (`record.probes`, then projection probes).
    pub fn probe_commands(&self) -> Vec<Command> {
        self.probe_specs()
            .into_iter()
            .map(|p| Command::Probe { pop: p.pop, state: p.state, neurons: p.neurons })
            .collect()
    }

    /// The network to build for a run of `step`: base network, then `step.setup`, then `overrides`
    /// (the learner's changes; the runner must already have clamped them to the step's controls).
    /// A parameter already present in a PopSpec is replaced in place, otherwise appended.
    /// Equals `network_for_run(step, overrides, &[])` (also applies `dt_ms` and `proj_setup`).
    pub fn network_for_step(&self, step: &Step, overrides: &[ParamSet]) -> NetworkSpec {
        self.network_for_run(step, overrides, &[])
    }

    /// Every (pop, name, value) of a network, flattened; what a runner records in `SimResults.params`.
    pub fn flatten_params(net: &NetworkSpec) -> Vec<ParamSet> {
        net.pops
            .iter()
            .flat_map(|p| p.params.iter().map(move |(n, v)| ParamSet { pop: p.id.clone(), name: n.clone(), value: *v }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        assert!(Test::Approx { value: -55.0, tol: 0.1 }.eval(Some(-55.05)));
        assert!(!Test::Approx { value: -55.0, tol: 0.1 }.eval(Some(-55.2)));
        assert!(Test::Lt { value: 1.0 }.eval(Some(0.5)));
        assert!(!Test::Lt { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Le { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Gt { value: 1.0 }.eval(Some(1.5)));
        assert!(Test::Ge { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Between { lo: -51.0, hi: -49.5 }.eval(Some(-50.0)));
        assert!(!Test::Between { lo: -51.0, hi: -49.5 }.eval(Some(-49.4)));
        assert!(Test::Undefined.eval(None));
        assert!(!Test::Undefined.eval(Some(0.0)));
        assert!(!Test::Ge { value: 0.0 }.eval(None));
    }

    #[test]
    fn json_shapes() {
        let t: Test = serde_json::from_str(r#"{"op":"approx","value":-55.0,"tol":0.1}"#).unwrap();
        assert_eq!(t, Test::Approx { value: -55.0, tol: 0.1 });
        let t: Test = serde_json::from_str(r#"{"op":"undefined"}"#).unwrap();
        assert_eq!(t, Test::Undefined);
        let m: Metric = serde_json::from_str(r#""v_max""#).unwrap();
        assert_eq!(m, Metric::VMax);
        let m: Metric = serde_json::from_str(r#""first_spike_time""#).unwrap();
        assert_eq!(m, Metric::FirstSpikeTime);
        let b: StepBody = serde_json::from_str(r#"{"type":"narrative","text":"hi"}"#).unwrap();
        assert_eq!(b, StepBody::Narrative { text: "hi".into() });
        let a: Answer = serde_json::from_str(r#"{"kind":"choice","options":["a","b"],"correct":1}"#).unwrap();
        assert_eq!(a, Answer::Choice { options: vec!["a".into(), "b".into()], correct: 1 });
    }

    #[test]
    fn unknown_fields_rejected() {
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"narrative","text":"hi","txet":"x"}"#).is_err());
        assert!(serde_json::from_str::<Test>(r#"{"op":"approx","value":1.0,"tol":0.1,"extra":2}"#).is_err());
        assert!(serde_json::from_str::<ParamSet>(r#"{"pop":"a","name":"i_e","value":1.0,"unit":"pA"}"#).is_err());
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"lecture","text":"hi"}"#).is_err());
    }

    #[test]
    fn new_fields_default() {
        let l = Lesson::from_json(include_str!("../../../lessons/01_lif/lesson.json")).unwrap();
        assert!(l.steps.iter().all(|s| s.tasks.is_empty() && s.demo.is_empty()));
        assert!(l.recap.is_empty() && l.quiz.is_empty() && l.layout.is_empty());
    }

    /// Backlog 3: `option_why` is optional (old files load and are written back without it) and strict (typos fail).
    #[test]
    fn option_why_is_optional() {
        let l = Lesson::from_json(include_str!("../../../lessons/01_lif/lesson.json")).unwrap();
        assert!(l.quiz.iter().all(|q| q.option_why.is_empty()));
        assert!(!l.steps.iter().any(|s| matches!(&s.body, StepBody::Prediction { option_why, .. } if !option_why.is_empty())));
        assert!(!serde_json::to_string(&l).unwrap().contains("option_why"));
        let b: StepBody = serde_json::from_str(r#"{"type":"prediction","prompt":"p","answer":{"kind":"choice","options":["a","b"],"correct":1},"explanation":"e","option_why":["why a",""]}"#).unwrap();
        assert!(matches!(&b, StepBody::Prediction { option_why, .. } if option_why == &vec!["why a".to_string(), String::new()]));
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"prediction","prompt":"p","answer":{"kind":"choice","options":["a","b"],"correct":1},"explanation":"e","option_whys":["x",""]}"#).is_err());
        let q: QuizQuestion = serde_json::from_str(r#"{"question":"q","options":["a","b"],"correct":0,"why":"w","option_why":["","why b"]}"#).unwrap();
        assert_eq!(q.option_why, vec![String::new(), "why b".to_string()]);
        assert!(serde_json::from_str::<QuizQuestion>(r#"{"question":"q","options":["a","b"],"correct":0,"why":"w","whys":[]}"#).is_err());
    }

    #[test]
    fn task_and_demo_shapes() {
        let t: UiTask = serde_json::from_str(r#"{"kind":"pan"}"#).unwrap();
        assert_eq!(t, UiTask::Pan);
        let t: UiTask = serde_json::from_str(r#"{"kind":"zoom_in","min_zoom":2.0}"#).unwrap();
        assert_eq!(t, UiTask::ZoomIn { min_zoom: 2.0 });
        let t: UiTask = serde_json::from_str(r#"{"kind":"see_trace","pop":"cells","min_samples":500}"#).unwrap();
        assert_eq!(t, UiTask::SeeTrace { pop: "cells".into(), min_samples: 500 });
        let c: DemoCue = serde_json::from_str(r#"{"at_ms":0.0,"action":{"do":"say","text":"hi"}}"#).unwrap();
        assert_eq!(c.action, DemoAction::Say { text: "hi".into() });
        let a: DemoAction = serde_json::from_str(r#"{"do":"run_experiment"}"#).unwrap();
        assert_eq!(a, DemoAction::RunExperiment);
        // serde ignores extra fields on unit variants of internally tagged enums, so the check uses a struct variant.
        assert!(serde_json::from_str::<UiTask>(r#"{"kind":"zoom_in","min_zoom":2.0,"x":1}"#).is_err());
        assert!(serde_json::from_str::<DemoAction>(r#"{"do":"dance"}"#).is_err());
    }

    #[test]
    fn describe_texts() {
        assert_eq!(UiTask::Run { min_ms: 100.0 }.describe(), "Press \u{25b6} Run (or Space) and let time run for 100 ms");
        assert_eq!(UiTask::SelectPop { pop: "cells".into() }.describe(), "Click the group \u{201c}cells\u{201d} to select it");
    }

    #[test]
    fn run_plan_helpers() {
        let mut l = crate::validate::tests::mini_lesson();
        assert_eq!(l.run_steps(&l.steps[1]), 1000); // 100 ms at dt 0.1 ms
        l.steps[1].run_ms = Some(2000.0);
        assert_eq!(l.run_steps(&l.steps[1]), 20000);
        let cmds = l.probe_commands();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(&cmds[0], Command::Probe { pop, state, neurons } if pop == "a" && state == "v" && neurons.as_slice() == [0]));
    }
}
