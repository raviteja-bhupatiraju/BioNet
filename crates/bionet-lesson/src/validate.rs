//! Structural validation of a lesson (no simulation), plus checks against `ComponentIr`.
//! Every rule has a stable code; the table is in docs/plans/library.md section 6.1.
use crate::format::*;
use bionet_core::ir::{ComponentIr, Kind};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct LessonError {
    /// Stable rule code, e.g. "L302".
    pub code: &'static str,
    /// Where: "lesson", "network", "record", or "step <id>" ("step #<index>" when the id is empty).
    pub at: String,
    pub message: String,
}

impl std::fmt::Display for LessonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.at, self.message)
    }
}

impl std::error::Error for LessonError {}

pub(crate) struct Errs(pub(crate) Vec<LessonError>);

impl Errs {
    pub(crate) fn push(&mut self, code: &'static str, at: &str, message: impl Into<String>) {
        self.0.push(LessonError { code, at: at.to_string(), message: message.into() });
    }
    pub(crate) fn nonempty(&mut self, code: &'static str, at: &str, field: &str, s: &str) {
        if s.trim().is_empty() {
            self.push(code, at, format!("{field} must not be empty"));
        }
    }
}

pub(crate) const EPS: f64 = 1e-9;

/// Id prefix of the redesign's path lessons and challenges (`tutorial/path/**`), exempt from L005-L007.
pub const PATH_ID_PREFIX: &str = "bionet.path.";

fn check_params(e: &mut Errs, owner: &str, params: &[(String, f64)]) {
    let mut names = BTreeSet::new();
    for (k, v) in params {
        if !names.insert(k.as_str()) {
            e.push("L108", "network", format!("{owner} sets parameter '{k}' twice"));
        }
        if !v.is_finite() {
            e.push("L109", "network", format!("{owner}: parameter '{k}' is not finite"));
        }
    }
}

/// Structural rules (codes L0xx to L3xx). Returns every violation found (empty = valid).
pub fn validate(lesson: &Lesson) -> Vec<LessonError> {
    let mut e = Errs(Vec::new());
    let l = "lesson";
    if lesson.schema != LESSON_SCHEMA_VERSION {
        e.push("L001", l, format!("schema {} unsupported (expected {})", lesson.schema, LESSON_SCHEMA_VERSION));
    }
    e.nonempty("L002", l, "id", &lesson.id);
    e.nonempty("L002", l, "title", &lesson.title);
    e.nonempty("L002", l, "version", &lesson.version);
    e.nonempty("L002", l, "summary", &lesson.summary);
    e.nonempty("L002", l, "misconception.statement", &lesson.misconception.statement);
    e.nonempty("L002", l, "misconception.why_plausible", &lesson.misconception.why_plausible);
    e.nonempty("L002", l, "misconception.correct_view", &lesson.misconception.correct_view);
    e.nonempty("L002", l, "misconception.how_attacked", &lesson.misconception.how_attacked);
    if lesson.learning_goals.is_empty() || lesson.learning_goals.iter().any(|g| g.trim().is_empty()) {
        e.push("L003", l, "learning_goals must be non-empty and must not contain empty entries");
    }
    if lesson.references.is_empty() || lesson.references.iter().any(|r| r.trim().is_empty()) {
        e.push("L004", l, "references must be non-empty and must not contain empty entries");
    }
    if lesson.components.is_empty() {
        e.push("L008", l, "components must not be empty");
    }
    let mut comp_ids = BTreeSet::new();
    for c in &lesson.components {
        if !comp_ids.insert(c.as_str()) {
            e.push("L009", l, format!("duplicate component id '{c}'"));
        }
    }

    if lesson.recap.iter().any(|r| r.trim().is_empty()) {
        e.push("L010", l, "recap must not contain empty entries");
    }
    for (qi, q) in lesson.quiz.iter().enumerate() {
        let bad = q.question.trim().is_empty()
            || q.why.trim().is_empty()
            || q.options.len() < 2
            || q.options.iter().any(|o| o.trim().is_empty())
            || q.correct >= q.options.len();
        if bad {
            e.push("L011", l, format!("quiz question #{qi} needs a question, a why, at least 2 non-empty options and a valid correct index"));
        }
        if !q.option_why.is_empty() && !crate::option_why::shape_ok(&q.option_why, q.options.len(), q.correct) {
            e.push("L015", l, format!("quiz question #{qi}: option_why needs one entry per option, \"\" for the right option and a line for every other option"));
        }
    }

    // network
    let n = "network";
    let dt = lesson.network.dt_ms;
    if !(dt > 0.0 && dt.is_finite()) {
        e.push("L101", n, "dt_ms must be finite and > 0");
    }
    let mut pop_ids = BTreeSet::new();
    for p in &lesson.network.pops {
        if !pop_ids.insert(p.id.as_str()) {
            e.push("L102", n, format!("duplicate population id '{}'", p.id));
        }
        if p.size == 0 {
            e.push("L103", n, format!("population '{}' has size 0", p.id));
        }
        if !lesson.components.contains(&p.component) {
            e.push("L104", n, format!("population '{}' uses component '{}' not listed in lesson.components", p.id, p.component));
        }
        check_params(&mut e, &format!("population '{}'", p.id), &p.params);
    }
    let pop_size = |id: &str| lesson.network.pops.iter().find(|p| p.id == id).map(|p| p.size);
    for (k, xy) in &lesson.layout {
        if pop_size(k).is_none() {
            e.push("L012", l, format!("layout names '{k}', which is not a population id"));
        } else if !(xy[0].is_finite() && xy[1].is_finite()) {
            e.push("L012", l, format!("layout position of '{k}' is not finite"));
        }
    }
    let mut proj_ids = BTreeSet::new();
    for q in &lesson.network.projs {
        if !proj_ids.insert(q.id.as_str()) {
            e.push("L107", n, format!("duplicate projection id '{}'", q.id));
        }
        for end in [q.pre.as_str(), q.post.as_str()] {
            if pop_size(end).is_none() {
                e.push("L105", n, format!("projection '{}' refers to unknown population '{}'", q.id, end));
            }
        }
        if !lesson.components.contains(&q.synapse) {
            e.push("L106", n, format!("projection '{}' uses synapse '{}' not listed in lesson.components", q.id, q.synapse));
        }
        // signed current synapses (`*_curr`, not `*_curr_inh`) inhibit with a negative weight
        let signed = q.synapse.ends_with("_curr");
        if !(q.weight.is_finite() && (q.weight >= 0.0 || signed)) {
            e.push(
                "L110",
                n,
                format!("projection '{}': weight must be finite and >= 0 (inhibition comes from the synapse's e_rev)", q.id),
            );
        }
        if !(q.delay_ms.is_finite() && q.delay_ms > 0.0) {
            e.push("L111", n, format!("projection '{}': delay_ms must be finite and > 0", q.id));
        }
        check_params(&mut e, &format!("projection '{}'", q.id), &q.params);
    }

    // record
    let r = "record";
    if !(lesson.record.duration_ms > 0.0 && lesson.record.duration_ms.is_finite()) {
        e.push("L201", r, "duration_ms must be finite and > 0");
    }
    let mut probe_keys = BTreeSet::new();
    for p in &lesson.record.probes {
        if !probe_keys.insert((p.pop.as_str(), p.state.as_str())) {
            e.push("L205", r, format!("probe {}.{} is listed twice (engines keep one probe per population and state)", p.pop, p.state));
        }
        match pop_size(&p.pop) {
            None => e.push("L202", r, format!("probe on unknown population '{}'", p.pop)),
            Some(size) => {
                if p.neurons.is_empty() {
                    e.push("L203", r, format!("probe {}.{} lists no neurons", p.pop, p.state));
                }
                if let Some(bad) = p.neurons.iter().find(|&&k| k >= size) {
                    e.push("L204", r, format!("probe {}.{}: neuron {} out of range (size {})", p.pop, p.state, bad, size));
                }
            }
        }
    }

    // steps
    let mut step_ids = BTreeSet::new();
    let (mut n_pred, mut n_check, mut n_refl) = (0, 0, 0);
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = format!("step {}", if s.id.trim().is_empty() { format!("#{i}") } else { s.id.clone() });
        let at = at.as_str();
        if s.id.trim().is_empty() {
            e.push("L301", at, "id must not be empty");
        } else if !step_ids.insert(s.id.as_str()) {
            e.push("L302", at, "duplicate step id");
        }
        e.nonempty("L303", at, "title", &s.title);
        if s.transfer.is_some() && (!matches!(s.body, StepBody::Reflection { .. }) || i + 1 != lesson.steps.len()) {
            e.push("L348", at, "transfer must be the final reflection");
        }
        if let Some(pair) = s.transfer.as_ref().and_then(|q| q.voltage_pair.as_ref()) {
            if pair[0].label == pair[1].label {
                e.push("L348", at, "voltage recordings need two different labels");
            }
            for trace in pair {
                if trace.label.trim().is_empty() || trace.samples.len() < 2
                    || trace.samples.iter().any(|(t, v)| !t.is_finite() || *t < 0.0 || !v.is_finite())
                    || trace.samples.windows(2).any(|w| w[0].0 >= w[1].0)
                {
                    e.push("L348", at, "a voltage recording needs a label and finite samples in increasing time order");
                }
            }
        }
        if let Some(ms) = s.run_ms {
            if !(ms > 0.0 && ms.is_finite()) {
                e.push("L304", at, "run_ms must be finite and > 0");
            }
        }
        let run = lesson.run_ms(s);

        // controls and setup
        for v in &s.controls.visible {
            if pop_size(&v.pop).is_none() {
                e.push("L305", at, format!("visible param on unknown population '{}'", v.pop));
            }
        }
        for c in &s.controls.changeable {
            if pop_size(&c.pop).is_none() {
                e.push("L306", at, format!("changeable param on unknown population '{}'", c.pop));
            }
            if !(c.min.is_finite() && c.max.is_finite() && c.min <= c.max) {
                e.push("L307", at, format!("changeable {}.{}: min and max must be finite with min <= max", c.pop, c.name));
            }
            if !(c.step > 0.0) {
                e.push("L308", at, format!("changeable {}.{}: step must be > 0", c.pop, c.name));
            }
            if !s.controls.visible.iter().any(|v| v.pop == c.pop && v.name == c.name) {
                e.push("L309", at, format!("changeable {}.{} is not visible", c.pop, c.name));
            }
        }
        let mut seen = BTreeSet::new();
        for p in &s.setup {
            if pop_size(&p.pop).is_none() {
                e.push("L310", at, format!("setup on unknown population '{}'", p.pop));
            }
            if !seen.insert((p.pop.as_str(), p.name.as_str())) {
                e.push("L311", at, format!("setup sets {}.{} twice", p.pop, p.name));
            }
            if !p.value.is_finite() {
                e.push("L331", at, format!("setup {}.{} is not finite", p.pop, p.name));
            }
        }

        // tasks
        for t in &s.tasks {
            match t {
                UiTask::SelectPop { pop } | UiTask::Probe { pop } | UiTask::SeeTrace { pop, .. } if pop_size(pop).is_none() => {
                    e.push("L340", at, format!("task names unknown population '{pop}'"));
                }
                _ => {}
            }
            let bad = match t {
                UiTask::ZoomIn { min_zoom } => !(min_zoom.is_finite() && *min_zoom > 0.0),
                UiTask::Run { min_ms } => !(min_ms.is_finite() && *min_ms >= 0.0),
                UiTask::SeeTrace { min_samples, .. } => *min_samples == 0,
                _ => false,
            };
            if bad {
                e.push("L341", at, format!("malformed task: {t:?}"));
            }
        }
        // solution
        if !s.solution.is_empty() {
            if !matches!(s.body, StepBody::Manipulation { .. } | StepBody::Challenge { .. }) {
                e.push("L342", at, "solution is only allowed on manipulation and challenge steps");
            }
            let mut seen_sol = BTreeSet::new();
            for p in &s.solution {
                match s.controls.changeable.iter().find(|c| c.pop == p.pop && c.name == p.name) {
                    None => e.push("L343", at, format!("solution {}.{} is not a changeable parameter of this step", p.pop, p.name)),
                    Some(c) => {
                        if !(p.value.is_finite() && p.value >= c.min - EPS && p.value <= c.max + EPS) {
                            e.push("L344", at, format!("solution {}.{} = {} is outside its control range", p.pop, p.name, p.value));
                        }
                    }
                }
                if !seen_sol.insert((p.pop.as_str(), p.name.as_str())) {
                    e.push("L343", at, format!("solution sets {}.{} twice", p.pop, p.name));
                }
            }
        }
        // demo
        let mut prev_at = 0.0f64;
        for cue in &s.demo {
            if !(cue.at_ms.is_finite() && cue.at_ms >= 0.0 && cue.at_ms >= prev_at) {
                e.push("L345", at, format!("demo cue at {} ms is not finite, negative or out of order", cue.at_ms));
            } else {
                prev_at = cue.at_ms;
            }
            let unknown = |e: &mut Errs, pop: &str| {
                if pop_size(pop).is_none() {
                    e.push("L346", at, format!("demo names unknown population '{pop}'"));
                }
            };
            match &cue.action {
                DemoAction::Select { pop } | DemoAction::Highlight { pop } => unknown(&mut e, pop),
                DemoAction::Probe { pop, neuron } => {
                    match pop_size(pop) {
                        None => unknown(&mut e, pop),
                        Some(size) => {
                            if *neuron >= size {
                                e.push("L346", at, format!("demo probes neuron {neuron} of '{pop}' (size {size})"));
                            }
                        }
                    }
                }
                DemoAction::SetParam { pop, name, .. } => {
                    if pop_size(pop).is_none() {
                        unknown(&mut e, pop);
                    } else if !s.controls.visible.iter().any(|v| &v.pop == pop && &v.name == name) {
                        e.push("L346", at, format!("demo sets {pop}.{name}, which is not visible in this step"));
                    }
                }
                DemoAction::Say { text } => {
                    if text.trim().is_empty() {
                        e.push("L346", at, "demo caption must not be empty");
                    }
                }
                DemoAction::Zoom { factor } if !(factor.is_finite() && *factor > 0.0) => {
                    e.push("L346", at, "demo zoom factor must be finite and > 0");
                }
                DemoAction::Speed { slider } if !(*slider >= 0.0 && *slider <= 1.0) => {
                    e.push("L346", at, "demo speed slider must be within 0..=1");
                }
                _ => {}
            }
        }

        let check_query = |e: &mut Errs, q: &MetricQuery| {
            let Some(size) = pop_size(&q.pop) else {
                e.push("L312", at, format!("{}: unknown population", q.describe()));
                return;
            };
            if let Some(list) = &q.neurons {
                if list.is_empty() {
                    e.push("L313", at, format!("{}: empty neuron list (omit it for all neurons)", q.describe()));
                }
                if let Some(bad) = list.iter().find(|&&k| k >= size) {
                    e.push("L314", at, format!("{}: neuron {} out of range", q.describe(), bad));
                }
            }
            let w = q.window;
            if !(w.t_start_ms >= 0.0 && w.t_end_ms > w.t_start_ms && w.t_end_ms <= run + EPS) {
                e.push("L315", at, format!("{}: window must satisfy 0 <= start < end <= run length {} ms", q.describe(), run));
            }
            if q.metric == Metric::VMax {
                let state = q.state.as_deref().unwrap_or("v");
                let probed: Vec<u32> = lesson
                    .record
                    .probes
                    .iter()
                    .filter(|p| p.pop == q.pop && p.state == state)
                    .flat_map(|p| p.neurons.iter().copied())
                    .collect();
                if probed.is_empty() {
                    e.push("L316", at, format!("{}: needs a probe on {}.{}", q.describe(), q.pop, state));
                } else if let Some(list) = &q.neurons {
                    if let Some(bad) = list.iter().find(|k| !probed.contains(k)) {
                        e.push("L317", at, format!("{}: neuron {} is not probed", q.describe(), bad));
                    }
                }
            }
        };
        let check_cond = |e: &mut Errs, c: &Condition| {
            check_query(e, &c.query);
            let ok = match c.test {
                Test::Approx { value, tol } => value.is_finite() && tol.is_finite() && tol >= 0.0,
                Test::Lt { value } | Test::Le { value } | Test::Gt { value } | Test::Ge { value } => value.is_finite(),
                Test::Between { lo, hi } => lo.is_finite() && hi.is_finite() && lo <= hi,
                Test::Undefined => true,
            };
            if !ok {
                e.push("L318", at, format!("{}: malformed test {}", c.query.describe(), c.test.describe()));
            }
        };

        match &s.body {
            StepBody::Narrative { text } => e.nonempty("L303", at, "text", text),
            StepBody::Prediction { prompt, answer, observe, explanation, option_why } => {
                n_pred += 1;
                e.nonempty("L303", at, "prompt", prompt);
                e.nonempty("L303", at, "explanation", explanation);
                match answer {
                    Answer::Numeric { value, tol, unit } => {
                        if !(value.is_finite() && tol.is_finite() && *tol >= 0.0) {
                            e.push("L319", at, "numeric answer needs a finite value and tol >= 0");
                        }
                        e.nonempty("L303", at, "answer.unit", unit);
                    }
                    Answer::Choice { options, correct } => {
                        if options.len() < 2 {
                            e.push("L320", at, "choice answer needs at least 2 options");
                        }
                        if *correct >= options.len() {
                            e.push("L321", at, "choice answer: correct index out of range");
                        }
                    }
                }
                match answer {
                    Answer::Choice { options, correct } if !option_why.is_empty() && !crate::option_why::shape_ok(option_why, options.len(), *correct) => {
                        e.push("L347", at, "option_why needs one entry per option, \"\" for the right option and a line for every other option")
                    }
                    Answer::Numeric { .. } if !option_why.is_empty() => e.push("L347", at, "option_why is only for choice answers"),
                    _ => {}
                }
                for q in observe {
                    check_query(&mut e, q);
                }
                if !lesson.steps[i + 1..].iter().any(|t| t.body.needs_run()) {
                    e.push("L322", at, "prediction must be followed by a step that runs the simulation (predict, then observe)");
                }
            }
            StepBody::Manipulation { instruction, expect_params, conditions, explanation } => {
                e.nonempty("L303", at, "instruction", instruction);
                e.nonempty("L303", at, "explanation", explanation);
                if expect_params.is_empty() && s.expect_proj.is_empty() {
                    e.push("L323", at, "manipulation needs at least one expect_params (or expect_proj) entry");
                }
                for p in expect_params {
                    if !(p.tol >= 0.0) {
                        e.push("L324", at, format!("expect {}.{}: tol must be >= 0", p.pop, p.name));
                    }
                    match s.controls.changeable.iter().find(|c| c.pop == p.pop && c.name == p.name) {
                        None => e.push("L325", at, format!("expect {}.{} is not changeable in this step", p.pop, p.name)),
                        Some(c) => {
                            if p.value < c.min || p.value > c.max {
                                e.push("L326", at, format!("expect {}.{} = {} is outside its control range", p.pop, p.name, p.value));
                            }
                        }
                    }
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Challenge { goal, conditions, explanation, .. } => {
                e.nonempty("L303", at, "goal", goal);
                e.nonempty("L303", at, "explanation", explanation);
                if conditions.is_empty() && !has_graded_ext(s) {
                    e.push("L327", at, "challenge needs at least one condition");
                }
                let builds = !s.build.is_empty() || s.free_build.is_some();
                if s.controls.changeable.is_empty() && s.controls.proj_changeable.is_empty() && !builds {
                    e.push("L328", at, "challenge needs at least one changeable parameter");
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Checkpoint { conditions, on_fail, explanation, watch } => {
                n_check += 1;
                e.nonempty("L303", at, "on_fail", on_fail);
                e.nonempty("L303", at, "explanation", explanation);
                if let Some(w) = watch {
                    e.nonempty("L303", at, "watch", w);
                }
                if conditions.is_empty() && !has_graded_ext(s) {
                    e.push("L329", at, "checkpoint needs at least one condition");
                }
                if !s.controls.changeable.is_empty() || !s.controls.proj_changeable.is_empty() {
                    e.push("L330", at, "checkpoint must not have changeable parameters");
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Reflection { prompt, model_answer } => {
                n_refl += 1;
                e.nonempty("L303", at, "prompt", prompt);
                e.nonempty("L303", at, "model_answer", model_answer);
            }
        }
    }
    // path lessons and challenges (redesign) follow their own template: hook, predict, do, see, explain
    let path = lesson.id.starts_with(PATH_ID_PREFIX);
    if n_pred == 0 && !path {
        e.push("L005", l, "a lesson needs at least one prediction step");
    }
    if n_check == 0 && !path {
        e.push("L006", l, "a lesson needs at least one checkpoint step");
    }
    if n_refl == 0 && !path {
        e.push("L007", l, "a lesson needs at least one reflection step");
    }
    crate::validate_ext::structural(lesson, &mut e);
    crate::validate_build::structural(lesson, &mut e);
    e.0
}

/// Extension conditions that count for L327/L329: `extra_conditions` or sweep curve conditions.
fn has_graded_ext(s: &Step) -> bool {
    !s.extra_conditions.is_empty() || s.sweep.as_ref().is_some_and(|w| !w.conditions.is_empty())
}

/// Checks that need the components' IR (codes L4xx): every population's and projection's component
/// is provided and of the right kind, every parameter the lesson names exists, network values, setup
/// values and control ranges lie within the declared [min, max], changeable parameters are `live`,
/// and probed states exist.
pub fn validate_with_components(lesson: &Lesson, comps: &[ComponentIr]) -> Vec<LessonError> {
    let mut e = Errs(Vec::new());
    let comp_of = |pop: &str| -> Option<&ComponentIr> {
        let p = lesson.network.pops.iter().find(|p| p.id == pop)?;
        comps.iter().find(|c| c.id == p.component)
    };
    let in_range = |c: &ComponentIr, name: &str, v: f64| -> Result<(), (&'static str, String)> {
        let Some(d) = c.params.iter().find(|d| d.name == name) else {
            return Err(("L402", format!("component '{}' has no parameter '{}'", c.id, name)));
        };
        if d.min.is_some_and(|m| v < m - EPS) || d.max.is_some_and(|m| v > m + EPS) {
            return Err(("L403", format!("{} = {} outside declared range [{:?}, {:?}]", name, v, d.min, d.max)));
        }
        Ok(())
    };
    for p in &lesson.network.pops {
        match comps.iter().find(|c| c.id == p.component) {
            None => e.push("L401", "network", format!("component '{}' (population '{}') not provided", p.component, p.id)),
            Some(c) => {
                if !matches!(c.kind, Kind::Neuron | Kind::Input) {
                    e.push(
                        "L406",
                        "network",
                        format!("population '{}' uses component '{}' of kind {:?}; populations need a Neuron or Input component", p.id, c.id, c.kind),
                    );
                }
                for (name, v) in &p.params {
                    if let Err((code, m)) = in_range(c, name, *v) {
                        e.push(code, "network", format!("population '{}': {}", p.id, m));
                    }
                }
            }
        }
    }
    for q in &lesson.network.projs {
        match comps.iter().find(|c| c.id == q.synapse) {
            None => e.push("L401", "network", format!("component '{}' (projection '{}') not provided", q.synapse, q.id)),
            Some(c) => {
                if c.kind != Kind::Synapse && c.kind != Kind::Plasticity {
                    e.push(
                        "L407",
                        "network",
                        format!("projection '{}' uses component '{}' of kind {:?}; projections need a Synapse or Plasticity component", q.id, c.id, c.kind),
                    );
                }
                for (name, v) in &q.params {
                    if let Err((code, m)) = in_range(c, name, *v) {
                        e.push(code, "network", format!("projection '{}': {}", q.id, m));
                    }
                }
            }
        }
    }
    for pr in &lesson.record.probes {
        if let Some(c) = comp_of(&pr.pop) {
            if !c.states.iter().any(|s| s.name == pr.state) {
                e.push("L405", "record", format!("component '{}' has no state '{}'", c.id, pr.state));
            }
        }
    }
    for s in &lesson.steps {
        let at = format!("step {}", s.id);
        for p in &s.setup {
            if let Some(c) = comp_of(&p.pop) {
                if let Err((code, m)) = in_range(c, &p.name, p.value) {
                    e.push(code, &at, format!("setup {}: {}", p.pop, m));
                }
            }
        }
        for v in &s.controls.visible {
            if let Some(c) = comp_of(&v.pop) {
                if !c.params.iter().any(|d| d.name == v.name) {
                    e.push("L402", &at, format!("visible: component '{}' has no parameter '{}'", c.id, v.name));
                }
            }
        }
        let mut named: Vec<(&str, &str)> = s.solution.iter().map(|p| (p.pop.as_str(), p.name.as_str())).collect();
        for cue in &s.demo {
            if let DemoAction::SetParam { pop, name, .. } = &cue.action {
                named.push((pop.as_str(), name.as_str()));
            }
        }
        for (pop, name) in named {
            if let Some(c) = comp_of(pop) {
                if !c.params.iter().any(|d| d.name == name) {
                    e.push("L408", &at, format!("solution or demo names parameter '{name}', which component '{}' does not have", c.id));
                }
            }
        }
        for ch in &s.controls.changeable {
            if let Some(c) = comp_of(&ch.pop) {
                match c.params.iter().find(|d| d.name == ch.name) {
                    None => e.push("L402", &at, format!("changeable: component '{}' has no parameter '{}'", c.id, ch.name)),
                    Some(d) => {
                        if !d.live {
                            e.push("L404", &at, format!("changeable {}.{} is not a live parameter", ch.pop, ch.name));
                        }
                        for v in [ch.min, ch.max] {
                            if let Err((code, m)) = in_range(c, &ch.name, v) {
                                e.push(code, &at, format!("control range of {}.{}: {}", ch.pop, ch.name, m));
                            }
                        }
                    }
                }
            }
        }
    }
    crate::validate_ext::with_components(lesson, comps, &mut e);
    e.0
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::ext::*;
    use bionet_core::ir::{Didactic, Differentiable, Expr, ParamDecl, Solver, StateDecl};
    use bionet_core::units::Dim;
    use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};

    pub(crate) fn mini_lesson() -> Lesson {
        let q = |m: Metric| MetricQuery {
            metric: m,
            pop: "a".into(),
            neurons: None,
            window: Window { t_start_ms: 0.0, t_end_ms: 100.0 },
            state: None,
        };
        Lesson {
            schema: LESSON_SCHEMA_VERSION,
            id: "t".into(),
            title: "T".into(),
            version: "0.1.0".into(),
            summary: "s".into(),
            misconception: Misconception {
                statement: "m".into(),
                why_plausible: "w".into(),
                correct_view: "c".into(),
                how_attacked: "h".into(),
            },
            learning_goals: vec!["g".into()],
            components: vec!["bionet.lif".into()],
            references: vec!["r".into()],
            network: NetworkSpec {
                dt_ms: 0.1,
                seed: 1,
                pops: vec![PopSpec { id: "a".into(), size: 1, component: "bionet.lif".into(), params: vec![("i_e".into(), 0.0)] }],
                projs: vec![],
            },
            record: RecordSpec {
                duration_ms: 100.0,
                probes: vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0], sample_every_ms: None }],
                proj_probes: vec![],
                sample_every_ms: None,
            },
            recap: vec![],
            remember: None,
            quiz: vec![],
            layout: Default::default(),
            engine: Engine::Any,
            book: None,
            instruments: vec![],
            labels: Default::default(),
            solution_network: None,
            steps: vec![
                Step {
                    id: "p".into(),
                    title: "P".into(),
                    controls: Controls::default(),
                    setup: vec![],
                    run_ms: None,
                    tasks: vec![],
                    solution: vec![],
                    demo: vec![],
                    dt_ms: None,
                    proj_setup: vec![],
                    expect_proj: vec![],
                    proj_solution: vec![],
                    protocol: vec![],
                    extra_conditions: vec![],
                    extra_observe: vec![],
                    sweep: None,
                    instruments: vec![],
                    equations: vec![],
                    book: None,
                    sample_every_ms: None,
                    build: vec![],
                    free_build: None,
                    under_the_hood: None,
                    live: None,
                    choose: None,
                    transfer: None,
                    body: StepBody::Prediction {
                        prompt: "?".into(),
                        answer: Answer::Numeric { value: -55.0, tol: 1.0, unit: "mV".into() },
                        observe: vec![q(Metric::VMax)],
                        explanation: "e".into(),
                        option_why: vec![],
                    },
                },
                Step {
                    id: "c".into(),
                    title: "C".into(),
                    controls: Controls::default(),
                    setup: vec![ParamSet { pop: "a".into(), name: "i_e".into(), value: 100.0 }],
                    run_ms: None,
                    tasks: vec![],
                    solution: vec![],
                    demo: vec![],
                    dt_ms: None,
                    proj_setup: vec![],
                    expect_proj: vec![],
                    proj_solution: vec![],
                    protocol: vec![],
                    extra_conditions: vec![],
                    extra_observe: vec![],
                    sweep: None,
                    instruments: vec![],
                    equations: vec![],
                    book: None,
                    sample_every_ms: None,
                    build: vec![],
                    free_build: None,
                    under_the_hood: None,
                    live: None,
                    choose: None,
                    transfer: None,
                    body: StepBody::Checkpoint {
                        conditions: vec![
                            Condition { query: q(Metric::VMax), test: Test::Approx { value: -55.0, tol: 0.1 }, say: None, hint: None },
                            Condition { query: q(Metric::SpikeCount), test: Test::Le { value: 0.0 }, say: None, hint: None },
                        ],
                        on_fail: "f".into(),
                        explanation: "e".into(),
                        watch: None,
                    },
                },
                Step {
                    id: "m".into(),
                    title: "M".into(),
                    controls: Controls {
                        visible: vec![ParamRef { pop: "a".into(), name: "i_e".into() }],
                        changeable: vec![ParamControl { pop: "a".into(), name: "i_e".into(), min: 0.0, max: 500.0, step: 10.0 }],
                        ..Default::default()
                    },
                    setup: vec![],
                    run_ms: None,
                    tasks: vec![],
                    solution: vec![],
                    demo: vec![],
                    dt_ms: None,
                    proj_setup: vec![],
                    expect_proj: vec![],
                    proj_solution: vec![],
                    protocol: vec![],
                    extra_conditions: vec![],
                    extra_observe: vec![],
                    sweep: None,
                    instruments: vec![],
                    equations: vec![],
                    book: None,
                    sample_every_ms: None,
                    build: vec![],
                    free_build: None,
                    under_the_hood: None,
                    live: None,
                    choose: None,
                    transfer: None,
                    body: StepBody::Manipulation {
                        instruction: "set i_e to 300".into(),
                        expect_params: vec![ParamExpect { pop: "a".into(), name: "i_e".into(), value: 300.0, tol: 0.5 }],
                        conditions: vec![Condition { query: q(Metric::SpikeCount), test: Test::Ge { value: 1.0 }, say: None, hint: None }],
                        explanation: "e".into(),
                    },
                },
                Step {
                    id: "r".into(),
                    title: "R".into(),
                    controls: Controls::default(),
                    setup: vec![],
                    run_ms: None,
                    tasks: vec![],
                    solution: vec![],
                    demo: vec![],
                    dt_ms: None,
                    proj_setup: vec![],
                    expect_proj: vec![],
                    proj_solution: vec![],
                    protocol: vec![],
                    extra_conditions: vec![],
                    extra_observe: vec![],
                    sweep: None,
                    instruments: vec![],
                    equations: vec![],
                    book: None,
                    sample_every_ms: None,
                    build: vec![],
                    free_build: None,
                    under_the_hood: None,
                    live: None,
                    choose: None,
                    transfer: None,
                    body: StepBody::Reflection { prompt: "?".into(), model_answer: "a".into() },
                },
            ],
        }
    }

    fn codes(errs: &[LessonError]) -> Vec<&'static str> {
        errs.iter().map(|e| e.code).collect()
    }

    fn has(errs: &[LessonError], code: &str) -> bool {
        errs.iter().any(|e| e.code == code)
    }

    fn lif_like(kind: Kind, live: bool, max: f64) -> ComponentIr {
        ComponentIr {
            id: "bionet.lif".into(),
            name: "lif".into(),
            kind,
            version: "0.1.0".into(),
            rung: 4,
            params: vec![ParamDecl {
                name: "i_e".into(),
                dim: Dim::CURRENT,
                unit_label: "pA".into(),
                default: 0.0,
                min: Some(-1000.0),
                max: Some(max),
                live,
                doc: String::new(),
            }],
            states: vec![StateDecl { name: "v".into(), dim: Dim::VOLTAGE, unit_label: "mV".into(), init: Expr::Num(-65.0), doc: String::new() }],
            ports: vec![],
            odes: vec![],
            solver: Solver::ExactLinear,
            max_dt_ms: 0.5,
            events: vec![],
            differentiable: Differentiable::None,
            didactic: Didactic::default(),
        }
    }

    #[test]
    fn mini_is_valid() {
        assert_eq!(validate(&mini_lesson()), vec![]);
    }

    #[test]
    fn duplicate_step_id() {
        let mut l = mini_lesson();
        l.steps[1].id = "p".into();
        assert!(has(&validate(&l), "L302"));
    }

    #[test]
    fn changeable_must_be_visible() {
        let mut l = mini_lesson();
        l.steps[2].controls.visible.clear();
        assert!(has(&validate(&l), "L309"));
    }

    #[test]
    fn checkpoint_must_be_frozen() {
        let mut l = mini_lesson();
        l.steps[1].controls = l.steps[2].controls.clone();
        assert!(has(&validate(&l), "L330"));
    }

    #[test]
    fn checkpoint_watch_line_is_optional_but_not_empty() {
        let mut l = mini_lesson();
        assert!(!has(&validate(&l), "L303"));
        let set = |l: &mut Lesson, w: &str| {
            if let StepBody::Checkpoint { watch, .. } = &mut l.steps[1].body {
                *watch = Some(w.into());
            }
        };
        set(&mut l, "Run it and watch the line.");
        assert!(!has(&validate(&l), "L303"));
        set(&mut l, " ");
        assert!(has(&validate(&l), "L303"));
    }

    #[test]
    fn window_within_run() {
        let mut l = mini_lesson();
        if let StepBody::Checkpoint { conditions, .. } = &mut l.steps[1].body {
            conditions[0].query.window.t_end_ms = 150.0;
        }
        assert!(has(&validate(&l), "L315"));
        l.steps[1].run_ms = Some(200.0);
        assert!(!has(&validate(&l), "L315"));
    }

    #[test]
    fn v_max_needs_probe() {
        let mut l = mini_lesson();
        l.record.probes.clear();
        assert!(has(&validate(&l), "L316"));
    }

    #[test]
    fn teaching_rules() {
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "r");
        assert!(has(&validate(&l), "L007"));
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "p");
        assert!(has(&validate(&l), "L005"));
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "c");
        assert!(has(&validate(&l), "L006"));
        let mut l = mini_lesson();
        let p = l.steps.remove(0);
        l.steps.push(p); // prediction last: nothing observes it
        assert!(has(&validate(&l), "L322"));
    }

    #[test]
    fn expect_must_be_changeable_and_in_range() {
        let mut l = mini_lesson();
        if let StepBody::Manipulation { expect_params, .. } = &mut l.steps[2].body {
            expect_params[0].value = 900.0;
        }
        assert!(has(&validate(&l), "L326"));
        let mut l = mini_lesson();
        l.steps[2].controls.changeable.clear();
        assert!(has(&validate(&l), "L325"));
    }

    #[test]
    fn choice_index() {
        let mut l = mini_lesson();
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into(), "y".into()], correct: 2 };
        }
        assert!(has(&validate(&l), "L321"));
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into()], correct: 0 };
        }
        assert!(has(&validate(&l), "L320"));
    }

    #[test]
    fn unknown_component_listing() {
        let mut l = mini_lesson();
        l.components = vec!["other".into()];
        assert!(has(&validate(&l), "L104"));
    }

    #[test]
    fn lesson_level_rules() {
        let mut l = mini_lesson();
        l.schema = 2;
        l.title = " ".into();
        l.learning_goals = vec![String::new()];
        l.references.clear();
        let c = codes(&validate(&l));
        for want in ["L001", "L002", "L003", "L004"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
        let mut l = mini_lesson();
        l.components = vec!["bionet.lif".into(), "bionet.lif".into()];
        assert!(has(&validate(&l), "L009"));
        l.components.clear();
        let c = codes(&validate(&l));
        assert!(c.contains(&"L008") && c.contains(&"L104"), "{c:?}");
    }

    #[test]
    fn network_rules() {
        let mut l = mini_lesson();
        l.network.dt_ms = 0.0;
        let a = l.network.pops[0].clone();
        l.network.pops.push(a);
        l.network.pops.push(PopSpec {
            id: "z".into(),
            size: 0,
            component: "bionet.lif".into(),
            params: vec![("i_e".into(), 1.0), ("i_e".into(), 2.0)],
        });
        let c = codes(&validate(&l));
        for want in ["L101", "L102", "L103", "L108"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
    }

    #[test]
    fn projection_rules() {
        let mut l = mini_lesson();
        let proj = |id: &str, post: &str, synapse: &str, weight: f64, delay_ms: f64| ProjSpec {
            id: id.into(),
            pre: "a".into(),
            post: post.into(),
            synapse: synapse.into(),
            conn: Connectivity::AllToAll,
            weight,
            delay_ms,
            params: vec![],
        };
        l.network.projs = vec![proj("q", "nowhere", "bionet.lif", 1.0, 1.0), proj("q", "a", "bionet.exp_cond", -1.0, 0.0)];
        let c = codes(&validate(&l));
        for want in ["L105", "L106", "L107", "L110", "L111"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
        // Structurally fine; the wrong component kind is caught by validate_with_components (L407).
        l.network.projs = vec![proj("q", "a", "bionet.lif", 1.0, 1.0)];
        assert_eq!(validate(&l), vec![]);
    }

    #[test]
    fn record_rules() {
        let mut l = mini_lesson();
        l.record.duration_ms = 0.0;
        l.record.probes = vec![
            ProbeSpec { pop: "zz".into(), state: "v".into(), neurons: vec![0], sample_every_ms: None },
            ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![], sample_every_ms: None },
            ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![5], sample_every_ms: None },
        ];
        let c = codes(&validate(&l));
        for want in ["L201", "L202", "L203", "L204", "L205"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
    }

    #[test]
    fn ir_rules() {
        let l = mini_lesson();
        assert_eq!(validate_with_components(&l, &[lif_like(Kind::Neuron, true, 1000.0)]), vec![]);
        assert!(has(&validate_with_components(&l, &[]), "L401"));
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Neuron, false, 1000.0)]), "L404"));
        // control max 500 exceeds the declared max 200
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Neuron, true, 200.0)]), "L403"));
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Synapse, true, 1000.0)]), "L406"));
        let mut c = lif_like(Kind::Neuron, true, 1000.0);
        c.params.clear();
        assert!(has(&validate_with_components(&l, &[c]), "L402"));
        let mut c = lif_like(Kind::Neuron, true, 1000.0);
        c.states.clear();
        assert!(has(&validate_with_components(&l, &[c]), "L405"));
        let mut l2 = mini_lesson();
        l2.network.projs.push(ProjSpec {
            id: "q".into(),
            pre: "a".into(),
            post: "a".into(),
            synapse: "bionet.lif".into(),
            conn: Connectivity::OneToOne,
            weight: 1.0,
            delay_ms: 1.0,
            params: vec![],
        });
        assert!(has(&validate_with_components(&l2, &[lif_like(Kind::Neuron, true, 1000.0)]), "L407"));
    }

    fn mini_with_solution() -> Lesson {
        let mut l = mini_lesson();
        l.steps[2].solution = vec![ParamSet { pop: "a".into(), name: "i_e".into(), value: 300.0 }];
        l
    }

    #[test]
    fn new_fields_valid_lesson_has_no_errors() {
        let mut l = mini_with_solution();
        l.steps[0].tasks = vec![UiTask::Pan, UiTask::SelectPop { pop: "a".into() }];
        l.steps[2].demo = vec![
            DemoCue { at_ms: 0.0, action: DemoAction::Say { text: "hi".into() } },
            DemoCue { at_ms: 500.0, action: DemoAction::SetParam { pop: "a".into(), name: "i_e".into(), value: 300.0 } },
        ];
        l.recap = vec!["r".into()];
        l.quiz = vec![QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into()], correct: 1, why: "w".into(), option_why: vec![] }];
        l.layout.insert("a".into(), [1.0, 2.0]);
        assert_eq!(validate(&l), vec![]);
    }

    #[test]
    fn l010_recap() {
        let mut l = mini_lesson();
        l.recap = vec![" ".into()];
        assert!(has(&validate(&l), "L010"));
    }

    #[test]
    fn l011_quiz() {
        let mut l = mini_lesson();
        l.quiz = vec![QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into()], correct: 2, why: "w".into(), option_why: vec![] }];
        assert!(has(&validate(&l), "L011"));
        l.quiz[0].correct = 0;
        l.quiz[0].options = vec!["a".into()];
        assert!(has(&validate(&l), "L011"));
    }

    #[test]
    fn l015_l347_option_why() {
        let mut l = mini_lesson();
        l.quiz = vec![QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into()], correct: 1, why: "w".into(), option_why: vec!["why a".into(), "".into()] }];
        assert!(!has(&validate(&l), "L015"));
        l.quiz[0].option_why = vec!["why a".into(), "why b".into()];
        assert!(has(&validate(&l), "L015"));
        l.quiz[0].option_why = vec!["why a".into()];
        assert!(has(&validate(&l), "L015"));
        let mut l = mini_lesson();
        let set = |l: &mut Lesson, w: &[&str]| {
            if let StepBody::Prediction { option_why, .. } = &mut l.steps[0].body {
                *option_why = w.iter().map(|s| s.to_string()).collect();
            }
        };
        set(&mut l, &["a"]);
        assert!(has(&validate(&l), "L347"), "numeric answers take no option_why");
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into(), "y".into(), "z".into()], correct: 1 };
        }
        set(&mut l, &["why x", "", "why z"]);
        assert!(!has(&validate(&l), "L347"));
        set(&mut l, &["why x", "", ""]);
        assert!(has(&validate(&l), "L347"));
        set(&mut l, &["why x", "why y", "why z"]);
        assert!(has(&validate(&l), "L347"));
        set(&mut l, &["why x", ""]);
        assert!(has(&validate(&l), "L347"));
    }

    #[test]
    fn l012_layout() {
        let mut l = mini_lesson();
        l.layout.insert("nope".into(), [0.0, 0.0]);
        assert!(has(&validate(&l), "L012"));
        let mut l = mini_lesson();
        l.layout.insert("a".into(), [f64::NAN, 0.0]);
        assert!(has(&validate(&l), "L012"));
    }

    #[test]
    fn l340_l341_tasks() {
        let mut l = mini_lesson();
        l.steps[0].tasks = vec![UiTask::Probe { pop: "zz".into() }];
        assert!(has(&validate(&l), "L340"));
        for t in [UiTask::ZoomIn { min_zoom: 0.0 }, UiTask::Run { min_ms: -1.0 }, UiTask::SeeTrace { pop: "a".into(), min_samples: 0 }] {
            let mut l = mini_lesson();
            l.steps[0].tasks = vec![t];
            assert!(has(&validate(&l), "L341"));
        }
    }

    #[test]
    fn l342_l343_l344_solution() {
        let mut l = mini_with_solution();
        l.steps[1].solution = l.steps[2].solution.clone();
        assert!(has(&validate(&l), "L342"));
        let mut l = mini_with_solution();
        l.steps[2].solution[0].name = "v_th".into();
        assert!(has(&validate(&l), "L343"));
        let mut l = mini_with_solution();
        let dup = l.steps[2].solution[0].clone();
        l.steps[2].solution.push(dup);
        assert!(has(&validate(&l), "L343"));
        let mut l = mini_with_solution();
        l.steps[2].solution[0].value = 900.0;
        assert!(has(&validate(&l), "L344"));
    }

    #[test]
    fn l345_demo_order() {
        let mut l = mini_lesson();
        l.steps[2].demo = vec![
            DemoCue { at_ms: 100.0, action: DemoAction::Fit },
            DemoCue { at_ms: 50.0, action: DemoAction::Fit },
        ];
        assert!(has(&validate(&l), "L345"));
        let mut l = mini_lesson();
        l.steps[2].demo = vec![DemoCue { at_ms: -1.0, action: DemoAction::Fit }];
        assert!(has(&validate(&l), "L345"));
    }

    #[test]
    fn l346_demo_actions() {
        let bad = |a: DemoAction| {
            let mut l = mini_lesson();
            l.steps[2].demo = vec![DemoCue { at_ms: 0.0, action: a }];
            has(&validate(&l), "L346")
        };
        assert!(bad(DemoAction::Select { pop: "zz".into() }));
        assert!(bad(DemoAction::Probe { pop: "a".into(), neuron: 5 }));
        assert!(bad(DemoAction::SetParam { pop: "a".into(), name: "v_th".into(), value: 1.0 }));
        assert!(bad(DemoAction::Say { text: " ".into() }));
        assert!(bad(DemoAction::Zoom { factor: 0.0 }));
        assert!(bad(DemoAction::Speed { slider: 1.5 }));
        assert!(!bad(DemoAction::Speed { slider: 0.5 }));
    }

    #[test]
    fn l408_unknown_param() {
        let mut l = mini_lesson();
        l.steps[2].demo = vec![DemoCue { at_ms: 0.0, action: DemoAction::SetParam { pop: "a".into(), name: "i_e".into(), value: 1.0 } }];
        assert!(!has(&validate_with_components(&l, &[lif_like(Kind::Neuron, true, 1000.0)]), "L408"));
        let mut c = lif_like(Kind::Neuron, true, 1000.0);
        c.params[0].name = "other".into();
        assert!(has(&validate_with_components(&l, &[c]), "L408"));
    }

    #[test]
    fn error_display() {
        let mut l = mini_lesson();
        l.steps[1].id = "p".into();
        let errs = validate(&l);
        let e = errs.iter().find(|e| e.code == "L302").expect("L302");
        assert_eq!(e.to_string(), "[L302] step p: duplicate step id");
        let text = serde_json::to_string(&l).unwrap();
        let msg = Lesson::from_json(&text).unwrap_err().to_string();
        assert!(msg.contains("[L302] step p: duplicate step id"), "{msg}");
    }
}
