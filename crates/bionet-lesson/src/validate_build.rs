//! Validation of the building extensions (E1 build slots, E2 free build and solution network, E3 role match,
//! E4 structure conditions, E6 labels and texts). Codes L5xx:
//!
//! | code | rule |
//! |---|---|
//! | L501 | a build slot names an unknown pop or projection |
//! | L502 | an element is a build slot of more than one step, or twice in one step |
//! | L503 | a built projection connects a pop that is built in a later step |
//! | L504 | a step with build slots or free build also has a sweep |
//! | L505 | free_build: empty or unlisted `allow`, or `max_pops` below the lesson's pop count |
//! | L506 | solution_network: no free-build step, a lesson pop or projection missing or changed, unlisted component, unknown or duplicate id |
//! | L507 | labels: unknown key, empty text, scale not finite and non-zero |
//! | L508 | empty `say` or `under_the_hood` |
//! | L509 | pop_any: also pop/proj, a neuron list, a non-spike metric, an unlisted component or an unknown excluded pop |
//! | L510 | structure condition: unknown pop id, unlisted component, min_len 0 |
//! | L511 | live: not a graded step, window not > 0, `run_ms` differs, a sweep / protocol / step dt, or a condition that is not a spike count, rate or regularity (or a structure condition) |
//! | L512 | choose: not on a reflection, bad for_step, labels, checks; a pick's solution with unlisted components, duplicate or unknown ids |
use crate::build::{BuildSlot, PopMatch};
use crate::ext::*;
use crate::format::*;
use crate::validate::Errs;
use std::collections::BTreeSet;

fn step_at(i: usize, s: &Step) -> String {
    format!("step {}", if s.id.trim().is_empty() { format!("#{i}") } else { s.id.clone() })
}

fn has_pop(lesson: &Lesson, id: &str) -> bool {
    lesson.network.pops.iter().any(|p| p.id == id)
}

fn has_proj(lesson: &Lesson, id: &str) -> bool {
    lesson.network.projs.iter().any(|q| q.id == id)
}

pub(crate) fn structural(lesson: &Lesson, e: &mut Errs) {
    build_slots(lesson, e);
    solution_network(lesson, e);
    labels(lesson, e);
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = step_at(i, s);
        let at = at.as_str();
        if (!s.build.is_empty() || s.free_build.is_some()) && s.sweep.is_some() {
            e.push("L504", at, "a step where the student builds cannot also sweep a parameter");
        }
        if let Some(fb) = &s.free_build {
            if fb.allow.is_empty() || fb.allow.iter().any(|c| !lesson.components.contains(c)) {
                e.push("L505", at, "free_build.allow must list at least one part, each listed in lesson.components");
            }
            if fb.max_pops.is_some_and(|m| (m as usize) < lesson.network.pops.len()) {
                e.push("L505", at, format!("free_build.max_pops is below the lesson's {} pops", lesson.network.pops.len()));
            }
        }
        if s.under_the_hood.as_deref().is_some_and(|t| t.trim().is_empty()) {
            e.push("L508", at, "under_the_hood must not be empty");
        }
        let body_says: Vec<Option<&str>> = match &s.body {
            StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => {
                conditions.iter().map(|c| c.say.as_deref()).collect()
            }
            _ => vec![],
        };
        if body_says.into_iter().chain(s.extra_conditions.iter().map(|c| c.say())).flatten().any(|t| t.trim().is_empty()) {
            e.push("L508", at, "say must not be empty");
        }
        for c in &s.extra_conditions {
            structure_condition(lesson, e, at, c);
        }
        if let Some(l) = &s.live {
            live_rules(s, l, e, at);
        }
        if let Some(c) = &s.choose {
            choose_rules(lesson, i, c, e, at);
        }
    }
}

fn choose_rules(lesson: &Lesson, i: usize, c: &crate::format::Choose, e: &mut Errs, at: &str) {
    let mut bad = |msg: String| e.push("L512", at, format!("choose: {msg}"));
    if !matches!(lesson.steps[i].body, StepBody::Reflection { .. }) {
        bad("only on a reflection step".into());
    }
    let target = lesson.steps.iter().position(|s| s.id == c.for_step);
    if !target.is_some_and(|k| k > i && matches!(lesson.steps[k].body, StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. })) {
        bad(format!("for_step '{}' must be a later manipulation, challenge or checkpoint step", c.for_step));
    }
    let mut labels = BTreeSet::new();
    if c.prompt.trim().is_empty() || c.options.len() < 2 || c.options.iter().any(|o| o.label.trim().is_empty() || !labels.insert(o.label.trim())) {
        bad("needs a prompt and at least two options with different, non-empty labels".into());
    }
    for x in c.options.iter().flat_map(|o| &o.checks) {
        if x.say().is_none_or(|t| t.trim().is_empty()) {
            bad(format!("{}: a check needs a say", x.describe()));
        }
        if let XCondition::Behaviour { neurons, .. } = x {
            if neurons.ids().is_empty() {
                bad("a behaviour check names its neuron components".into());
            }
        }
    }
    for x in c.options.iter().flat_map(|o| &o.checks) {
        structure_condition(lesson, e, at, x);
    }
    for o in &c.options {
        option_solution(lesson, o, e, at);
    }
}

/// A pick's example circuit uses the lesson's components, unique ids, links between its own parts and positions
/// for its own parts only.
fn option_solution(lesson: &Lesson, o: &ChooseOption, e: &mut Errs, at: &str) {
    let Some(sol) = &o.solution else {
        if !o.layout.is_empty() {
            e.push("L512", at, format!("choose: '{}' has a layout but no solution", o.label));
        }
        return;
    };
    let mut bad = |msg: String| e.push("L512", at, format!("choose: '{}' solution: {msg}", o.label));
    let mut ids = BTreeSet::new();
    for p in &sol.pops {
        if !ids.insert(p.id.as_str()) {
            bad(format!("duplicate id '{}'", p.id));
        }
        if !lesson.components.contains(&p.component) {
            bad(format!("'{}' uses '{}', which lesson.components does not list", p.id, p.component));
        }
    }
    for q in &sol.projs {
        if !lesson.components.contains(&q.synapse) {
            bad(format!("'{}' uses '{}', which lesson.components does not list", q.id, q.synapse));
        }
        if !ids.contains(q.pre.as_str()) || !ids.contains(q.post.as_str()) {
            bad(format!("'{}' links an unknown part", q.id));
        }
    }
    for k in o.layout.keys().filter(|k| !ids.contains(k.as_str())) {
        bad(format!("layout names '{k}', which is not one of its parts"));
    }
}

/// Metrics a live window can grade: they read spikes only and need no absolute time.
fn live_metric(m: XMetric) -> bool {
    matches!(m, XMetric::MeanRate | XMetric::SpikeCount | XMetric::IsiCv | XMetric::IsiMean | XMetric::ActiveFraction)
}

fn live_rules(s: &Step, l: &crate::build::LiveCheck, e: &mut Errs, at: &str) {
    let mut bad = |msg: &str| e.push("L511", at, format!("live: {msg}"));
    let body = match &s.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => conditions,
        _ => return bad("only manipulation, challenge and checkpoint steps"),
    };
    if !(l.window_ms.is_finite() && l.window_ms > 0.0) {
        bad("window_ms must be finite and > 0");
    }
    if s.run_ms.is_some_and(|r| r != l.window_ms) {
        bad("run_ms must equal window_ms (or be left out)");
    }
    if s.sweep.is_some() || !s.protocol.is_empty() || s.dt_ms.is_some() {
        bad("no sweep, protocol or step dt");
    }
    let simple = |m: Metric| matches!(m, Metric::MeanRate | Metric::SpikeCount | Metric::IsiCv);
    let extra_ok = s.extra_conditions.iter().all(|c| {
        c.is_structure() || (matches!(c, XCondition::Metric { .. } | XCondition::Ratio { .. } | XCondition::Difference { .. }) && c.queries().iter().all(|q| live_metric(q.metric)))
    });
    if !body.iter().all(|c| simple(c.query.metric)) || !extra_ok {
        bad("conditions must be spike counts, rates or regularity (or structure)");
    }
}

fn build_slots(lesson: &Lesson, e: &mut Errs) {
    let mut seen = BTreeSet::new();
    let mut built_by: Vec<(&str, usize)> = Vec::new();
    for (i, s) in lesson.steps.iter().enumerate() {
        for b in &s.build {
            if let BuildSlot::Pop(id) = b {
                built_by.push((id, i));
            }
        }
    }
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = step_at(i, s);
        for b in &s.build {
            let known = match b {
                BuildSlot::Pop(id) => has_pop(lesson, id),
                BuildSlot::Proj(id) => has_proj(lesson, id),
            };
            if !known {
                e.push("L501", &at, format!("build names unknown {} '{}'", if matches!(b, BuildSlot::Pop(_)) { "population" } else { "projection" }, b.id()));
            }
            if !seen.insert(b.clone()) {
                e.push("L502", &at, format!("'{}' is built more than once", b.id()));
            }
            if let BuildSlot::Proj(id) = b {
                let Some(q) = lesson.network.projs.iter().find(|q| q.id == *id) else { continue };
                for end in [&q.pre, &q.post] {
                    if built_by.iter().any(|(p, k)| *p == end.as_str() && *k > i) {
                        e.push("L503", &at, format!("projection '{id}' connects '{end}', which is built in a later step"));
                    }
                }
            }
        }
    }
}

fn solution_network(lesson: &Lesson, e: &mut Errs) {
    let Some(sol) = &lesson.solution_network else { return };
    let at = "solution_network";
    if !lesson.steps.iter().any(|s| s.free_build.is_some()) {
        e.push("L506", at, "solution_network needs a free_build step");
    }
    let mut ids = BTreeSet::new();
    for p in &sol.pops {
        if !ids.insert(p.id.as_str()) {
            e.push("L506", at, format!("duplicate population id '{}'", p.id));
        }
        if !lesson.components.contains(&p.component) {
            e.push("L506", at, format!("population '{}' uses component '{}' not listed in lesson.components", p.id, p.component));
        }
    }
    for p in &lesson.network.pops {
        if !sol.pops.iter().any(|s| s.id == p.id && s.component == p.component && s.size == p.size) {
            e.push("L506", at, format!("lesson population '{}' is missing or has another component or size", p.id));
        }
    }
    let mut jids = BTreeSet::new();
    for q in &sol.projs {
        if !jids.insert(q.id.as_str()) || ids.contains(q.id.as_str()) {
            e.push("L506", at, format!("duplicate id '{}'", q.id));
        }
        if !lesson.components.contains(&q.synapse) {
            e.push("L506", at, format!("projection '{}' uses synapse '{}' not listed in lesson.components", q.id, q.synapse));
        }
        if !ids.contains(q.pre.as_str()) || !ids.contains(q.post.as_str()) {
            e.push("L506", at, format!("projection '{}' refers to an unknown population", q.id));
        }
    }
    for q in &lesson.network.projs {
        if !sol.projs.iter().any(|s| s.id == q.id && s.pre == q.pre && s.post == q.post && s.synapse == q.synapse) {
            e.push("L506", at, format!("lesson projection '{}' is missing or connects other pops", q.id));
        }
    }
}

fn labels(lesson: &Lesson, e: &mut Errs) {
    for (k, l) in &lesson.labels {
        let known = match k.split_once('.') {
            None => has_pop(lesson, k),
            Some((owner, name)) => !name.is_empty() && (has_pop(lesson, owner) || has_proj(lesson, owner)),
        };
        if !known {
            e.push("L507", "labels", format!("'{k}' is neither a population nor '<pop or proj>.<param>'"));
        }
        if l.text.trim().is_empty() {
            e.push("L507", "labels", format!("'{k}': text must not be empty"));
        }
        if l.scale.is_some_and(|s| !(s.is_finite() && s != 0.0)) {
            e.push("L507", "labels", format!("'{k}': scale must be finite and non-zero"));
        }
    }
}

fn matcher(lesson: &Lesson, e: &mut Errs, at: &str, m: &PopMatch) {
    match m {
        PopMatch::Id(id) if !has_pop(lesson, id) => e.push("L510", at, format!("structure condition names unknown population '{id}'")),
        PopMatch::Component(c) if c.component.ids().iter().any(|x| !lesson.components.contains(x)) => {
            e.push("L510", at, format!("structure condition matches component '{}' not listed in lesson.components", c.component))
        }
        PopMatch::Component(c) => {
            if let Some(bad) = c.exclude.iter().find(|x| !has_pop(lesson, x)) {
                e.push("L510", at, format!("structure condition excludes unknown population '{bad}'"));
            }
        }
        _ => {}
    }
}

fn structure_condition(lesson: &Lesson, e: &mut Errs, at: &str, c: &XCondition) {
    match c {
        XCondition::HasProj { pre, post, .. } => {
            matcher(lesson, e, at, pre);
            matcher(lesson, e, at, post);
        }
        XCondition::PathExists { from, to, min_len, .. } => {
            matcher(lesson, e, at, from);
            matcher(lesson, e, at, to);
            if *min_len == Some(0) {
                e.push("L510", at, "path_exists: min_len must be at least 1");
            }
        }
        XCondition::CountPops { component, exclude, .. } => {
            matcher(lesson, e, at, &PopMatch::Component(crate::build::ComponentMatch { component: component.as_str().into(), exclude: exclude.clone() }));
        }
        _ => {}
    }
}

/// Rules of a role-matched query (called by the extension validator instead of its pop/proj rules).
pub(crate) fn role_query(lesson: &Lesson, e: &mut Errs, at: &str, q: &XQuery, run: f64) {
    let Some(m) = &q.pop_any else { return };
    let d = q.describe();
    let mut bad = |msg: String| e.push("L509", at, format!("{d}: {msg}"));
    if q.pop.is_some() || q.proj.is_some() {
        bad("pop_any replaces pop and proj".into());
    }
    if q.neurons.is_some() {
        bad("a role match takes no neuron list".into());
    }
    if !q.metric.is_spike() || q.state.is_some() || q.index.is_some() {
        bad("a role match takes spike metrics only (no spike_time index, no state)".into());
    }
    if m.component.ids().iter().any(|x| !lesson.components.contains(x)) {
        bad(format!("component '{}' is not listed in lesson.components", m.component));
    }
    if let Some(x) = m.exclude.iter().find(|x| !has_pop(lesson, x)) {
        bad(format!("excludes unknown population '{x}'"));
    }
    match q.window {
        Some(w) if w.t_start_ms >= 0.0 && w.t_end_ms > w.t_start_ms && w.t_end_ms <= run + crate::validate::EPS => {}
        _ => e.push("L363", at, format!("{d}: window must satisfy 0 <= start < end <= run length {run} ms")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::build::*;
    use crate::check::{check, Outcome};
    use crate::ext::XCondition;
    use crate::format::*;
    use crate::results::{LessonResults, SimResults};
    use crate::validate::validate;

    /// A lesson with a built projection (step `connect`), a built pop (step `add_rain`) and a free-build challenge.
    pub(crate) const BUILD_LESSON: &str = r#"{
      "schema": 1, "id": "bionet.path.t_build", "title": "Build", "version": "0.1.0", "summary": "s",
      "misconception": {"statement": "m", "why_plausible": "w", "correct_view": "c", "how_attacked": "h"},
      "learning_goals": ["g"], "components": ["bionet.lif", "bionet.poisson", "bionet.exp_cond"], "references": ["r"],
      "network": {"dt_ms": 0.1, "seed": 1,
        "pops": [{"id": "sender", "size": 1, "component": "bionet.lif", "params": [["i_e", 250.0]]},
                 {"id": "listener", "size": 1, "component": "bionet.lif", "params": [["i_e", 0.0]]},
                 {"id": "rain", "size": 10, "component": "bionet.poisson", "params": [["rate", 0.01]]}],
        "projs": [{"id": "s_to_l", "pre": "sender", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
                   "weight": 20.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]},
                  {"id": "rain_to_l", "pre": "rain", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
                   "weight": 1.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]}]},
      "record": {"duration_ms": 100.0, "probes": [{"pop": "listener", "state": "v", "neurons": [0]}]},
      "labels": {"listener": {"text": "Listener"}, "sender.i_e": {"text": "Push", "unit": "pA"}, "rain.rate": {"text": "Rain", "unit": "spikes/s", "scale": 1000.0}},
      "solution_network": {"dt_ms": 0.1, "seed": 1,
        "pops": [{"id": "sender", "size": 1, "component": "bionet.lif", "params": [["i_e", 250.0]]},
                 {"id": "listener", "size": 1, "component": "bionet.lif", "params": [["i_e", 0.0]]},
                 {"id": "rain", "size": 10, "component": "bionet.poisson", "params": [["rate", 0.01]]},
                 {"id": "mine", "size": 1, "component": "bionet.lif", "params": [["i_e", 300.0]]}],
        "projs": [{"id": "s_to_l", "pre": "sender", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
                   "weight": 20.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]},
                  {"id": "rain_to_l", "pre": "rain", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
                   "weight": 1.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]},
                  {"id": "l_to_mine", "pre": "listener", "post": "mine", "synapse": "bionet.exp_cond", "conn": "AllToAll",
                   "weight": 1.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", -80.0]]}]},
      "steps": [
        {"id": "connect", "title": "Connect", "build": [{"proj": "s_to_l"}], "under_the_hood": "g jumps by w",
         "body": {"type": "checkpoint", "on_fail": "f", "explanation": "e",
           "conditions": [{"query": {"metric": "spike_count", "pop": "listener", "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}},
                           "test": {"op": "ge", "value": 1.0}, "say": "The listener fires"}]}},
        {"id": "add_rain", "title": "Rain", "build": [{"pop": "rain"}, {"proj": "rain_to_l"}],
         "body": {"type": "narrative", "text": "Add the rain."}},
        {"id": "free", "title": "Free", "free_build": {"allow": ["bionet.lif", "bionet.exp_cond"], "max_pops": 6},
         "body": {"type": "challenge", "goal": "g", "explanation": "e", "conditions": []},
         "extra_conditions": [
           {"kind": "metric", "query": {"metric": "spike_count", "pop_any": {"component": "bionet.lif", "exclude": ["sender", "listener"]},
                                        "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}}, "test": {"op": "ge", "value": 1.0}, "say": "Your neuron fires"},
           {"kind": "has_proj", "pre": "listener", "post": {"component": "bionet.lif", "exclude": ["sender", "listener"]}, "sign": "inh"},
           {"kind": "path_exists", "from": "sender", "to": {"component": "bionet.lif", "exclude": ["listener"]}, "min_len": 2},
           {"kind": "count_pops", "component": "bionet.lif", "test": {"op": "ge", "value": 3.0}}]}
      ]
    }"#;

    pub(crate) fn build_lesson() -> Lesson {
        Lesson::from_json(BUILD_LESSON).unwrap_or_else(|e| panic!("{e}"))
    }

    fn codes(l: &Lesson) -> Vec<&'static str> {
        validate(l).into_iter().map(|e| e.code).collect()
    }

    #[test]
    fn build_fields_parse_and_round_trip() {
        let l = build_lesson();
        assert_eq!(l.steps[0].build, vec![BuildSlot::Proj("s_to_l".into())]);
        assert_eq!(l.steps[1].build[0], BuildSlot::Pop("rain".into()));
        assert_eq!(l.steps[2].free_build.as_ref().unwrap().max_pops, Some(6));
        assert_eq!(l.steps[0].under_the_hood.as_deref(), Some("g jumps by w"));
        assert_eq!(l.pop_name("listener"), "Listener");
        assert_eq!(l.label("rain.rate").unwrap().scale(), 1000.0);
        assert!(l.is_built_pop("rain") && l.is_built_proj("s_to_l") && !l.is_built_pop("sender"));
        let StepBody::Checkpoint { conditions, .. } = &l.steps[0].body else { panic!() };
        assert_eq!(conditions[0].say.as_deref(), Some("The listener fires"));
        assert_eq!(l.steps[2].extra_conditions[0].say(), Some("Your neuron fires"));
        assert!(l.steps[2].extra_conditions[1..].iter().all(XCondition::is_structure));
        let again = Lesson::from_json(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(again.steps, l.steps);
        assert_eq!(l.playthrough_network(&l.steps[2]).pops.len(), 4);
        assert_eq!(l.playthrough_network(&l.steps[0]).pops.len(), 3);
        // old lessons are written back without the new fields
        let old = Lesson::from_json(include_str!("../../../lessons/01_lif/lesson.json")).unwrap();
        let text = serde_json::to_string(&old).unwrap();
        for f in ["build", "free_build", "labels", "solution_network", "say", "under_the_hood", "pop_any"] {
            assert!(!text.contains(&format!("\"{f}\"")), "{f}");
        }
    }

    #[test]
    fn build_lesson_is_valid() {
        assert!(codes(&build_lesson()).is_empty(), "{:?}", validate(&build_lesson()));
    }

    #[test]
    fn build_rules() {
        let mut l = build_lesson();
        l.steps[0].build.push(BuildSlot::Pop("nobody".into()));
        l.steps[1].build.push(BuildSlot::Proj("s_to_l".into()));
        assert!(codes(&l).contains(&"L501") && codes(&l).contains(&"L502"));
        let mut l = build_lesson();
        l.steps[0].build.push(BuildSlot::Proj("rain_to_l".into()));
        l.steps[1].build.pop();
        assert!(codes(&l).contains(&"L503"), "{:?}", codes(&l));
        let mut l = build_lesson();
        l.steps[2].free_build = Some(FreeBuild { allow: vec!["bionet.adex".into()], max_pops: Some(2) });
        assert_eq!(codes(&l).iter().filter(|c| **c == "L505").count(), 2);
        let mut l = build_lesson();
        l.solution_network.as_mut().unwrap().pops.retain(|p| p.id != "rain");
        assert!(codes(&l).contains(&"L506"));
        let mut l = build_lesson();
        l.steps[2].free_build = None;
        assert!(codes(&l).contains(&"L506"));
        let mut l = build_lesson();
        l.labels.insert("ghost".into(), Label { text: "".into(), unit: None, scale: Some(0.0) });
        assert_eq!(codes(&l).iter().filter(|c| **c == "L507").count(), 3);
        let mut l = build_lesson();
        l.steps[0].under_the_hood = Some(" ".into());
        assert!(codes(&l).contains(&"L508"));
    }

    #[test]
    fn live_rules_and_run_length() {
        let mut l = build_lesson();
        l.steps[0].live = Some(LiveCheck { window_ms: 100.0 });
        assert!(codes(&l).is_empty(), "{:?}", validate(&l));
        assert_eq!(l.run_ms(&l.steps[0]), 100.0);
        l.steps[0].run_ms = Some(50.0);
        l.steps[1].live = Some(LiveCheck { window_ms: 100.0 });
        let StepBody::Checkpoint { conditions, .. } = &mut l.steps[0].body else { panic!() };
        conditions[0].query.metric = Metric::FirstSpikeTime;
        assert_eq!(codes(&l).iter().filter(|c| **c == "L511").count(), 3, "{:?}", validate(&l));
    }

    #[test]
    fn role_and_structure_rules() {
        let mut l = build_lesson();
        let XCondition::Metric { query, .. } = &mut l.steps[2].extra_conditions[0] else { panic!() };
        query.metric = crate::ext::XMetric::TraceMax;
        query.neurons = Some(vec![0]);
        query.pop_any.as_mut().unwrap().exclude.push("nobody".into());
        assert_eq!(codes(&l).iter().filter(|c| **c == "L509").count(), 3, "{:?}", validate(&l));
        let mut l = build_lesson();
        l.steps[2].extra_conditions.push(XCondition::PathExists { from: PopMatch::Id("nobody".into()), to: PopMatch::Id("sender".into()), min_len: Some(0), say: None });
        assert_eq!(codes(&l).iter().filter(|c| **c == "L510").count(), 2);
    }

    fn run_of(net: &bionet_proto::NetworkSpec, spikes: &[(&str, f64)]) -> SimResults {
        let mut r = SimResults { duration_ms: 100.0, ..Default::default() };
        r.params = Lesson::flatten_params(net);
        r.proj_params = Lesson::flatten_proj_params(net);
        r.topology = Some(Topology::of(net));
        for (pop, t) in spikes {
            r.spikes.entry(pop.to_string()).or_default().push((0, *t));
        }
        r
    }

    #[test]
    fn missing_build_element_fails_with_add_first() {
        let l = build_lesson();
        let mut net = l.network.clone();
        net.projs.retain(|q| q.id != "s_to_l");
        net.pops.retain(|p| p.id != "rain");
        net.projs.retain(|q| q.pre != "rain");
        let mut res = LessonResults::default();
        res.runs.insert("connect".into(), run_of(&net, &[]));
        let rep = check(&l, &res);
        let c = &rep.steps[0].conditions;
        assert_eq!(c[0].description, "Add the link from sender to Listener");
        assert!(!c[0].passed);
        assert_eq!(rep.steps[0].outcome, Outcome::Failed);
        // a condition on a pop that is not built yet says so
        let mut l2 = l.clone();
        let StepBody::Checkpoint { conditions, .. } = &mut l2.steps[0].body else { panic!() };
        conditions[0].query.pop = "rain".into();
        let rep = check(&l2, &res);
        assert_eq!(rep.steps[0].conditions.last().unwrap().error.as_deref(), Some("Add the rain first"));
        // built and firing: passes
        let mut res = LessonResults::default();
        res.runs.insert("connect".into(), run_of(&l.network, &[("listener", 30.0)]));
        assert_eq!(check(&l, &res).steps[0].outcome, Outcome::Passed);
    }

    #[test]
    fn free_build_grades_role_matches_and_structure() {
        let l = build_lesson();
        let sol = l.solution_network.clone().unwrap();
        let mut res = LessonResults::default();
        res.runs.insert("free".into(), run_of(&sol, &[("mine", 12.0)]));
        let rep = check(&l, &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Passed, "{:#?}", rep.steps[2]);
        // the student's neuron is silent: the role match fails, the structure still holds
        let mut res = LessonResults::default();
        res.runs.insert("free".into(), run_of(&sol, &[("listener", 12.0)]));
        let rep = check(&l, &res);
        let c = &rep.steps[2].conditions;
        assert!(!c[c.len() - 4].passed && c[c.len() - 3..].iter().all(|c| c.passed), "{c:#?}");
        // nothing built: the role match has no candidate, the structure fails
        let mut res = LessonResults::default();
        res.runs.insert("free".into(), run_of(&l.network, &[]));
        let rep = check(&l, &res);
        let c = &rep.steps[2].conditions;
        assert_eq!(c[c.len() - 4].error.as_deref(), Some("Add a bionet.lif group first"));
        assert!(c[c.len() - 3..].iter().all(|c| !c.passed));
    }
}
