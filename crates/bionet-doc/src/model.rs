//! Document types. Every entity collection is a `BTreeMap` keyed by a stable slug id.
use crate::{canon, error::DocError, id::is_valid_id, sha256::sha256_hex, CURRENT_SCHEMA_VERSION};
use bionet_core::{
    ports::{PortDir, PortType},
    units::Dim,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The whole network document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// Schema version of this document.
    pub schema_version: u32,
    /// Title and description.
    pub meta: Meta,
    /// Simulation settings.
    pub sim: SimSettings,
    /// Populations by id.
    pub populations: BTreeMap<String, Population>,
    /// Projections by id.
    pub projections: BTreeMap<String, Projection>,
    /// Groups by id.
    pub groups: BTreeMap<String, Group>,
    /// Instruments by id.
    pub instruments: BTreeMap<String, Instrument>,
    /// Experiment protocol (stub).
    pub protocol: Protocol,
}

/// Document metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
}

/// Simulation settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimSettings {
    /// Time step in ms.
    pub dt_ms: f64,
    /// RNG seed.
    pub seed: u64,
}

/// A single neuron is a population of size 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Population {
    /// Display label.
    pub label: String,
    /// Component id (kind Neuron or Input).
    pub component: String,
    /// Number of neurons, at least 1.
    pub size: u32,
    /// Parameter overrides in internal units.
    pub params: BTreeMap<String, f64>,
}

/// A reference to a port on a population or on a group.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// Population or group id.
    pub node: String,
    /// Port name.
    pub port: String,
}

/// A synaptic projection between two endpoints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// Display label.
    pub label: String,
    /// Presynaptic endpoint (an Out port).
    pub pre: Endpoint,
    /// Postsynaptic endpoint (an In port).
    pub post: Endpoint,
    /// Synapse component id.
    pub synapse: String,
    /// Connectivity rule.
    pub conn: Connectivity,
    /// Weight, in the unit of the synapse's weight parameter (nS for conductance synapses).
    pub weight: f64,
    /// Delay in ms, at least 0.
    pub delay_ms: f64,
    /// Overrides of synapse parameters.
    pub params: BTreeMap<String, f64>,
}

/// Connectivity rule of a projection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Connectivity {
    /// Every pre to every post.
    AllToAll,
    /// Each pair with probability p in [0, 1].
    FixedProb {
        /// Connection probability.
        p: f64,
    },
    /// Neuron i to neuron i; requires equal sizes.
    OneToOne,
    /// Each post neuron receives exactly k inputs.
    FixedInDegree {
        /// In-degree, at least 1.
        k: u32,
    },
}

/// A group of entities with its own ports and parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// Display label.
    pub label: String,
    /// Member ids (populations, projections, instruments, groups).
    pub members: BTreeSet<String>,
    /// Group ports.
    pub ports: BTreeMap<String, GroupPort>,
    /// Group parameters.
    pub params: BTreeMap<String, GroupParam>,
}

/// A typed port of a group, bound to an inner endpoint.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupPort {
    /// Direction.
    pub dir: PortDir,
    /// Port type.
    pub ty: PortType,
    /// Inner endpoint.
    pub inner: Endpoint,
}

/// A group parameter bound to member parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupParam {
    /// Dimension.
    pub dim: Dim,
    /// Display unit.
    pub unit_label: String,
    /// Value in internal units.
    pub value: f64,
    /// Bound member parameters.
    pub bindings: BTreeSet<ParamRef>,
}

/// Reference to a parameter of a population or projection.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamRef {
    /// Population or projection id.
    pub node: String,
    /// Parameter name.
    pub param: String,
}

/// A built-in instrument node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    /// Display label.
    pub label: String,
    /// What it measures.
    pub kind: InstrumentKind,
}

/// Instrument kinds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InstrumentKind {
    /// Spike raster on an Out port of type Spikes.
    SpikeRaster {
        /// Observed endpoint.
        target: Endpoint,
    },
    /// State probe on a population.
    StateProbe {
        /// Population id.
        target: String,
        /// State name.
        state: String,
        /// Neuron indices.
        neurons: BTreeSet<u32>,
    },
    /// An analysis instrument of the app (LI1): phase plane, histogram, gating curves, ... The `spec` has the
    /// JSON of `bionet-app`'s instrument declarations (tag `kind`). It compiles to nothing: the app draws it.
    Open {
        /// The instrument declaration.
        spec: Box<crate::open::OpenInstrument>,
    },
}

/// Experiment protocol stub.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Protocol {
    /// Duration in ms.
    pub duration_ms: f64,
    /// Steps, non-decreasing in `at_ms`.
    pub steps: Vec<ProtocolStep>,
}

/// One timed protocol step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolStep {
    /// Time in ms.
    pub at_ms: f64,
    /// Action.
    pub action: ProtocolAction,
}

/// Protocol actions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProtocolAction {
    /// Set a parameter.
    SetParam {
        /// Node id.
        node: String,
        /// Parameter name.
        name: String,
        /// New value.
        value: f64,
    },
}

/// Kind of a document entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    /// Population.
    Population,
    /// Projection.
    Projection,
    /// Group.
    Group,
    /// Instrument.
    Instrument,
}

impl Document {
    /// Creates an empty document with default settings.
    pub fn new(title: &str) -> Document {
        Document {
            schema_version: CURRENT_SCHEMA_VERSION,
            meta: Meta { title: title.to_string(), description: String::new() },
            sim: SimSettings { dt_ms: 0.1, seed: 1 },
            populations: BTreeMap::new(),
            projections: BTreeMap::new(),
            groups: BTreeMap::new(),
            instruments: BTreeMap::new(),
            protocol: Protocol { duration_ms: 1000.0, steps: Vec::new() },
        }
    }

    /// Kind of the entity with this id.
    pub fn kind_of(&self, id: &str) -> Option<EntityKind> {
        if self.populations.contains_key(id) {
            Some(EntityKind::Population)
        } else if self.projections.contains_key(id) {
            Some(EntityKind::Projection)
        } else if self.groups.contains_key(id) {
            Some(EntityKind::Group)
        } else if self.instruments.contains_key(id) {
            Some(EntityKind::Instrument)
        } else {
            None
        }
    }

    /// True if any entity uses this id.
    pub fn contains_id(&self, id: &str) -> bool {
        self.kind_of(id).is_some()
    }

    /// Mutable label of any entity.
    pub fn label_mut(&mut self, id: &str) -> Option<&mut String> {
        if let Some(x) = self.populations.get_mut(id) {
            return Some(&mut x.label);
        }
        if let Some(x) = self.projections.get_mut(id) {
            return Some(&mut x.label);
        }
        if let Some(x) = self.groups.get_mut(id) {
            return Some(&mut x.label);
        }
        if let Some(x) = self.instruments.get_mut(id) {
            return Some(&mut x.label);
        }
        None
    }

    /// Sorted, deduplicated ids of everything that refers to `id` (`"protocol"` for protocol steps).
    pub fn references_to(&self, id: &str) -> Vec<String> {
        let mut out: BTreeSet<String> = BTreeSet::new();
        for (pid, p) in &self.projections {
            if p.pre.node == id || p.post.node == id {
                out.insert(pid.clone());
            }
        }
        for (iid, i) in &self.instruments {
            let hit = match &i.kind {
                InstrumentKind::SpikeRaster { target } => target.node == id,
                InstrumentKind::StateProbe { target, .. } => target == id,
                InstrumentKind::Open { spec } => spec.referenced_nodes().contains(&id),
            };
            if hit {
                out.insert(iid.clone());
            }
        }
        for (gid, g) in &self.groups {
            if gid == id {
                continue;
            }
            let hit = g.members.contains(id)
                || g.ports.values().any(|p| p.inner.node == id)
                || g.params.values().any(|p| p.bindings.iter().any(|b| b.node == id));
            if hit {
                out.insert(gid.clone());
            }
        }
        if self.protocol.steps.iter().any(|s| match &s.action {
            ProtocolAction::SetParam { node, .. } => node == id,
        }) {
            out.insert("protocol".to_string());
        }
        out.into_iter().collect()
    }

    /// Sorted ids of the groups whose members contain `node`.
    pub fn group_containing(&self, node: &str) -> Vec<String> {
        self.groups
            .iter()
            .filter(|(_, g)| g.members.contains(node))
            .map(|(k, _)| k.clone())
            .collect()
    }

    /// True if `node` is a member of `group`, directly or through nested groups.
    pub fn is_inside(&self, group: &str, node: &str) -> bool {
        let mut visited = BTreeSet::new();
        self.is_inside_rec(group, node, &mut visited)
    }

    fn is_inside_rec(&self, group: &str, node: &str, visited: &mut BTreeSet<String>) -> bool {
        if !visited.insert(group.to_string()) {
            return false;
        }
        let Some(g) = self.groups.get(group) else {
            return false;
        };
        if g.members.contains(node) {
            return true;
        }
        g.members
            .iter()
            .any(|m| self.groups.contains_key(m) && self.is_inside_rec(m, node, visited))
    }

    /// Canonical JSON of the document.
    pub fn to_json(&self) -> String {
        canon::to_canonical_json(self)
    }

    /// `"sha256:<hex>"` of the canonical JSON bytes.
    pub fn content_hash(&self) -> String {
        sha256_hex(self.to_json().as_bytes())
    }

    /// Checks that every id is valid and unique across all entity maps.
    pub fn check_ids(&self) -> Result<(), DocError> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let keys = self
            .populations
            .keys()
            .chain(self.projections.keys())
            .chain(self.groups.keys())
            .chain(self.instruments.keys());
        for k in keys {
            if !is_valid_id(k) {
                return Err(DocError::InvalidId { id: k.clone() });
            }
            if !seen.insert(k.as_str()) {
                return Err(DocError::DuplicateId { id: k.clone() });
            }
        }
        Ok(())
    }
}
