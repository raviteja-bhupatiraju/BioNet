//! `ModuleInterface`: the machine-readable twin of the constants embedded in every module.
use crate::analyze::Model;
use crate::CODEGEN_VERSION;
use bionet_core::ir::{Solver, Trigger};
use bionet_core::ports::PortType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LiveParamInfo {
    pub name: String,
    pub default: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutPortInfo {
    pub name: String,
    pub ty: PortType,
    /// 1-based state column.
    pub state_col: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModuleInterface {
    pub codegen_version: String,
    pub module_name: String,
    pub content_hash: String,
    pub component_id: String,
    pub component_version: String,
    pub solver: Solver,
    pub max_dt_ms: f64,
    pub state_names: Vec<String>,
    pub live_params: Vec<LiveParamInfo>,
    pub baked_params: Vec<(String, f64)>,
    pub in_ports: Vec<(String, PortType)>,
    pub spike_in_ports: Vec<String>,
    pub spike_out_ports: Vec<String>,
    pub out_ports: Vec<OutPortInfo>,
    pub has_refractory: bool,
    pub has_on_pre: bool,
    pub has_on_post: bool,
    pub has_on_input_spike: bool,
    /// Module has the context methods (loader contract 0.4/0.6). Serialized only when true, so the
    /// JSON of modules without `idx`/`pop_size`/`rand_*` is unchanged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_ctx_args: bool,
}

pub fn build(m: &Model) -> ModuleInterface {
    let has = |f: fn(&Trigger) -> bool| m.events.iter().any(|e| f(&e.trigger));
    ModuleInterface {
        codegen_version: CODEGEN_VERSION.to_string(),
        module_name: m.module_name.clone(),
        content_hash: m.hash.clone(),
        component_id: m.ir.id.clone(),
        component_version: m.ir.version.clone(),
        solver: m.solver,
        max_dt_ms: m.ir.max_dt_ms,
        state_names: m.states.clone(),
        live_params: m
            .live
            .iter()
            .map(|(n, d, lo, hi)| LiveParamInfo { name: n.clone(), default: *d, min: *lo, max: *hi })
            .collect(),
        baked_params: m.baked.clone(),
        in_ports: m.in_ports.clone(),
        spike_in_ports: m.spike_in.clone(),
        spike_out_ports: m.spike_out.clone(),
        out_ports: m
            .out_ports
            .iter()
            .map(|(n, ty, col)| OutPortInfo { name: n.clone(), ty: *ty, state_col: *col })
            .collect(),
        has_refractory: m.has_refractory,
        has_on_pre: has(|t| matches!(t, Trigger::OnPre)),
        has_on_post: has(|t| matches!(t, Trigger::OnPost)),
        has_on_input_spike: has(|t| matches!(t, Trigger::OnInputSpike(_))),
        has_ctx_args: m.ctx,
    }
}
