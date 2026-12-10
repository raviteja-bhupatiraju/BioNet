//! Codegen errors. `code()` is the variant name (used by the CLI JSON protocol).

#[derive(Clone, Debug, PartialEq)]
pub enum CodegenError {
    BadIdentifier { name: String },
    ReservedName { name: String },
    DuplicateName { name: String },
    BadStringLiteral { field: &'static str },
    UnknownVar { name: String, context: String },
    UnknownState { name: String, context: String },
    DuplicateOde { state: String },
    UnknownFunction { name: String },
    BadArity { name: String, expected: usize, got: usize },
    BadRngSeed { name: String, context: String },
    NonFiniteLiteral { context: String },
    NotExactLinear { state: String, reason: String },
    OutPortWithoutState { port: String },
    BadPort { name: String, context: String },
    EffectNotAllowed { effect: &'static str, trigger: &'static str },
    InitRef { state: String, name: String },
    BadMaxDt { value: f64 },
    BadOverride { name: String, reason: String },
    PlasticityShape { reason: String },
}

impl CodegenError {
    pub fn code(&self) -> &'static str {
        match self {
            CodegenError::BadIdentifier { .. } => "BadIdentifier",
            CodegenError::ReservedName { .. } => "ReservedName",
            CodegenError::DuplicateName { .. } => "DuplicateName",
            CodegenError::BadStringLiteral { .. } => "BadStringLiteral",
            CodegenError::UnknownVar { .. } => "UnknownVar",
            CodegenError::UnknownState { .. } => "UnknownState",
            CodegenError::DuplicateOde { .. } => "DuplicateOde",
            CodegenError::UnknownFunction { .. } => "UnknownFunction",
            CodegenError::BadArity { .. } => "BadArity",
            CodegenError::BadRngSeed { .. } => "BadRngSeed",
            CodegenError::NonFiniteLiteral { .. } => "NonFiniteLiteral",
            CodegenError::NotExactLinear { .. } => "NotExactLinear",
            CodegenError::OutPortWithoutState { .. } => "OutPortWithoutState",
            CodegenError::BadPort { .. } => "BadPort",
            CodegenError::EffectNotAllowed { .. } => "EffectNotAllowed",
            CodegenError::InitRef { .. } => "InitRef",
            CodegenError::BadMaxDt { .. } => "BadMaxDt",
            CodegenError::BadOverride { .. } => "BadOverride",
            CodegenError::PlasticityShape { .. } => "PlasticityShape",
        }
    }
}

impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let code = self.code();
        match self {
            CodegenError::BadIdentifier { name } => write!(f, "{code}: `{name}` is not a valid identifier (use [A-Za-z_][A-Za-z0-9_]*, at most 64 characters)"),
            CodegenError::ReservedName { name } => write!(f, "{code}: `{name}` is a reserved builtin name"),
            CodegenError::DuplicateName { name } => write!(f, "{code}: the name `{name}` is declared more than once"),
            CodegenError::BadStringLiteral { field } => write!(f, "{code}: component {field} must be non-empty printable ASCII"),
            CodegenError::UnknownVar { name, context } => write!(f, "{code}: unknown variable `{name}` in {context}"),
            CodegenError::UnknownState { name, context } => write!(f, "{code}: unknown state `{name}` in {context}"),
            CodegenError::DuplicateOde { state } => write!(f, "{code}: state `{state}` has more than one ODE"),
            CodegenError::UnknownFunction { name } => write!(f, "{code}: function `{name}` is not whitelisted"),
            CodegenError::BadArity { name, expected, got } => write!(f, "{code}: `{name}` takes {expected} argument(s), got {got}"),
            CodegenError::BadRngSeed { name, context } => write!(f, "{code}: the argument of `{name}` in {context} must be a parameter name (the seed)"),
            CodegenError::NonFiniteLiteral { context } => write!(f, "{code}: non-finite number in {context}"),
            CodegenError::NotExactLinear { state, reason } => write!(f, "{code}: state `{state}` cannot use the exact_linear solver: {reason}; use exp_euler, euler or rk4 for coupled or nonlinear dynamics"),
            CodegenError::OutPortWithoutState { port } => write!(f, "{code}: output port `{port}` has no state of the same name"),
            CodegenError::BadPort { name, context } => write!(f, "{code}: port `{name}` is not valid in {context}"),
            CodegenError::EffectNotAllowed { effect, trigger } => write!(f, "{code}: effect {effect} is not allowed under trigger {trigger}"),
            CodegenError::InitRef { state, name } => write!(f, "{code}: initial value of `{state}` may not reference `{name}`"),
            CodegenError::BadMaxDt { value } => write!(f, "{code}: max_dt_ms must be finite and positive, got {value}"),
            CodegenError::BadOverride { name, reason } => write!(f, "{code}: override of `{name}`: {reason}"),
            CodegenError::PlasticityShape { reason } => write!(f, "{code}: {reason} (CONTRACT A4)"),
        }
    }
}

impl std::error::Error for CodegenError {}
