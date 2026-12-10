//! Test-only crate of lane L-tutorial-core (docs/plans/l-tutorial-core.md, tutorial.md §11.3).
//!
//! The library holds the typed tutorial data files (`data`, `widgets`), the expression parser used
//! by widgets (`expr`), the `reader.md` parser and lints (`reader`), the writing-level lint
//! (`text`), repository access (`repo`) and the two lesson runners (`run_ref` on bionet-ref,
//! `run_julia` on the Julia engine through bionet-book-check's session). The integration suite in
//! `tests/suite` applies them to everything under `tutorial/`.
#![forbid(unsafe_code)]
// Validation writes `!(x > 0.0)` on purpose: unlike `x <= 0.0` it also rejects NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod data;
pub mod expr;
pub mod reader;
pub mod repo;
pub mod run_julia;
pub mod run_ref;
pub mod text;
pub mod widgets;
