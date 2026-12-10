//! BioNet analysis library, shared by the book checker (`bionet-book-check`) and the app's
//! instruments: an evaluator and symbolic derivative for IR expressions with codegen semantics,
//! spike and trace metrics, sweep tables, 2-D phase-plane tools (vector field, nullclines, fixed
//! points, Jacobian, book §7.3.1 classification) and bifurcation scans. Pure: no I/O, no engine.
#![forbid(unsafe_code)]

pub mod bifurcation;
pub mod csv;
pub mod expr;
pub mod model;
pub mod plane;
pub mod spikes;
pub mod sweep;
pub mod trace;

pub use bifurcation::{hopf_crossings, limit_cycle_amplitude, period, scan_fixed_points, with_amplitudes, BifPoint};
pub use csv::Csv;
pub use expr::{diff, eval, eval_cond, simplify, EvalError, FnScope, Scope};
pub use model::{rk4, rk4_step, ModelError, OdeModel, Trajectory};
pub use plane::{classify, eigen2, FieldSample, FixedPoint, FixedPointKind, Nullclines, Plane};
pub use spikes::{first_spike, histogram, isi_cv, isi_mean, isis, psth, rate_hz, spike_count, spike_times, Histogram, Window};
pub use sweep::{fi_curve, first_above, linspace, monotone, Monotone, SweepTable};
pub use trace::{compare_to_reference, conduction_velocity, max_abs_diff, Trace, TraceDiff};
