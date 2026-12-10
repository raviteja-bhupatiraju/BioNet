//! Time-boxed animation helpers: durations, progress, the `anim_until` bookkeeping and toast phases.
pub use egui::emath::easing;

pub const HOVER_S: f32 = 0.12;
pub const TAB_S: f32 = 0.18;
pub const SEGMENT_S: f32 = 0.18;
pub const SELECT_GLOW_S: f32 = 0.15;
pub const PROGRESS_S: f32 = 0.30;
pub const TOAST_IN_S: f64 = 0.18;
pub const TOAST_OUT_S: f64 = 0.30;

pub fn dur(d: f32, reduce_motion: bool) -> f32 {
    if reduce_motion {
        0.0
    } else {
        d
    }
}

/// Normalised progress of a time-boxed animation, clamped to [0, 1].
pub fn progress(now_s: f64, start_s: f64, dur_s: f64) -> f32 {
    if dur_s <= 0.0 {
        return 1.0;
    }
    ((now_s - start_s) / dur_s).clamp(0.0, 1.0) as f32
}

/// Keeps the latest end time of all running custom animations.
#[derive(Clone, Copy, Debug, Default)]
pub struct AnimUntil(pub f64);

impl AnimUntil {
    pub fn extend(&mut self, end_s: f64) {
        if end_s > self.0 {
            self.0 = end_s;
        }
    }
    pub fn active(&self, now_s: f64) -> bool {
        now_s < self.0
    }
}

/// (x offset px, opacity) of a toast. `expires_s - total_s` is its creation time.
pub fn toast_phase(now_s: f64, expires_s: f64, total_s: f64, reduce_motion: bool) -> (f32, f32) {
    if reduce_motion {
        return (0.0, 1.0);
    }
    let start = expires_s - total_s;
    let k = progress(now_s, start, TOAST_IN_S);
    let e = easing::cubic_out(k);
    let (x, mut a) = (-16.0 * (1.0 - e), e);
    let out = progress(now_s, expires_s - TOAST_OUT_S, TOAST_OUT_S);
    if out > 0.0 {
        a = a.min(1.0 - easing::quadratic_in(out));
    }
    (x, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_clamps() {
        assert_eq!(progress(0.0, 1.0, 2.0), 0.0);
        assert_eq!(progress(5.0, 1.0, 2.0), 1.0);
        assert!((progress(2.0, 1.0, 2.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn cubic_out_mid() {
        assert_eq!(easing::cubic_out(0.5), 0.875);
    }

    #[test]
    fn toast_phases() {
        let (x, a) = toast_phase(6.0, 10.0, 4.0, false);
        assert!((x + 16.0).abs() < 1e-4 && a.abs() < 1e-4);
        let (x, a) = toast_phase(6.09, 10.0, 4.0, false);
        assert!((x + 2.0).abs() < 1e-3 && (a - 0.875).abs() < 1e-3, "{x} {a}");
        assert_eq!(toast_phase(8.0, 10.0, 4.0, false), (0.0, 1.0));
        let (_, a) = toast_phase(9.85, 10.0, 4.0, false);
        assert!((a - 0.75).abs() < 1e-3, "{a}");
        assert_eq!(toast_phase(6.0, 10.0, 4.0, true), (0.0, 1.0));
    }

    #[test]
    fn anim_until_extend() {
        let mut a = AnimUntil::default();
        a.extend(3.0);
        a.extend(2.0);
        assert_eq!(a.0, 3.0);
        assert!(a.active(2.9));
        assert!(!a.active(3.0));
    }
}
