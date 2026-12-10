//! BioNet lessons: JSON file format, structural validation, and a checker that grades recorded
//! simulation results and learner answers against a lesson.
//!
//! Flow for a lesson runner (host/app lane):
//! 1. `Lesson::from_json` (parse + structural validation), then `validate_with_components` with the
//!    `ComponentIr`s compiled from `components/*.bn`.
//! 2. For each step: `lesson.network_for_step(step, &learner_overrides)` -> `NetworkSpec`; load the
//!    components, `Build`, send `lesson.probe_commands()`, run `lesson.run_steps(step)` steps and
//!    collect the frames.
//! 3. `SimResults::from_frames(...)` per run; store the answers of prediction and reflection steps.
//! 4. `check(&lesson, &LessonResults)` -> `Report`.
//!
//! Specification: docs/plans/library.md sections 4 to 6. Book/tutorial extensions (optional
//! schema-1 fields: projection knobs, timed protocols, extended metrics, sweeps, instruments,
//! equations, engine routing) and the `run_plan` runner contract: docs/plans/l-lessonfmt.md.

#![forbid(unsafe_code)]
// Validation writes `!(x > 0.0)` on purpose: unlike `x <= 0.0` it also rejects NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod behaviour;
pub mod build;
pub mod check;
pub mod ext;
pub mod format;
pub mod metrics;
pub mod option_why;
pub mod plan;
pub mod refdata;
pub mod results;
pub mod sampling;
pub mod structure;
pub mod validate;
mod validate_build;
mod validate_ext;
pub mod xmetrics;

pub use behaviour::{judge, Behaviour, Verdict};
pub use build::*;
pub use check::{check, check_with, grade_answer, ConditionReport, Outcome, Report, StepReport, SweepReport, SETUP_TOL};
pub use ext::*;
pub use format::*;
pub use metrics::{evaluate, MetricError};
pub use plan::{Overrides, RunPlan, ScheduledSet, Segment};
pub use refdata::{CheckContext, RefTable};
pub use results::{LearnerAnswer, LessonResults, ProbeTrace, ResultsError, SimResults};
pub use sampling::{decimate_frame, ProbeSampling, AUTO_SAMPLE_CAP};
pub use validate::{validate, validate_with_components, LessonError, PATH_ID_PREFIX};
pub use validate_ext::csv_path_ok;
pub use xmetrics::{evaluate_curve, evaluate_x};
