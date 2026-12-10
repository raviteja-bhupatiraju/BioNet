//! Component IR: the ONLY thing the engine backends ever see. Produced by bionet-dsl from .bn text,
//! consumed by codegen (Julia now, Rust/WASM later). No imperative code can be represented here.
use crate::{ports::{PortDir, PortType}, units::Dim};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Num(f64),
    Var(String),                      // param, state, input port, or builtin: t, dt
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// Whitelisted pure functions only: exp ln sqrt abs min max pow tanh sigmoid heaviside clamp
    Call(String, Vec<Expr>),
    /// cond ? a : b
    If(Box<Cond>, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinOp { Add, Sub, Mul, Div, Pow }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cond { Lt(Expr, Expr), Le(Expr, Expr), Gt(Expr, Expr), Ge(Expr, Expr), And(Box<Cond>, Box<Cond>), Or(Box<Cond>, Box<Cond>), Not(Box<Cond>) }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParamDecl { pub name: String, pub dim: Dim, pub unit_label: String, pub default: f64, pub min: Option<f64>, pub max: Option<f64>, pub live: bool, pub doc: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateDecl { pub name: String, pub dim: Dim, pub unit_label: String, pub init: Expr, pub doc: String }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PortDecl { pub name: String, pub dir: PortDir, pub ty: PortType }

/// d(state)/dt = rhs, or linear-exact hint for the solver choice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ode { pub state: String, pub rhs: Expr }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Solver { ExactLinear, ExpEuler, Euler, Rk4 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Effect {
    Assign { state: String, value: Expr },
    /// Add to a state (used for synaptic on-pre effects: g += w).
    AddTo { state: String, value: Expr },
    Emit { port: String },            // emit a spike on an output port
    Refractory { duration: Expr },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Trigger { When(Cond), OnPre, OnPost, OnInputSpike(String) }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventRule { pub trigger: Trigger, pub effects: Vec<Effect> }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind { Neuron, Synapse, Input, Plasticity, Adapter, Instrument }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Differentiable { None, Surrogate, Exact }

/// Didactic half. A component with any empty required field is "unfinished" and refused by the palette.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Didactic {
    pub one_sentence: String, pub paragraph: String, pub derivation: String,
    pub grounding: String,                  // biology + limits
    pub references: Vec<String>,
    pub simplifies: Vec<String>, pub elaborates: Vec<String>,   // neighbour component ids on the ladder
    pub misconceptions: Vec<String>,
    pub experiments: Vec<String>,
    pub status: String,                     // "established biology" | "useful abstraction" | "engineering trick"
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComponentIr {
    pub id: String, pub name: String, pub kind: Kind, pub version: String, pub rung: u8,
    pub params: Vec<ParamDecl>, pub states: Vec<StateDecl>, pub ports: Vec<PortDecl>,
    pub odes: Vec<Ode>, pub solver: Solver, pub max_dt_ms: f64,
    pub events: Vec<EventRule>,
    pub differentiable: Differentiable,
    pub didactic: Didactic,
}
