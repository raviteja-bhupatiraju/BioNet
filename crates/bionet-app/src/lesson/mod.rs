//! Lessons in the app.
mod brake_refresher;
pub mod celebrate;
pub mod choose;
pub mod complete;
pub mod demo;
pub mod edit;
pub mod ghost;
pub mod hud;
pub mod live;
pub mod panel;
pub mod plan;
pub mod run;
pub mod structure;
pub mod tasks;
pub mod text;
pub(crate) mod voltage_pair;
#[cfg(all(test, feature = "mock"))]
pub(crate) mod playthrough;
#[cfg(all(test, feature = "mock"))]
mod build_play;
#[cfg(all(test, feature = "mock"))]
mod canvas_build;
#[cfg(all(test, feature = "mock"))]
mod complete_play;
#[cfg(all(test, feature = "mock"))]
mod project_checks;

pub use celebrate::{CelebrateEvent, Celebration};
pub use demo::DemoRun;
pub use panel::{lesson_tab_ui, LessonEvent, LessonUiCtx};
pub use run::{load_lessons, Capture, LessonEntry, LessonRun, StepState};
pub use tasks::UiCounters;
