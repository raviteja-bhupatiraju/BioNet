//! Test-only crate of lane L-game-content (docs/plans/game.md §16.1).
//!
//! `data` holds the serde types of every file under `game/` (until L-game-app's
//! `bionet-game-data` exists; the JSON Schemas in `game/schema/` describe the same shapes and
//! `schema` validates every file against them too). `repo` finds the files, `score` is a small
//! reference model of the game rules (stars, XP, ranks, badges, review deck, streak; §4, §5, §6,
//! §10) used by the scripted persona playthrough, and `text` re-exports the writing-level lint of
//! the tutorial checker. Lessons (bosses, labs) are played with the tutorial checker's runners.
#![forbid(unsafe_code)]
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod data;
pub mod repo;
pub mod schema;
pub mod score;

pub use bionet_tutorial_check::text;
