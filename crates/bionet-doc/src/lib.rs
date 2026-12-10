//! The BioNet Document: populations, projections, groups, instruments and a protocol stub,
//! serialized as canonical JSON (sorted keys) and identified by a SHA-256 content hash.
//! Edits are serializable `Command`s with inverses (undo/redo); `compile` produces a `NetworkSpec`.
//! View state (positions, zoom) lives in `view` and is never part of the document or its hash.

pub mod canon;
pub mod catalog;
pub mod command;
pub mod compile;
pub mod editor;
pub mod error;
pub mod id;
pub mod open;
pub mod migrate;
pub mod model;
mod sha256;
pub mod validate;
pub mod view;

/// Current document schema version.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Normalises `-0.0` to `0.0`; every other value is returned unchanged.
pub fn canon_f64(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

pub use catalog::Catalog;
pub use command::{remove_cascade, Command, MergeKey};
pub use compile::{compile, CompiledNetwork, ProbePlan, RasterPlan};
pub use editor::{Editor, Outcome};
pub use error::{DocError, LoadError};
pub use id::{is_valid_id, make_id, slugify};
pub use migrate::{Migration, MIGRATIONS};
pub use model::*;
pub use open::*;
pub use sha256::sha256_hex;
pub use view::{NodeView, ViewState};
