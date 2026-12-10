//! Beginner-facing wording of lesson conditions.
use bionet_lesson::{Condition, CurveCondition, Direction, Lesson, Metric, MetricQuery, PopMatch, Sign, Step, StepBody, Test, XCondition, XMetric, XQuery};

/// Split on blank lines, trimmed, empty paragraphs dropped.
pub fn paragraphs(text: &str) -> Vec<&str> {
    text.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect()
}

fn with_unit(x: f64, unit: &str) -> String {
    if unit.is_empty() {
        format!("{x}")
    } else {
        format!("{x} {unit}")
    }
}

pub fn friendly_test(t: &Test, unit: &str) -> String {
    match t {
        Test::Approx { value, tol } if *tol == 0.0 => format!("exactly {}", with_unit(*value, unit)),
        Test::Approx { value, tol } => format!("about {} (give or take {tol})", with_unit(*value, unit)),
        Test::Lt { value } => format!("less than {}", with_unit(*value, unit)),
        Test::Le { value } => format!("at most {}", with_unit(*value, unit)),
        Test::Gt { value } => format!("more than {}", with_unit(*value, unit)),
        Test::Ge { value } => format!("at least {}", with_unit(*value, unit)),
        Test::Between { lo, hi } => format!("between {lo} and {}", with_unit(*hi, unit)),
        Test::Undefined => "never".to_string(),
    }
}

/// True when a count test reads with a singular noun: "exactly 1 spike", "at most 1 spike" (P3-25).
pub fn singular(t: &Test) -> bool {
    match t {
        Test::Approx { value, tol } => *value == 1.0 && *tol == 0.0,
        Test::Lt { value } | Test::Le { value } | Test::Gt { value } | Test::Ge { value } => *value == 1.0,
        _ => false,
    }
}

/// "1 run", "3 runs" (P3-25).
pub fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// What a unit means, in plain words (review 1, F10): the hover text of a control's unit.
pub fn unit_gloss(unit: &str) -> Option<&'static str> {
    Some(match unit {
        "pA" => "pA (picoampere): a tiny unit of electric current. It says how hard the push is.",
        "nS" => "nS (nanosiemens): how strong a link is. A bigger number lets more charge through.",
        "mV" => "mV (millivolt): a thousandth of a volt. Neurons work with a few tens of mV.",
        "ms" => "ms (millisecond): a thousandth of a second. A spike lasts about 1 ms.",
        "pF" => "pF (picofarad): how big the neuron is. A bigger neuron needs more charge to fill.",
        "spikes/s" => "Spikes per second: how often it fires.",
        "Hz" => "Hz (hertz): times per second.",
        _ => return None,
    })
}

/// How a measured value reads: the kind of number and, for groups, whether it is per neuron or in all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    Rate { each: bool },
    Count { many: bool },
    /// A moment in the run (a spike time): "at 106 ms".
    Moment,
    /// A length of time: "40 ms".
    Time,
    /// A voltage; `rest` is the group's resting voltage, so a small bump reads as a rise above it. `fine` keeps one
    /// decimal (Textbook lessons check voltages to a tenth; path cards use whole mV).
    Voltage { rest: Option<f64>, fine: bool },
    Evenness,
    Plain,
    /// A link's strength at the end of the run, read against the strength it started at (`unit` e.g. "nS").
    Growth { from: f64, unit: &'static str },
    /// A yes/no check (a behaviour): no value to show; a failed run says what is missing instead.
    Verdict,
}

/// One goal or observation line of a step: its text and how its measured value reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub text: String,
    pub measure: Measure,
    /// Once passed, the tick says it all: "The listener stays at rest ✓", not "…: 0 mV above rest".
    pub quiet_pass: bool,
}

/// A group as the student knows it: its lesson label read after a verb ("the twenty neurons", "Neuron A"), its
/// size and whether the name is plural.
struct Group {
    name: String,
    size: u32,
    plural: bool,
}

fn group(l: &Lesson, id: &str, neurons: Option<&Vec<u32>>) -> Group {
    let size = l.network.pops.iter().find(|p| p.id == id).map_or(1, |p| p.size);
    let (name, plural) = match l.label(id) {
        Some(lab) => (bionet_lesson::structure::with_article(&lab.text), lab.text.ends_with('s') && !lab.text.ends_with("ss")),
        None => (id.replace('_', " "), false),
    };
    match neurons {
        Some(n) if n.len() == 1 && size > 1 => Group { name: format!("cell {} of {name}", n[0]), size: 1, plural: false },
        Some(n) if n.len() < size as usize => Group { name: format!("{} cells of {name}", n.len()), size: n.len() as u32, plural: true },
        _ => Group { name, size, plural },
    }
}

fn verb(g: &Group, one: &str, many: &str) -> String {
    format!("{} {}", g.name, if g.plural { many } else { one })
}

fn possessive(g: &Group) -> String {
    if g.plural { format!("{}'", g.name) } else { format!("{}'s", g.name) }
}

/// A time in ms as a student reads it: whole numbers from 10 ms up, one decimal below.
pub fn ms(x: f64) -> String {
    trim(x, if x.abs() >= 10.0 { 0 } else { 1 })
}

fn trim(x: f64, decimals: usize) -> String {
    let s = format!("{x:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

fn window_of(w: &bionet_lesson::Window, run_ms: f64) -> String {
    if w.t_start_ms <= 0.0 && w.t_end_ms >= run_ms {
        String::new()
    } else {
        format!(" (from {} to {} ms)", ms(w.t_start_ms), ms(w.t_end_ms))
    }
}

/// The window of an observation as a student needs it (DN5): rates and gaps measured after a start-up read "after
/// it settles"; other windows are left out.
fn settle_of(w: &bionet_lesson::Window, rate_like: bool) -> &'static str {
    if rate_like && w.t_start_ms > 0.0 {
        " after it settles"
    } else {
        ""
    }
}

fn measure_of(m: Metric, g: &Group) -> Measure {
    match m {
        Metric::MeanRate => Measure::Rate { each: g.size > 1 },
        Metric::SpikeCount => Measure::Count { many: g.size > 1 },
        Metric::IsiCv => Measure::Evenness,
        Metric::FirstSpikeTime => Measure::Moment,
        Metric::VMax => Measure::Voltage { rest: None, fine: true },
    }
}

/// How the value of a lesson query reads; a voltage knows the group's resting voltage.
fn query_measure(l: &Lesson, q: &MetricQuery) -> Measure {
    match measure_of(q.metric, &group(l, &q.pop, q.neurons.as_ref())) {
        Measure::Voltage { .. } => Measure::Voltage { rest: rest_of(l, &q.pop), fine: !l.id.starts_with("bionet.path.") },
        m => m,
    }
}

fn rest_of(l: &Lesson, pop: &str) -> Option<f64> {
    l.network.pops.iter().find(|p| p.id == pop)?.params.iter().find(|(n, _)| n == "v_rest").map(|(_, v)| *v)
}

/// A rise above rest this small reads as a bump ("0.8 mV above rest"), not as a level.
const BUMP_MV: f64 = 3.0;

fn xmeasure_of(m: XMetric, many: bool) -> Measure {
    match m {
        XMetric::MeanRate => Measure::Rate { each: many },
        XMetric::SpikeCount => Measure::Count { many },
        XMetric::IsiCv => Measure::Evenness,
        XMetric::TraceMax | XMetric::TraceMin | XMetric::TraceMean | XMetric::TraceFirst | XMetric::TraceLast | XMetric::TraceAt => Measure::Plain,
        XMetric::IsiMean | XMetric::CrossingPeriod => Measure::Time,
        m if m.unit() == "ms" => Measure::Moment,
        _ => Measure::Plain,
    }
}

/// A measured value in words and whole numbers (DN5): "39 times a second each", "780 spikes in all", "uneven gaps",
/// "\u{2212}50 mV", "0.8 mV above rest".
pub fn value_words(m: Measure, x: f64) -> String {
    match m {
        Measure::Rate { .. } if x <= 0.0 => "no spikes".into(),
        Measure::Rate { each } if x < 0.5 => format!("less than once a second{}", if each { " each" } else { "" }),
        Measure::Rate { each } => format!("{} times a second{}", trim(x, 0), if each { " each" } else { "" }),
        Measure::Count { many } => match x.round() as i64 {
            0 => "no spikes".into(),
            1 if !many => "1 spike".into(),
            n => format!("{n} spikes{}", if many { " in all" } else { "" }),
        },
        Measure::Moment => format!("at {} ms", ms(x)),
        Measure::Time => format!("{} ms", ms(x)),
        Measure::Voltage { rest: Some(r), fine: false } if (0.0..BUMP_MV).contains(&(x - r)) => format!("{} mV above rest", trim(x - r, 1)),
        Measure::Voltage { fine, .. } => format!("{} mV", trim(x, if fine { 1 } else { 0 }).replace('-', "\u{2212}")),
        Measure::Evenness if x < 0.1 => "even gaps".into(),
        Measure::Evenness if x < 0.4 => "fairly even gaps".into(),
        Measure::Evenness => "uneven gaps".into(),
        Measure::Plain if x != 0.0 && (x.abs() < 0.01 || x.abs() >= 1e5) => format!("{x:.2e}"),
        Measure::Plain => trim(x, 2),
        Measure::Growth { from, unit } => growth_words(from, x, unit),
        Measure::Verdict => String::new(),
    }
}

/// "grew from 0.3 to about 4 nS", "shrank from 0.3 to about 0.1 nS", "stayed at 0.3 nS".
fn growth_words(from: f64, to: f64, unit: &str) -> String {
    let about = |x: f64| trim(x, if x.abs() >= 2.0 { 0 } else { 1 });
    let unit = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    match to - from {
        d if d > 0.05 * from.abs().max(0.01) => format!("grew from {} to about {}{unit}", trim(from, 2), about(to)),
        d if d < -0.05 * from.abs().max(0.01) => format!("shrank from {} to about {}{unit}", trim(from, 2), about(to)),
        _ => format!("stayed at {}{unit}", trim(from, 2)),
    }
}

/// The line a checkpoint card shows before its run (DN13): the lesson's story of what to watch, else a generic one.
pub fn watch_line(watch: Option<&str>) -> &str {
    watch.unwrap_or("Run it and watch the Scope: nothing to change here, just see what happens.")
}

/// What a missing value means: no spike to time, too few spikes for gaps.
fn no_value(m: Measure) -> &'static str {
    match m {
        Measure::Moment => "no spike",
        Measure::Evenness => "too few spikes to tell",
        _ => "nothing to measure",
    }
}

/// The line of a goal (DN5). Before a run a check shows its text and an observation nothing (None). After it, an
/// observation reads "<what>: <value>"; a passed check its text, with the value unless the text already says it; a
/// failed one its text and "Not yet: <value>".
pub fn result_line(g: &Goal, measured: Option<Option<f64>>, observation: bool, passed: Option<bool>) -> Option<String> {
    let value = match measured {
        _ if g.measure == Measure::Verdict => return Some(g.text.clone()),
        None if observation => return None,
        None => return Some(g.text.clone()),
        Some(Some(x)) => value_words(g.measure, x),
        Some(None) => no_value(g.measure).to_string(),
    };
    let number = value.split(' ').find(|w| w.chars().any(|c| c.is_ascii_digit()));
    let said = number.is_some_and(|n| g.text.split(|c: char| !(c.is_ascii_digit() || c == '.')).any(|w| w == n));
    Some(match (observation, passed) {
        _ if matches!(g.measure, Measure::Growth { .. }) => format!("{} {value}", g.text),
        (true, _) => format!("{}: {value}", g.text),
        (false, Some(false)) => format!("{}. Not yet: {value}", g.text.trim_end_matches('.')),
        (false, Some(true)) if g.quiet_pass => g.text.clone(),
        (false, _) if said => g.text.clone(),
        (false, _) => format!("{}: {value}", g.text),
    })
}

/// What a query measures, without any test: used when only the measured value is shown.
pub fn friendly_query(l: &Lesson, q: &MetricQuery) -> String {
    let g = group(l, &q.pop, q.neurons.as_ref());
    let win = settle_of(&q.window, matches!(q.metric, Metric::MeanRate | Metric::IsiCv));
    capital(match q.metric {
        Metric::MeanRate => format!("how often {}{win}", verb(&g, "fires", "fire")),
        Metric::SpikeCount => format!("how many spikes {}{win}", verb(&g, "makes", "make")),
        Metric::FirstSpikeTime => format!("when {} first{win}", verb(&g, "fires", "fire")),
        Metric::IsiCv => format!("the gaps between {} spikes{win}", possessive(&g)),
        Metric::VMax => format!("{} highest voltage{win}", possessive(&g)),
    })
}

pub fn friendly_condition(l: &Lesson, c: &Condition) -> String {
    let q = &c.query;
    let (g, win) = (group(l, &q.pop, q.neurons.as_ref()), window_of(&q.window, l.record.duration_ms));
    capital(match q.metric {
        Metric::MeanRate => format!("{} {} times a second{win}", verb(&g, "fires", "fire"), friendly_test(&c.test, "")),
        Metric::SpikeCount => format!("{} {} {}{win}", verb(&g, "makes", "make"), friendly_test(&c.test, ""), if singular(&c.test) { "spike" } else { "spikes" }),
        Metric::FirstSpikeTime if c.test == Test::Undefined => format!("{} never {}{win}", g.name, if g.plural { "fire" } else { "fires" }),
        Metric::FirstSpikeTime => format!("{} first at {}{win}", verb(&g, "fires", "fire"), friendly_test(&c.test, "ms")),
        Metric::IsiCv => format!("the unevenness of the gaps between {} spikes is {}{win}", possessive(&g), friendly_test(&c.test, "")),
        Metric::VMax => format!("{} highest voltage is {}{win}", possessive(&g), friendly_test(&c.test, "mV")),
    })
}

fn xgroup(l: &Lesson, q: &XQuery) -> Group {
    if let Some(m) = &q.pop_any {
        return Group { name: format!("one of your {} groups", components_words(&m.component)), size: 1, plural: false };
    }
    match &q.pop {
        Some(p) => group(l, p, q.neurons.as_ref()),
        None => {
            let t = q.target().to_string();
            match &q.neurons {
                Some(n) if n.len() == 1 => Group { name: format!("{t} synapse {}", n[0]), size: 1, plural: false },
                Some(n) => Group { name: format!("{t} synapses {}", n.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")), size: n.len() as u32, plural: true },
                None => Group { name: t, size: 1, plural: false },
            }
        }
    }
}

fn xwindow(l: &Lesson, q: &XQuery) -> String {
    q.window.map_or_else(String::new, |w| window_of(&w, l.record.duration_ms))
}

/// What an extended query measures, without a test.
pub fn friendly_xquery(l: &Lesson, q: &XQuery) -> String {
    let (g, win, st) = (xgroup(l, q), xwindow(l, q), q.state_or_default());
    let w = &g.name;
    let s = match q.metric {
        XMetric::MeanRate => format!("how often {}", verb(&g, "fires", "fire")),
        XMetric::SpikeCount => format!("how many spikes {}", verb(&g, "makes", "make")),
        XMetric::IsiCv => format!("the gaps between {} spikes", possessive(&g)),
        XMetric::FirstSpikeTime => format!("when {} first", verb(&g, "fires", "fire")),
        XMetric::IsiMean => format!("the average time between {} spikes", possessive(&g)),
        XMetric::SpikeTime => format!("when {} spike number {}", verb(&g, "fires", "fire"), q.index.unwrap_or(0) + 1),
        XMetric::LastSpikeTime => format!("when {} last", verb(&g, "fires", "fire")),
        XMetric::ActiveFraction => format!("the share of {w} that fires at least once"),
        XMetric::TraceMax => format!("the highest {st} of {w}"),
        XMetric::TraceMin => format!("the lowest {st} of {w}"),
        XMetric::TraceMean => format!("the average {st} of {w}"),
        XMetric::TraceFirst => format!("the first {st} of {w}"),
        XMetric::TraceLast => format!("the final {st} of {w}"),
        XMetric::TraceAt => format!("{st} of {w} at {} ms", ms(q.t_ms.unwrap_or(0.0))),
        XMetric::FracIn => format!("the share of {w} whose final {st} ends in the marked ranges"),
        XMetric::CrossingTime => format!("when {st} of {w} first rises through {}", q.level.unwrap_or(0.0)),
        XMetric::CrossingCount => format!("how often {st} of {w} rises through {}", q.level.unwrap_or(0.0)),
        XMetric::CrossingPeriod => format!("the time between rises of {st} of {w} through {}", q.level.unwrap_or(0.0)),
        XMetric::CrossingVelocity => format!("the speed of the wave along {w}"),
        _ => q.describe(),
    };
    format!("{s}{win}")
}

fn capital(s: String) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// An extended condition in beginner words.
pub fn friendly_xcondition(l: &Lesson, c: &XCondition) -> String {
    match c {
        XCondition::Metric { query, test, .. } => capital(format!("{} is {}", friendly_xquery(l, query), friendly_test(test, query.metric.unit()))),
        XCondition::Ratio { num, den, test, .. } => capital(format!("{} divided by {} is {}", friendly_xquery(l, num), friendly_xquery(l, den), friendly_test(test, ""))),
        XCondition::Difference { a, b, test, .. } => capital(format!("{} minus {} is {}", friendly_xquery(l, a), friendly_xquery(l, b), friendly_test(test, a.metric.unit()))),
        XCondition::Reference { trace, csv, test, .. } => {
            let file = csv.rsplit('/').next().unwrap_or(csv);
            format!("The largest gap between {}'s {} and the published curve ({file}) is {}", trace.target(), trace.state, friendly_test(test, ""))
        }
        XCondition::HasProj { pre, post, sign, .. } => {
            let kind = match sign {
                Sign::Exc => "An Excite link",
                Sign::Inh => "An Inhibit link (a brake)",
                Sign::Any => "A link",
            };
            format!("{kind} from {} to {}", friendly_match(l, pre), friendly_match(l, post))
        }
        XCondition::PathExists { from, to, min_len, .. } => match min_len.unwrap_or(1) {
            1 => format!("A path of links from {} to {}", friendly_match(l, from), friendly_match(l, to)),
            n => format!("A chain of at least {n} links from {} to {}", friendly_match(l, from), friendly_match(l, to)),
        },
        XCondition::CountPops { component, test, .. } => format!("The number of {} groups is {}", short_component(component), friendly_test(test, "")),
        _ => c.describe(),
    }
}

/// "neuron" for "bionet.lif", the shelf name of the other built-in parts, the component's short name otherwise.
fn short_component(id: &str) -> String {
    match id {
        "bionet.lif" => "Neuron".to_string(),
        "bionet.adaptive_lif" => "Tiring neuron".to_string(),
        "bionet.poisson" => "Random spikes".to_string(),
        "bionet.regular_input" => "Steady beat".to_string(),
        "bionet.single_spike" => "One spike".to_string(),
        other => other.rsplit('.').next().unwrap_or(other).replace('_', " "),
    }
}

fn components_words(c: &bionet_lesson::Components) -> String {
    c.ids().iter().map(|id| short_component(id)).collect::<Vec<_>>().join(" or ")
}

fn friendly_match(l: &Lesson, m: &PopMatch) -> String {
    match m {
        PopMatch::Id(id) => bionet_lesson::structure::with_article(l.pop_name(id)),
        PopMatch::Component(c) => format!("one of your {} groups", components_words(&c.component)),
    }
}

/// A condition's student text: its `say` (E6), else the beginner wording.
pub fn say_condition(l: &Lesson, c: &Condition) -> String {
    c.say.clone().unwrap_or_else(|| friendly_condition(l, c))
}

/// An extended condition's student text: its `say` (E6), else the beginner wording.
pub fn say_xcondition(l: &Lesson, c: &XCondition) -> String {
    c.say().map_or_else(|| friendly_xcondition(l, c), str::to_string)
}

/// A condition on a sweep curve in beginner words.
pub fn friendly_curve(c: &CurveCondition) -> String {
    let t = |x: &Test| friendly_test(x, "");
    match c {
        CurveCondition::CrossingX { level, test } => format!("The curve first reaches {level} at {}", t(test)),
        CurveCondition::FirstAbove { level, test } => format!("The first point above {level} is at {}", t(test)),
        CurveCondition::YAt { x, test } => format!("At {x} the curve is {}", t(test)),
        CurveCondition::YMax { test } => format!("The highest point of the curve is {}", t(test)),
        CurveCondition::YMin { test } => format!("The lowest point of the curve is {}", t(test)),
        CurveCondition::XAtMax { test } => format!("The curve peaks at {}", t(test)),
        CurveCondition::Slope { x_from, x_to, test } => format!("The slope of the curve from {x_from} to {x_to} is {}", t(test)),
        CurveCondition::Monotonic { direction, test } => {
            let d = if *direction == Direction::Increasing { "rises" } else { "falls" };
            if *test == (Test::Le { value: 0.0 }) {
                format!("The curve {d} at every step")
            } else {
                format!("The number of steps where the curve does not {} is {}", if d == "rises" { "rise" } else { "fall" }, t(test))
            }
        }
        CurveCondition::MaxDev { test, .. } => format!("The largest gap to the expected values is {}", t(test)),
        CurveCondition::ReferenceCurve { csv, test, .. } => format!("The largest gap to the published curve ({}) is {}", csv.rsplit('/').next().unwrap_or(csv), t(test)),
        _ => c.describe(),
    }
}

fn xcondition_measure(c: &XCondition, xgoal: impl Fn(Option<&XQuery>) -> Measure) -> Measure {
    match c {
        XCondition::Behaviour { .. } => Measure::Verdict,
        c if c.is_structure() => Measure::Plain,
        XCondition::Difference { a, .. } if xmeasure_of(a.metric, false) == Measure::Moment => Measure::Time,
        XCondition::Ratio { .. } => Measure::Plain,
        c => xgoal(c.queries().first().copied()),
    }
}

/// The goals of a step in the order of its live marks (`run::n_live_of`), in the lesson's words.
pub fn goal_texts(l: &Lesson, step: &Step) -> Vec<Goal> {
    let goal = |text: String, measure: Measure| Goal { text, measure, quiet_pass: false };
    if let Some(sw) = &step.sweep {
        if matches!(step.body, StepBody::Prediction { .. }) {
            return vec![];
        }
        return sw.conditions.iter().map(|c| goal(friendly_curve(c), Measure::Plain)).collect();
    }
    let xmany = |q: &XQuery| q.pop.as_ref().is_some_and(|p| group(l, p, q.neurons.as_ref()).size > 1);
    let xgoal = |q: Option<&XQuery>| q.map_or(Measure::Plain, |q| xmeasure_of(q.metric, xmany(q)));
    match &step.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => conditions
            .iter()
            .map(|c| Goal { quiet_pass: quiet_pass(l, c), ..goal(say_condition(l, c), query_measure(l, &c.query)) })
            .chain(step.extra_conditions.iter().map(|c| Goal { quiet_pass: quiet_xpass(c), ..goal(say_xcondition(l, c), xcondition_measure(c, xgoal)) }))
            .collect(),
        StepBody::Prediction { observe, .. } => observe
            .iter()
            .map(|q| goal(friendly_query(l, q), query_measure(l, q)))
            .chain(step.extra_observe.iter().map(|q| strength_goal(l, step, q).unwrap_or_else(|| goal(capital(friendly_xquery(l, q)), xgoal(Some(q))))))
            .collect(),
        _ => vec![],
    }
}

/// A check whose measured value adds nothing to its tick: at least one spike, or a voltage that stays at rest.
fn quiet_pass(l: &Lesson, c: &Condition) -> bool {
    match (c.query.metric, &c.test) {
        (Metric::SpikeCount, t) => at_least_one(t),
        (Metric::VMax, Test::Approx { value, .. }) => rest_of(l, &c.query.pop).is_some_and(|r| (r - value).abs() < 0.01),
        _ => false,
    }
}

/// An extended check that only asks for a spike: "One of your neurons fires ✓".
fn quiet_xpass(c: &XCondition) -> bool {
    match c {
        XCondition::Metric { query, test, .. } if query.metric == XMetric::SpikeCount => at_least_one(test),
        _ => false,
    }
}

fn at_least_one(t: &Test) -> bool {
    matches!(t, Test::Ge { value } if *value <= 1.0) || matches!(t, Test::Gt { value } if *value < 1.0)
}

/// An observation of a link's final strength (`trace_last` of its `w`) reads as how the link changed from the
/// strength it started the run with: "The Learn link grew from 0.3 to about 4 nS".
fn strength_goal(l: &Lesson, step: &Step, q: &XQuery) -> Option<Goal> {
    let id = q.proj.as_deref().filter(|_| q.pop.is_none() && q.metric == XMetric::TraceLast && q.state_or_default() == "w")?;
    let proj = l.network.projs.iter().find(|j| j.id == id)?;
    let from = step.proj_setup.iter().find(|p| p.proj == id && p.name == "weight").map_or(proj.weight, |p| p.value);
    let unit = if proj.synapse.contains("_cond") { "nS" } else if proj.synapse.contains("_curr") { "pA" } else { "" };
    let text = match l.label(id) {
        Some(lab) => capital(bionet_lesson::structure::with_article(&lab.text)),
        None if proj.synapse.contains("stdp") => "The Learn link".to_string(),
        None => "The link".to_string(),
    };
    Some(Goal { text, measure: Measure::Growth { from, unit }, quiet_pass: false })
}

/// Where a lesson sits in the course, from its id (usability C4): `bionet.tutorial.t01_03_speed_limits` -> "1.3".
/// None for extra labs, bosses and other ids.
pub fn course_number(lesson_id: &str) -> Option<String> {
    let s = lesson_id.strip_prefix("bionet.tutorial.").unwrap_or(lesson_id);
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|x| x.iter().all(u8::is_ascii_digit));
    if b.first() != Some(&b't') || b.get(3) != Some(&b'_') || !digits(1..3) || !digits(4..6) || !(b.len() == 6 || b.get(6) == Some(&b'_')) {
        return None;
    }
    Some(format!("{}.{}", s[1..3].parse::<u32>().ok()?, s[4..6].parse::<u32>().ok()?))
}

/// An extra lab (`lessons/*` or a game lab), not a course lesson or a boss.
pub fn is_extra_lab(lesson_id: &str) -> bool {
    lesson_id.starts_with("bionet.lesson.") || (lesson_id.starts_with("bionet.game.") && !lesson_id.starts_with("bionet.game.boss."))
}

/// Overline of the lesson card and the goal card: "TEXTBOOK 1.3" (a Textbook-track lesson, so it does not read like
/// path lesson 1.3), "EXTRA LAB", "BOSS"; other ids "LESSON {fallback}".
pub fn place_overline(lesson_id: &str, fallback: usize) -> String {
    if let Some(n) = course_number(lesson_id) {
        format!("TEXTBOOK {n}")
    } else if lesson_id.starts_with("bionet.game.boss.") {
        "BOSS".to_string()
    } else if is_extra_lab(lesson_id) {
        "EXTRA LAB".to_string()
    } else {
        format!("LESSON {fallback}")
    }
}

/// The same place in sentence case, for the window title and the title bar: "Textbook 1.3", "Extra lab", "Boss";
/// other ids "Lesson {fallback}".
pub fn place_label(lesson_id: &str, fallback: usize) -> String {
    if let Some(n) = course_number(lesson_id) {
        format!("Textbook {n}")
    } else if lesson_id.starts_with("bionet.game.boss.") {
        "Boss".to_string()
    } else if is_extra_lab(lesson_id) {
        "Extra lab".to_string()
    } else {
        format!("Lesson {fallback}")
    }
}

/// The course lesson (short id) each extra lab goes with: the game worlds' `attach_to`; 16_book_ch3_plasticity is
/// not on the world map and goes with its unit-3 entry in meta.json `labs` (backlog 3: one progress picture).
pub const EXTRA_LAB_COURSE: [(&str, &str); 19] = [
    ("bionet.lesson.00_basics", "t00_01_welcome"),
    ("bionet.lesson.01_lif", "t02_05_if_neuron"),
    ("bionet.lesson.02_synapses", "t03_07_shunting"),
    ("bionet.lesson.03_noise", "t02_12_poisson_trains"),
    ("bionet.lesson.04_balance", "t01_05_columns_maps"),
    ("bionet.lesson.05_stdp", "t03_12_stdp_rule"),
    ("bionet.lesson.06_wta", "t01_06_population_code"),
    ("bionet.lesson.10_book_ch2", "t02_11_izh_program_stepsize"),
    ("bionet.lesson.11_book_ch3_synapses", "t03_09_stable_integration"),
    ("bionet.lesson.12_book_ch4_hh", "t04_07_fi_type2"),
    ("bionet.lesson.13_book_ch7_dynamics", "t07_08_fhn_hopf"),
    ("bionet.lesson.14_book_ch5_cable", "t05_12_ap_propagation"),
    ("bionet.lesson.15_book_ch6_compartments", "t06_06_myelinated_axon"),
    ("bionet.lesson.16_book_ch3_plasticity", "t03_12_stdp_rule"),
    ("bionet.lesson.17_book_noise", "t02_12_poisson_trains"),
    ("bionet.game.lab_fast_synapses", "t01_07_learning_memory"),
    ("bionet.game.lab_circuit_detective", "t03_17_efficacy_sites"),
    ("bionet.game.lab_shrink_cable", "t05_04_superposition"),
    ("bionet.game.lab_myelin_wrap", "t06_06_myelinated_axon"),
];

/// The course lesson (short id) an extra lab goes with.
pub fn extra_lab_course(lab_id: &str) -> Option<&'static str> {
    EXTRA_LAB_COURSE.iter().find(|(l, _)| *l == lab_id).map(|(_, c)| *c)
}

/// Unit of a course lesson id ("t02_05_if_neuron" or "bionet.tutorial.t02_05_if_neuron" -> 2).
pub fn course_unit(lesson_id: &str) -> Option<u32> {
    course_number(lesson_id)?.split('.').next()?.parse().ok()
}

/// The line under an extra lab's title: "Goes with Textbook lesson 2.5 (Unit 2)"; None for other lessons.
pub fn extra_lab_link(lab_id: &str) -> Option<String> {
    let c = extra_lab_course(lab_id)?;
    Some(format!("Goes with Textbook lesson {} (Unit {})", course_number(c)?, course_unit(c)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_lesson::{Lesson, StepBody, Window};

    #[test]
    fn a_learn_link_reads_how_it_grew() {
        let l = Lesson::from_json(include_str!("../../../../tutorial/path/s5_learn/p5_1_fire_together/lesson.json")).unwrap();
        let g = goal_texts(&l, l.step("predict_grow").unwrap());
        let growth = Measure::Growth { from: 0.3, unit: "nS" };
        assert_eq!(g[1], Goal { text: "The Learn link".into(), measure: growth, quiet_pass: false });
        assert_eq!(result_line(&g[1], Some(Some(3.97)), true, None).as_deref(), Some("The Learn link grew from 0.3 to about 4 nS"));
        assert_eq!(result_line(&g[1], None, true, None), None, "hidden before the run");
        assert_eq!([value_words(growth, 0.12), value_words(growth, 0.3)], ["shrank from 0.3 to about 0.1 nS", "stayed at 0.3 nS"]);
    }

    #[test]
    fn checkpoints_say_what_to_watch() {
        assert_eq!(watch_line(Some("Run it and watch both muscles.")), "Run it and watch both muscles.");
        assert!(watch_line(None).starts_with("Run it and watch the Scope"));
    }

    fn lesson1() -> Lesson {
        Lesson::from_json(include_str!("../../../../lessons/01_lif/lesson.json")).unwrap()
    }
    fn conds(l: &Lesson, id: &str) -> Vec<Condition> {
        match &l.step(id).unwrap().body {
            StepBody::Checkpoint { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Manipulation { conditions, .. } => conditions.clone(),
            _ => panic!(),
        }
    }

    #[test]
    fn between_rate() {
        let c = &conds(&lesson1(), "hit_40hz")[0];
        assert_eq!(friendly_condition(&lesson1(), c), "Cell a fires between 38 and 42 times a second (from 200 to 2000 ms)");
    }

    #[test]
    fn approx_vmax() {
        let c = &conds(&lesson1(), "observe_rc")[0];
        assert_eq!(friendly_condition(&lesson1(), c), "Cell a's highest voltage is about -59.94 mV (give or take 0.1) (from 0 to 20 ms)");
    }

    #[test]
    fn never() {
        let c = Condition {
            query: MetricQuery {
                metric: Metric::FirstSpikeTime,
                pop: "cell_a".into(),
                neurons: None,
                window: Window { t_start_ms: 0.0, t_end_ms: 1000.0 },
                state: None,
            },
            test: Test::Undefined,
            say: None,
            hint: None,
        };
        assert_eq!(friendly_condition(&lesson1(), &c), "Cell a never fires");
    }

    #[test]
    fn plurals() {
        let q = MetricQuery { metric: Metric::SpikeCount, pop: "cell".into(), neurons: None, window: Window { t_start_ms: 0.0, t_end_ms: 100.0 }, state: None };
        let one = Condition { query: q.clone(), test: Test::Approx { value: 1.0, tol: 0.0 }, say: None, hint: None };
        let l = lesson1();
        assert_eq!(friendly_condition(&l, &one), "Cell makes exactly 1 spike (from 0 to 100 ms)");
        let six = Condition { query: q.clone(), test: Test::Approx { value: 6.0, tol: 0.0 }, say: None, hint: None };
        assert_eq!(friendly_condition(&l, &six), "Cell makes exactly 6 spikes (from 0 to 100 ms)");
        let none = Condition { query: q, test: Test::Le { value: 0.0 }, say: None, hint: None };
        assert_eq!(friendly_condition(&l, &none), "Cell makes at most 0 spikes (from 0 to 100 ms)");
        assert_eq!(count(1, "run", "runs"), "1 run");
        assert_eq!(count(10, "run", "runs"), "10 runs");
    }

    /// Result lines in plain words and whole numbers, with the lesson's labels (review 1: F9, D8, T6; review 2: DN5).
    #[test]
    fn measured_values_in_words() {
        assert_eq!(value_words(Measure::Rate { each: true }, 39.0), "39 times a second each");
        assert_eq!(value_words(Measure::Rate { each: false }, 1.916), "2 times a second");
        assert_eq!(value_words(Measure::Rate { each: false }, 0.2), "less than once a second");
        assert_eq!(value_words(Measure::Count { many: true }, 780.0), "780 spikes in all");
        assert_eq!(value_words(Measure::Count { many: false }, 1.0), "1 spike");
        assert_eq!(value_words(Measure::Evenness, 4.143e-16), "even gaps");
        assert_eq!(value_words(Measure::Evenness, 0.63), "uneven gaps");
        assert_eq!(value_words(Measure::Voltage { rest: None, fine: false }, -64.17926), "\u{2212}64 mV");
        assert_eq!(value_words(Measure::Voltage { rest: None, fine: true }, -64.17926), "\u{2212}64.2 mV");
        assert_eq!(value_words(Measure::Voltage { rest: Some(-65.0), fine: false }, -50.0), "\u{2212}50 mV");
        assert_eq!(value_words(Measure::Time, 104.2), "104 ms");
        assert_eq!(value_words(Measure::Moment, 104.2), "at 104 ms");
        let l = Lesson::from_json(include_str!("../../../../tutorial/path/s2_connect/p2_1_message_across_the_gap/lesson.json")).unwrap();
        let g = goal_texts(&l, l.step("predict_connect").unwrap());
        assert_eq!(g[0].text, "The listener's highest voltage");
        assert_eq!(result_line(&g[0], None, true, None), None, "no observation line before the run");
        assert_eq!(result_line(&g[0], Some(Some(-64.18)), true, Some(true)).unwrap(), "The listener's highest voltage: 0.8 mV above rest");
        assert_eq!(result_line(&g[1], Some(Some(0.0)), true, None).unwrap(), "How many spikes the listener makes: no spikes");
        let c = Goal { text: "Each neuron fires 20 to 30 times a second".into(), measure: Measure::Rate { each: true }, quiet_pass: false };
        assert_eq!(result_line(&c, None, false, None).unwrap(), c.text);
        assert_eq!(result_line(&c, Some(Some(26.2)), false, Some(true)).unwrap(), "Each neuron fires 20 to 30 times a second: 26 times a second each");
        assert_eq!(result_line(&c, Some(Some(17.0)), false, Some(false)).unwrap(), "Each neuron fires 20 to 30 times a second. Not yet: 17 times a second each");
        let said = Goal { text: "The neuron fires about 39 times a second".into(), measure: Measure::Rate { each: false }, quiet_pass: false };
        assert_eq!(result_line(&said, Some(Some(39.2)), false, Some(true)).unwrap(), said.text, "no number twice");
        let alone = goal_texts(&l, l.step("alone").unwrap());
        assert_eq!(result_line(&alone[1], Some(Some(-65.0)), false, Some(true)).unwrap(), "The listener stays at rest", "the tick says it");
        assert_eq!(result_line(&alone[0], Some(Some(27.8)), false, Some(true)).unwrap(), "The sender fires at about 28 ms");
        let first = Lesson::from_json(include_str!("../../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json")).unwrap();
        let fires = &goal_texts(&first, first.step("wake").unwrap())[0];
        assert_eq!(result_line(fires, Some(Some(20.0)), false, Some(true)).unwrap(), "The neuron fires");
        assert_eq!(result_line(fires, Some(Some(0.0)), false, Some(false)).unwrap(), "The neuron fires. Not yet: no spikes");
        let project = Lesson::from_json(include_str!("../../../../tutorial/path/project_open/lesson.json")).unwrap();
        let any = project.steps.iter().flat_map(|s| goal_texts(&project, s)).find(|g| g.text == "One of your neurons fires").unwrap();
        assert_eq!(result_line(&any, Some(Some(1.0)), false, Some(true)).unwrap(), "One of your neurons fires");
        let p = Lesson::from_json(include_str!("../../../../tutorial/path/s1_spark/p1_3_random_rain/lesson.json")).unwrap();
        let rate = p.steps.iter().find_map(|s| match &s.body {
            StepBody::Prediction { observe, .. } => observe.iter().find(|q| q.metric == Metric::MeanRate && q.window.t_start_ms > 0.0),
            _ => None,
        });
        if let Some(q) = rate {
            assert!(friendly_query(&p, q).ends_with("after it settles"), "{}", friendly_query(&p, q));
        }
    }

    #[test]
    fn paragraphs_split() {
        assert_eq!(paragraphs("a\n\n b \n\n\n\nc"), vec!["a", "b", "c"]);
    }

    #[test]
    fn extended_and_curve_wording() {
        let l = Lesson::from_json(include_str!("../../../../tutorial/u02_idealized_neurons/t02_07_isi_fi/lesson.json")).unwrap();
        let s = l.step("fi_sweep").unwrap();
        let g = goal_texts(&l, s);
        assert_eq!(g.len(), 3);
        assert_eq!(g[0].text, "The first point above 0 is at exactly 200");
        assert_eq!(g[1].text, "The curve rises at every step");
        let l = Lesson::from_json(include_str!("../../../../tutorial/u03_idealized_synapses/t03_07_shunting/lesson.json")).unwrap();
        let s = l.step("gaba_a_b").unwrap();
        let g = goal_texts(&l, s);
        assert_eq!(g.len(), 3 + s.extra_conditions.len());
        assert!(g[3].text.starts_with("The lowest v of l a (from 29 to 200 ms) is about"), "{}", g[3].text);
    }

    #[test]
    fn place_labels() {
        assert_eq!(course_number("bionet.tutorial.t01_03_speed_limits").as_deref(), Some("1.3"));
        assert_eq!(course_number("bionet.tutorial.t02_12_poisson_trains").as_deref(), Some("2.12"));
        assert_eq!(course_number("t00_01_welcome").as_deref(), Some("0.1"));
        assert_eq!(course_number("bionet.lesson.01_lif"), None);
        assert_eq!(place_overline("bionet.tutorial.t00_01_welcome", 9), "TEXTBOOK 0.1");
        assert_eq!(place_overline("bionet.lesson.01_lif", 2), "EXTRA LAB");
        assert_eq!(place_overline("bionet.game.lab_fast_synapses", 17), "EXTRA LAB");
        assert_eq!(place_overline("bionet.game.boss.b1_calm_cortex", 16), "BOSS");
        assert_eq!(place_overline("x.y", 4), "LESSON 4");
        assert!(is_extra_lab("bionet.lesson.00_basics") && !is_extra_lab("bionet.game.boss.b1_calm_cortex"));
        assert_eq!(place_label("bionet.tutorial.t01_03_speed_limits", 9), "Textbook 1.3");
        assert_eq!(place_label("bionet.lesson.01_lif", 2), "Extra lab");
        assert_eq!(place_label("bionet.game.lab_fast_synapses", 17), "Extra lab");
        assert_eq!(place_label("bionet.game.boss.b1_calm_cortex", 16), "Boss");
        assert_eq!(place_label("x.y", 4), "Lesson 4");
    }

    /// Backlog 3: every extra lab goes with a course lesson; the table agrees with the game worlds (`attach_to`), the
    /// course manifest and the units that meta.json `labs` names.
    #[test]
    fn extra_labs_go_with_course_lessons() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        for (dir, prefix) in [("lessons", "bionet.lesson."), ("game/labs", "bionet.game.")] {
            for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
                if e.path().join("lesson.json").is_file() {
                    let id = format!("{prefix}{}", e.file_name().to_string_lossy());
                    assert!(extra_lab_course(&id).is_some(), "{id} goes with no course lesson");
                }
            }
        }
        for e in std::fs::read_dir(root.join("game/worlds")).unwrap().flatten() {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(e.path()).unwrap()).unwrap();
            for n in v["nodes"].as_array().into_iter().flatten() {
                if n["kind"] == "lab" {
                    let (id, to) = (n["id"].as_str().unwrap(), n["attach_to"].as_str().unwrap());
                    assert_eq!(extra_lab_course(id).map(|c| format!("bionet.tutorial.{c}")).as_deref(), Some(to), "{id}");
                }
            }
        }
        let d = crate::tutorial::data::TutorialData::load();
        for (lab, course) in EXTRA_LAB_COURSE {
            assert!(d.manifest.lesson(course).is_some(), "{lab}: {course} is not a course lesson");
            let dir = lab.rsplit('.').next().unwrap();
            let units: Vec<u32> = d.lessons.keys().filter(|k| d.meta(k).is_some_and(|m| m.labs.iter().any(|x| x == dir))).filter_map(|k| course_unit(k)).collect();
            assert!(units.is_empty() || units.contains(&course_unit(course).unwrap()), "{lab}: unit {:?} not in {units:?}", course_unit(course));
        }
        assert_eq!(extra_lab_link("bionet.lesson.01_lif").as_deref(), Some("Goes with Textbook lesson 2.5 (Unit 2)"));
        assert_eq!(extra_lab_link("bionet.tutorial.t02_05_if_neuron"), None);
        assert_eq!(course_unit("bionet.tutorial.t03_12_stdp_rule"), Some(3));
    }
}
