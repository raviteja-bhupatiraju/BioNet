//! Test-only crate of lane L-stim (docs/plans/book-gap.md section 5, interface 7.2). The suite in
//! `tests/suite` compiles the `components/stim_*.bn` electrodes, checks their interface, and runs each
//! on the Julia engine, comparing the delivered current with its closed-form waveform.
//!
//! Engine tests need `BIONET_CODEGEN_JULIA` (path of the `bionet-codegen-julia` binary) and, unless
//! `julia` is on PATH, `BIONET_JULIA`. Without `BIONET_CODEGEN_JULIA` they are skipped with a message.
#![forbid(unsafe_code)]
