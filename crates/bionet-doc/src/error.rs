//! Error types for document edits, validation, compilation and loading.
use bionet_core::{
    ir::Kind,
    ports::{PortDir, PortType},
    units::Dim,
};
use std::fmt;

/// Everything that can go wrong when editing, validating or compiling a document.
#[derive(Clone, Debug, PartialEq)]
pub enum DocError {
    /// The id is not a valid slug.
    InvalidId { id: String },
    /// The id is already used by another entity.
    DuplicateId { id: String },
    /// No entity with this id (or of the expected kind).
    NotFound { id: String },
    /// `from` refers to the missing entity `to`.
    DanglingReference { from: String, to: String },
    /// Entity is still referenced by others.
    StillReferenced { id: String, by: Vec<String> },
    /// Component not in the catalog.
    UnknownComponent { node: String, component: String },
    /// Component has the wrong kind for this use.
    WrongComponentKind { node: String, component: String, expected: Vec<Kind>, found: Kind },
    /// Population size is zero.
    ZeroSize { node: String },
    /// Port does not exist.
    UnknownPort { node: String, port: String },
    /// Port has the wrong direction.
    PortDirection { node: String, port: String, expected: PortDir },
    /// Linked ports have different types.
    PortTypeMismatch { from: String, to: String, from_ty: PortType, to_ty: PortType },
    /// Synapse component does not follow the port convention.
    SynapseShape { component: String, reason: String },
    /// Parameter does not exist.
    UnknownParam { node: String, param: String },
    /// State does not exist.
    UnknownState { node: String, state: String },
    /// Group parameter dimension differs from its binding target.
    UnitMismatch { group: String, param: String, target: String, expected: Dim, found: Dim },
    /// Parameter value outside the declared range.
    ParamOutOfRange { node: String, param: String, value: f64, min: Option<f64>, max: Option<f64> },
    /// Value is NaN or infinite.
    NonFinite { what: String },
    /// Value is invalid for the stated reason.
    InvalidValue { what: String, reason: String },
    /// Probed neuron index is outside the population.
    NeuronOutOfRange { instrument: String, neuron: u32, size: u32 },
    /// Connectivity is invalid.
    ConnectivityInvalid { projection: String, reason: String },
    /// Node belongs to more than one group.
    NodeInMultipleGroups { node: String, groups: Vec<String> },
    /// Group membership cycle.
    GroupCycle { group: String },
    /// Group port resolution cycle or too deep.
    GroupPortCycle { group: String, port: String },
    /// Endpoint is not inside the group.
    EndpointNotInGroup { group: String, node: String },
    /// Two groups bind the same parameter.
    ConflictingGroupBinding { node: String, param: String, groups: Vec<String> },
    /// Time step exceeds the component's maximum.
    DtTooLarge { component: String, dt_ms: f64, max_dt_ms: f64 },
    /// A command in a batch failed; the batch was rolled back.
    BatchFailed { index: usize, source: Box<DocError> },
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DocError::*;
        match self {
            InvalidId { id } => write!(f, "invalid id: {id:?}"),
            DuplicateId { id } => write!(f, "duplicate id: {id}"),
            NotFound { id } => write!(f, "not found: {id}"),
            DanglingReference { from, to } => write!(f, "dangling reference: {from} refers to missing {to}"),
            StillReferenced { id, by } => write!(f, "{id} is still referenced by {by:?}"),
            UnknownComponent { node, component } => write!(f, "unknown component {component} (used by {node})"),
            WrongComponentKind { node, component, expected, found } => {
                write!(f, "component {component} (used by {node}) has kind {found:?}, expected one of {expected:?}")
            }
            ZeroSize { node } => write!(f, "population {node} has size 0"),
            UnknownPort { node, port } => write!(f, "unknown port {node}.{port}"),
            PortDirection { node, port, expected } => write!(f, "port {node}.{port} must be {expected:?}"),
            PortTypeMismatch { from, to, from_ty, to_ty } => {
                write!(f, "port type mismatch: {from} ({from_ty:?}) -> {to} ({to_ty:?})")
            }
            SynapseShape { component, reason } => write!(f, "synapse {component}: {reason}"),
            UnknownParam { node, param } => write!(f, "unknown parameter {param} on {node}"),
            UnknownState { node, state } => write!(f, "unknown state {state} on {node}"),
            UnitMismatch { group, param, target, expected, found } => write!(
                f,
                "unit mismatch in group {group} param {param}: target {target} has {found:?}, expected {expected:?}"
            ),
            ParamOutOfRange { node, param, value, min, max } => {
                write!(f, "parameter {param} of {node} = {value} outside [{min:?}, {max:?}]")
            }
            NonFinite { what } => write!(f, "non-finite value for {what}"),
            InvalidValue { what, reason } => write!(f, "invalid value for {what}: {reason}"),
            NeuronOutOfRange { instrument, neuron, size } => {
                write!(f, "instrument {instrument}: neuron {neuron} out of range (size {size})")
            }
            ConnectivityInvalid { projection, reason } => write!(f, "projection {projection}: {reason}"),
            NodeInMultipleGroups { node, groups } => write!(f, "node {node} is in multiple groups: {groups:?}"),
            GroupCycle { group } => write!(f, "group cycle involving {group}"),
            GroupPortCycle { group, port } => write!(f, "group port cycle at {group}.{port}"),
            EndpointNotInGroup { group, node } => write!(f, "node {node} is not inside group {group}"),
            ConflictingGroupBinding { node, param, groups } => {
                write!(f, "parameter {param} of {node} is bound by several groups: {groups:?}")
            }
            DtTooLarge { component, dt_ms, max_dt_ms } => {
                write!(f, "dt {dt_ms} ms exceeds max_dt {max_dt_ms} ms of {component}")
            }
            BatchFailed { index, source } => write!(f, "batch failed at command {index}: {source}"),
        }
    }
}

impl std::error::Error for DocError {}

/// Errors when loading a document or view from text.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadError {
    /// JSON syntax or shape error.
    Json(String),
    /// File written by a newer version.
    TooNew { found: u32, supported: u32 },
    /// No migration registered from this version.
    MissingMigration { from: u32 },
    /// A migration failed.
    Migration { from: u32, reason: String },
    /// Loaded document violates an invariant.
    Invalid(DocError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Json(e) => write!(f, "json error: {e}"),
            LoadError::TooNew { found, supported } => {
                write!(f, "schema version {found} is newer than supported {supported}")
            }
            LoadError::MissingMigration { from } => write!(f, "no migration from schema version {from}"),
            LoadError::Migration { from, reason } => write!(f, "migration from version {from} failed: {reason}"),
            LoadError::Invalid(e) => write!(f, "invalid document: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}
