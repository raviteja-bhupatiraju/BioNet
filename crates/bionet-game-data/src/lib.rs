//! BioNet game layer without GUI (docs/plans/game.md): serde types of every `game/**` file and their
//! structural validation (`data`), the campaign resolved against the app's lessons (`campaign`), stars,
//! XP and ranks (`score`), badges (`badges`), the review deck and streaks (`review`), sandbox discovery
//! detectors (`detect`), per-profile learner data and migration (`profile`), teacher exports and the
//! class board (`teacher`), and `session::Game`, the event-driven state machine the app wraps.
//! Shared with `bionet-game-check` (no egui dependency).

#![forbid(unsafe_code)]
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod badges;
pub mod campaign;
pub mod copy;
pub mod data;
pub mod detect;
pub mod events;
pub mod level;
pub mod profile;
pub mod review;
pub mod score;
pub mod session;
pub mod sim;
pub mod teacher;

#[cfg(test)]
mod playthrough;

pub use data::{GameData, DETECTOR_IDS};
pub use events::{GameEvent, LaunchFrom};
pub use level::{LevelShape, StepKind};
pub use session::Game;
