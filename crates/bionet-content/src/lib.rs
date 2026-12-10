//! BioNet content: the component library in `components/*.bn` and the example networks in
//! `examples/<slug>/` (`network.json`, `example.json`, `view.json`). This crate defines the
//! `example.json` schema, loads and validates the content, and writes engine bundles for the Julia
//! content test (`engine-julia/test/test_content.jl`). It is a test/tool crate: nothing depends on it.
#![forbid(unsafe_code)]

pub mod example;
pub mod library;

pub use example::*;
pub use library::*;
