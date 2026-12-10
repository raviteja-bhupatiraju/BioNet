//! `bionet-ref`: deterministic, single-threaded, pure-Rust reference simulator and test oracle for BioNet.
//!
//! It consumes a `bionet_proto::NetworkSpec` plus `bionet_core::ir::ComponentIr` values and simulates the
//! BNSS-1 built-in components (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`) and
//! three parts of the redesign's shelf (`bionet.single_spike`, `bionet.regular_input`, `bionet.adaptive_lif`, with
//! the step semantics of the code the Julia engine generates from `components/*.bn`), recognised by id. The step semantics (BNSS-1) are specified in `docs/plans/refengine.md` section 3; the
//! Julia engine implements the same text and must agree bit for bit.
//!
//! All state and parameters are `f64`: the oracle must be the most accurate engine, analytic tests assert
//! 1e-10 mV, and `f64` is the natural type for bit-exact agreement with Julia. Probe values are narrowed to
//! `f32` only at the protocol boundary, which is not this crate's job. No library `exp` is used: `bn_exp`
//! is implemented here so results do not depend on the platform libm.
//!
//! Limitations: one delay per projection, uniform parameters per population or projection, the
//! frozen-current conductance scheme (exact for constant current, first-order accurate for conductance
//! input), and Poisson sources are an engine intrinsic because randomness cannot be expressed in the IR.
//! Other components in the IR are not interpreted (`odes` and `events` are documentation here).
#![forbid(unsafe_code)]
// The step code spells every operation exactly as BNSS-1 writes it (`a = a + b`, explicit index loops) so that it
// can be compared line by line with the specification and with the Julia engine.
#![allow(clippy::assign_op_pattern, clippy::needless_range_loop)]

pub mod builtin;
pub mod math;
pub mod rng;
mod checkpoint;
mod connect;
mod engine;
mod error;
mod model;
mod params;
mod probe;

pub use checkpoint::{spikes_hash, Checkpoint};
pub use connect::Csr;
pub use engine::{ProbeId, RefEngine, Spike};
pub use error::{BuildError, EngineError};
