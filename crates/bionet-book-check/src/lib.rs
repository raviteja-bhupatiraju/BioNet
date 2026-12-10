//! `bionet-book-check`: headless verification of the book content (docs/plans/l-harness.md).
//! Runs every book example and book lesson on the Julia engine through `bionet-host`, evaluates
//! the `book_checks` of `example.json` (schema v0) with `bionet-analysis`, and writes a JSON report
//! indexed by the Appendix-A items of docs/plans/book-gap.md.
#![forbid(unsafe_code)]

pub mod checks;
pub mod cli;
pub mod lessons;
pub mod library;
pub mod plan;
pub mod report;
pub mod schema;
pub mod session;
