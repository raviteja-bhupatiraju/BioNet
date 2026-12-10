//! Building inside lessons (redesign spec section 4: E1 ghost slots, E2 free-build steps, E3 role match,
//! E6 student labels) and the run's topology that structure conditions (E4) and role matches read.
//!
//! Every field here is optional, so lessons without them parse and run unchanged.
use crate::format::{Lesson, Step};
use bionet_proto::NetworkSpec;
use serde::{Deserialize, Serialize};

/// A lesson element the student creates in a step (E1): `{"pop": id}` or `{"proj": id}`. The element is in
/// `Lesson.network` but absent from the student's network until the student adds it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum BuildSlot {
    Pop(String),
    Proj(String),
}

impl BuildSlot {
    pub fn id(&self) -> &str {
        match self {
            BuildSlot::Pop(s) | BuildSlot::Proj(s) => s,
        }
    }
}

/// A free-build step (E2): the student adds any of the allowed parts; lesson pops stay pinned.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeBuild {
    /// Component ids the shelf offers (neurons, inputs and synapses).
    pub allow: Vec<String>,
    /// Upper bound on the number of populations in the student's network (lesson pops included).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pops: Option<u32>,
}

/// Live goals: the step's conditions are also graded on the last `window_ms` of the free-running simulation (times
/// counted from the window's start), so the step passes while the student turns a dial, without "Run to test". A
/// capture of the step runs `window_ms` (the default `run_ms`), so both agree for a network that starts at rest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveCheck {
    pub window_ms: f64,
}

/// A student-facing name for a population (`"<pop>"`) or a parameter (`"<pop>.<param>"`, `"<proj>.<param>"`), E6.
/// Display only: values are shown as `value * scale` in `unit`; checks keep internal units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Label {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f64>,
}

impl Label {
    pub fn scale(&self) -> f64 {
        self.scale.unwrap_or(1.0)
    }
}

/// Which populations a role match or a structure condition means: one id, or every population of a component
/// (lesson and student-made alike) except the listed ids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PopMatch {
    Id(String),
    Component(ComponentMatch),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentMatch {
    pub component: Components,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,
}

/// One component id, or a list of them (`"component": ["bionet.lif", "bionet.adaptive_lif"]` = any neuron).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Components {
    One(String),
    Any(Vec<String>),
}

impl Components {
    pub fn ids(&self) -> &[String] {
        match self {
            Components::One(c) => std::slice::from_ref(c),
            Components::Any(v) => v,
        }
    }
    pub fn contains(&self, id: &str) -> bool {
        self.ids().iter().any(|c| c == id)
    }
    /// The first id (the one a message names).
    pub fn first(&self) -> &str {
        self.ids().first().map_or("", String::as_str)
    }
}

impl std::fmt::Display for Components {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.ids().join(" or "))
    }
}

impl From<&str> for Components {
    fn from(id: &str) -> Self {
        Components::One(id.to_string())
    }
}

impl ComponentMatch {
    pub fn matches(&self, p: &TopoPop) -> bool {
        self.component.contains(&p.component) && !self.exclude.contains(&p.id)
    }
}

impl PopMatch {
    pub fn matches(&self, p: &TopoPop) -> bool {
        match self {
            PopMatch::Id(id) => p.id == *id,
            PopMatch::Component(c) => c.matches(p),
        }
    }
    pub fn describe(&self) -> String {
        match self {
            PopMatch::Id(id) => id.clone(),
            PopMatch::Component(c) => format!("any {}", c.component),
        }
    }
}

/// Sign of a projection for `has_proj`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sign {
    Exc,
    Inh,
    #[default]
    Any,
}

impl Sign {
    pub fn is_any(&self) -> bool {
        *self == Sign::Any
    }
    pub fn accepts(self, inhibitory: bool) -> bool {
        match self {
            Sign::Exc => !inhibitory,
            Sign::Inh => inhibitory,
            Sign::Any => true,
        }
    }
}

/// One population of a run's network.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TopoPop {
    pub id: String,
    pub component: String,
    pub size: u32,
}

/// One projection of a run's network.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TopoProj {
    pub id: String,
    pub pre: String,
    pub post: String,
    pub synapse: String,
    /// An `_inh` synapse, a negative weight, or a reversal potential below the receiver's threshold.
    pub inhibitory: bool,
}

/// The structure of the network a run actually simulated (lesson pops by lesson id, student-made pops by their
/// own id). Stamped into `SimResults.topology` by `RunPlan::stamp`; a runner that builds a different network
/// (the app, with ghosts left out and student parts added) stamps its own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Topology {
    pub pops: Vec<TopoPop>,
    pub projs: Vec<TopoProj>,
}

/// Threshold assumed for a receiver without `v_th` when classifying a conductance synapse.
const DEFAULT_V_TH: f64 = -50.0;

impl Topology {
    pub fn of(net: &NetworkSpec) -> Topology {
        let param = |ps: &[(String, f64)], name: &str| ps.iter().find(|(n, _)| n == name).map(|(_, v)| *v);
        let v_th = |pop: &str| net.pops.iter().find(|p| p.id == pop).and_then(|p| param(&p.params, "v_th")).unwrap_or(DEFAULT_V_TH);
        Topology {
            pops: net.pops.iter().map(|p| TopoPop { id: p.id.clone(), component: p.component.clone(), size: p.size }).collect(),
            projs: net
                .projs
                .iter()
                .map(|q| TopoProj {
                    id: q.id.clone(),
                    pre: q.pre.clone(),
                    post: q.post.clone(),
                    synapse: q.synapse.clone(),
                    inhibitory: q.synapse.contains("_inh") || q.weight < 0.0 || param(&q.params, "e_rev").is_some_and(|e| e < v_th(&q.post)),
                })
                .collect(),
        }
    }
    pub fn pop(&self, id: &str) -> Option<&TopoPop> {
        self.pops.iter().find(|p| p.id == id)
    }
    pub fn has_proj(&self, id: &str) -> bool {
        self.projs.iter().any(|q| q.id == id)
    }
    /// Populations a matcher selects, in network order.
    pub fn matching<'a>(&'a self, m: &'a PopMatch) -> impl Iterator<Item = &'a TopoPop> + 'a {
        self.pops.iter().filter(move |p| m.matches(p))
    }
}

impl Lesson {
    /// Every element some step asks the student to build, in step order.
    pub fn build_slots(&self) -> impl Iterator<Item = &BuildSlot> {
        self.steps.iter().flat_map(|s| s.build.iter())
    }
    /// True if some step asks the student to build population `id`.
    pub fn is_built_pop(&self, id: &str) -> bool {
        self.build_slots().any(|b| *b == BuildSlot::Pop(id.to_string()))
    }
    /// True if some step asks the student to build projection `id`.
    pub fn is_built_proj(&self, id: &str) -> bool {
        self.build_slots().any(|b| *b == BuildSlot::Proj(id.to_string()))
    }
    /// The student-facing name of a population or a `"<id>.<param>"`, if the lesson gives one.
    pub fn label(&self, key: &str) -> Option<&Label> {
        self.labels.get(key)
    }
    /// The student-facing name of a population: its label, else its id.
    pub fn pop_name<'a>(&'a self, id: &'a str) -> &'a str {
        self.labels.get(id).map_or(id, |l| l.text.as_str())
    }
    /// The network a reference playthrough of `step` starts from: the solution network on a free-build step that
    /// has one, else the lesson network (build slots included, as if the student had built them).
    pub fn playthrough_network(&self, step: &Step) -> &NetworkSpec {
        match (&step.free_build, &self.solution_network) {
            (Some(_), Some(sol)) => sol,
            _ => &self.network,
        }
    }
}
