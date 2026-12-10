//! Test-only crate of lane `lessons`. The integration suite in `tests/suite` checks that
//! lessons 02 to 06 parse, validate against the builtin component IRs, and pass when a correct
//! learner plays them through on the in-process reference engine (bionet-ref). See
//! docs/plans/lessons.md.
#![forbid(unsafe_code)]
