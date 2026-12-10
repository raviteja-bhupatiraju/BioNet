//! ComponentIr -> Julia source (one module per component). See LOADER_CONTRACT.md.
pub mod analyze;
pub mod emit;
pub mod error;
pub mod expr;
pub mod hash;
pub mod interface;
pub mod linear;
pub mod module;
pub mod names;
pub mod solver;

#[cfg(test)]
pub(crate) mod test_fixtures;

pub use error::CodegenError;
pub use interface::{LiveParamInfo, ModuleInterface, OutPortInfo};

use bionet_core::ir::ComponentIr;

pub const CODEGEN_VERSION: &str = "0.1.0";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenOpts {
    /// Replace ir.solver. None = use ir.solver.
    pub solver_override: Option<bionet_core::ir::Solver>,
    /// Values for recompile-only params (baked constants). Live params are not allowed here.
    pub param_overrides: Vec<(String, f64)>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeneratedModule {
    pub module_name: String,
    pub hash: String,
    pub source: String,
    pub interface: ModuleInterface,
}

/// Pure and deterministic: same input gives byte-identical output.
pub fn generate(ir: &ComponentIr, opts: &GenOpts) -> Result<GeneratedModule, CodegenError> {
    let model = analyze::analyze(ir, opts)?;
    let source = module::emit_module(&model)?;
    let interface = interface::build(&model);
    Ok(GeneratedModule { module_name: model.module_name.clone(), hash: model.hash.clone(), source, interface })
}
