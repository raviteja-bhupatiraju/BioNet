//! Error types.
use bionet_core::ir::Kind;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum BuildError {
    InvalidDt { dt: f64 },
    DtExceedsMaxDt { component: String, dt: f64, max_dt: f64 },
    DuplicateComponent { id: String },
    UnknownComponent { owner: String, id: String },
    UnsupportedComponent { id: String },
    WrongKind { id: String, expected: Kind, found: Kind },
    WrongRole { owner: String, id: String },
    MissingParamDecl { component: String, param: String },
    MissingStateDecl { component: String, state: String },
    UnsupportedInitExpr { component: String, state: String },
    UnknownParamOverride { owner: String, param: String },
    DuplicateParamOverride { owner: String, param: String },
    ParamOutOfRange { owner: String, param: String, value: f64, min: f64, max: f64 },
    InvalidParam { owner: String, param: String, value: f64, reason: &'static str },
    DuplicateId { id: String },
    EmptyPop { pop: String },
    PopNotFound { proj: String, pop: String },
    InvalidPost { proj: String },
    SizeMismatch { proj: String, pre: u32, post: u32 },
    InvalidProbability { proj: String, p: f64 },
    InDegreeTooLarge { proj: String, k: u32, available: u32 },
    InvalidWeight { proj: String, w: f64, reason: &'static str },
    InvalidDelay { proj: String, delay_ms: f64 },
    DelayTooShort { proj: String, delay_ms: f64, dt: f64 },
    TooManySynapses { proj: String },
    ExpDomain { owner: String, x: f64 },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use BuildError::*;
        match self {
            InvalidDt { dt } => write!(f, "invalid dt {dt}: must be finite and > 0"),
            DtExceedsMaxDt { component, dt, max_dt } => write!(f, "dt {dt} exceeds max_dt {max_dt} of component {component}"),
            DuplicateComponent { id } => write!(f, "duplicate component {id}"),
            UnknownComponent { owner, id } => write!(f, "{owner} references unknown component {id}"),
            UnsupportedComponent { id } => write!(f, "component {id} is not supported by the reference engine"),
            WrongKind { id, expected, found } => write!(f, "component {id} has kind {found:?}, expected {expected:?}"),
            WrongRole { owner, id } => write!(f, "{owner} cannot use component {id} in this role"),
            MissingParamDecl { component, param } => write!(f, "component {component} lacks declaration of param {param}"),
            MissingStateDecl { component, state } => write!(f, "component {component} lacks declaration of state {state}"),
            UnsupportedInitExpr { component, state } => write!(f, "unsupported init expression for state {state} of {component}"),
            UnknownParamOverride { owner, param } => write!(f, "{owner} overrides unknown param {param}"),
            DuplicateParamOverride { owner, param } => write!(f, "{owner} overrides param {param} twice"),
            ParamOutOfRange { owner, param, value, min, max } => write!(f, "{owner} param {param} = {value} outside [{min}, {max}]"),
            InvalidParam { owner, param, value, reason } => write!(f, "{owner} param {param} = {value} invalid: {reason}"),
            DuplicateId { id } => write!(f, "duplicate id {id}"),
            EmptyPop { pop } => write!(f, "population {pop} is empty"),
            PopNotFound { proj, pop } => write!(f, "projection {proj} references unknown population {pop}"),
            InvalidPost { proj } => write!(f, "projection {proj} targets a non-lif population"),
            SizeMismatch { proj, pre, post } => write!(f, "projection {proj} is one-to-one but sizes differ: pre {pre}, post {post}"),
            InvalidProbability { proj, p } => write!(f, "projection {proj} has invalid probability {p}"),
            InDegreeTooLarge { proj, k, available } => write!(f, "projection {proj} in-degree {k} exceeds available {available}"),
            InvalidWeight { proj, w, reason } => write!(f, "projection {proj} weight {w} invalid: {reason}"),
            InvalidDelay { proj, delay_ms } => write!(f, "projection {proj} has invalid delay {delay_ms} ms"),
            DelayTooShort { proj, delay_ms, dt } => write!(f, "projection {proj} delay {delay_ms} ms rounds to zero steps at dt {dt}"),
            TooManySynapses { proj } => write!(f, "projection {proj} has too many synapses"),
            ExpDomain { owner, x } => write!(f, "{owner}: exponential argument {x} outside [-700, 700]"),
        }
    }
}
impl std::error::Error for BuildError {}

#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    UnknownPop(String),
    UnknownProj(String),
    UnknownState(String),
    UnknownParam(String),
    NotLive(String),
    IndexOutOfRange { index: u32, size: u32 },
    NotStdp(String),
    NotLif(String),
    InvalidParam { param: String, value: f64, reason: &'static str },
    CheckpointMismatch,
    CorruptCheckpoint(&'static str),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use EngineError::*;
        match self {
            UnknownPop(s) => write!(f, "unknown population {s}"),
            UnknownProj(s) => write!(f, "unknown projection {s}"),
            UnknownState(s) => write!(f, "unknown state {s}"),
            UnknownParam(s) => write!(f, "unknown param {s}"),
            NotLive(s) => write!(f, "param {s} is not live-tunable"),
            IndexOutOfRange { index, size } => write!(f, "index {index} out of range for size {size}"),
            NotStdp(s) => write!(f, "projection {s} is not an stdp projection"),
            NotLif(s) => write!(f, "population {s} is not a lif population"),
            InvalidParam { param, value, reason } => write!(f, "param {param} = {value} invalid: {reason}"),
            CheckpointMismatch => write!(f, "checkpoint does not match this engine"),
            CorruptCheckpoint(s) => write!(f, "corrupt checkpoint: {s}"),
        }
    }
}
impl std::error::Error for EngineError {}
