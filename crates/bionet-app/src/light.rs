//! How spikes light up the canvas without strobing (DN3, M1). WCAG 2.3.1 allows three flashes a second, and a
//! projected classroom screen is far bigger than its small-area exemption assumes, so nothing large may change
//! brightness faster than that: an element whose spikes come less than a third of a second apart on screen (and
//! every element under Reduce motion) shows a steady glow instead of a flash, and a fast cell's voltage fill holds
//! steady instead of emptying at every spike.
use crate::ids::PopId;
use crate::paint::Flash;
use crate::recording::SimHistory;

/// Real time between two full flashes of one element at the least: three flashes a second.
const FULL_GAP_S: f64 = 1.0 / 3.0;
/// The full flash lasts at least this long on screen, so a fast run still shows each slow spike (D11).
const FLASH_WALL_S: f64 = 0.08;
/// The outline glow of a fast-firing element decays over this time, so steady firing is a steady glow.
const GLOW_S: f64 = 0.25;
/// A cell firing fast shows its body this full (it keeps reaching its firing line).
pub(crate) const FAST_FILL: f32 = 0.9;
/// Easing time of the fill while a cell fires fast, and of a group's glow.
const FILL_TAU_S: f64 = 0.15;
const GROUP_TAU_S: f64 = 0.3;
/// The fill falls from full to empty in no less than this.
const FILL_DROP_S: f64 = 0.12;

/// A cell's light this frame: its flash, and whether it is firing faster than three times a second on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub flash: Flash,
    pub fast: bool,
}

/// When an element's newest spike `step` was first drawn, and the real time from the spike drawn before it. A spike
/// already there when the element is first drawn (`fresh` false) counts as long ago and never lights up.
fn seen_spike(ctx: &egui::Context, key: egui::Id, step: u64, fresh: bool) -> (f64, f64) {
    let now = ctx.input(|i| i.time);
    let seen: Option<(u64, f64, f64)> = ctx.data(|d| d.get_temp(key));
    let (at, gap) = match seen {
        Some((s, at, gap)) if s == step => return (at, gap),
        Some((_, prev, _)) => (now, now - prev),
        None if fresh => (now, f64::INFINITY),
        None => (f64::NEG_INFINITY, f64::INFINITY),
    };
    ctx.data_mut(|d| d.insert_temp(key, (step, at, gap)));
    (at, gap)
}

/// The newest spike step of a cell (`Some(idx)`) or of any cell of the group (`None`), up to the shown step.
fn newest_step(history: &SimHistory, pop: PopId, idx: Option<u32>) -> Option<u64> {
    let latest = history.latest_step?;
    let steps = history.last_spike.get(&pop)?;
    let shown = |s: &&u64| **s != u64::MAX && **s <= latest;
    match idx {
        Some(i) => steps.get(i as usize).filter(shown).copied(),
        None => steps.iter().filter(shown).max().copied(),
    }
}

/// A cell's spike light (`rm` = Reduce motion). Spikes at least a third of a second apart on screen flash the whole
/// body: the simulated flash, held for `FLASH_WALL_S` of real time. Faster, and always under Reduce motion, only
/// the outline glows, decaying over `GLOW_S`.
pub fn seen_flash(ctx: &egui::Context, history: &SimHistory, pop: PopId, idx: u32, rm: bool) -> Seen {
    let Some(step) = newest_step(history, pop, Some(idx)) else { return Seen::default() };
    let sim = history.flash_level(pop, idx);
    let (at, gap) = seen_spike(ctx, egui::Id::unique(("seen_flash", pop, idx)), step, sim > 0.0);
    let since = ctx.input(|i| i.time) - at;
    // still firing fast: the next spike is due
    let fast = gap < FULL_GAP_S && since < 2.0 * FULL_GAP_S;
    // no repaint request of its own: a running sim repaints every frame, and a paused one ends the hold next frame
    let flash = if gap >= FULL_GAP_S && !rm {
        Flash { full: sim.max(((1.0 - since / FLASH_WALL_S) as f32).clamp(0.0, 1.0)), glow: 0.0 }
    } else {
        Flash { full: 0.0, glow: (-since / GLOW_S).exp() as f32 }
    };
    Seen { flash, fast }
}

/// The voltage fill a cell shows, 0..=1, from its voltage `raw`. While it fires fast the body eases to a steady,
/// nearly full fill (the reset is ignored), so the fill never pumps at the firing rate; otherwise it shows the
/// voltage, falling no faster than full to empty in `FILL_DROP_S`.
pub fn seen_fill(ctx: &egui::Context, pop: PopId, idx: u32, raw: f32, fast: bool) -> f32 {
    let key = egui::Id::unique(("seen_fill", pop, idx));
    let now = ctx.input(|i| i.time);
    let (shown, then) = ctx.data(|d| d.get_temp::<(f32, f64)>(key)).unwrap_or((raw, now));
    let dt = (now - then).max(0.0);
    let (target, next) = if fast {
        (FAST_FILL, shown + (FAST_FILL - shown) * (1.0 - (-dt / FILL_TAU_S).exp()) as f32)
    } else {
        (raw, raw.max(shown - (dt / FILL_DROP_S) as f32))
    };
    ctx.data_mut(|d| d.insert_temp(key, (next, now)));
    if (next - target).abs() > 0.002 {
        ctx.request_repaint();
    }
    next
}

/// A group's light this frame (`activity` = share of its cells that fired just now, `rm` = Reduce motion): whether
/// its cells may flash in full (its spikes come at least a third of a second apart on screen), and a steady glow
/// 0..=1 that follows how busy it is, eased over `GROUP_TAU_S`, so a group firing in step reads as a lit grid.
pub fn group_light(ctx: &egui::Context, history: &SimHistory, pop: PopId, activity: f32, rm: bool) -> (bool, f32) {
    let full = newest_step(history, pop, None).is_some_and(|step| {
        let fresh = history.latest_step.is_some_and(|l| (l - step) as f64 * history.dt_ms < crate::recording::FLASH_MS);
        seen_spike(ctx, egui::Id::unique(("seen_group", pop)), step, fresh).1 >= FULL_GAP_S
    }) && !rm;
    let key = egui::Id::unique(("group_glow", pop));
    let now = ctx.input(|i| i.time);
    let target = (5.0 * activity).min(1.0);
    let (shown, then) = ctx.data(|d| d.get_temp::<(f32, f64)>(key)).unwrap_or((0.0, now));
    let next = shown + (target - shown) * (1.0 - (-(now - then).max(0.0) / GROUP_TAU_S).exp()) as f32;
    ctx.data_mut(|d| d.insert_temp(key, (next, now)));
    if (next - target).abs() > 0.005 {
        ctx.request_repaint();
    }
    (full, next)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run one frame at app time `t` with the cell's latest spike at `step`.
    fn at<T: Default>(ctx: &egui::Context, h: &mut SimHistory, t: f64, step: u64, f: impl Fn(&egui::Context, &SimHistory) -> T) -> T {
        h.latest_step = Some(step);
        h.last_spike.insert(PopId(1), vec![step]);
        let mut out = T::default();
        ctx.run_ui(egui::RawInput { time: Some(t), ..Default::default() }, |ui| out = f(ui.ctx(), h)).textures_delta.clear();
        out
    }

    #[test]
    fn fast_firing_glows_and_never_strobes() {
        let ctx = egui::Context::default();
        let mut h = SimHistory::new(0.1);
        let flash = |rm| move |c: &egui::Context, h: &SimHistory| seen_flash(c, h, PopId(1), 0, rm);
        let first = at(&ctx, &mut h, 0.0, 10, flash(false));
        assert!(first.flash.full > 0.9 && first.flash.glow == 0.0 && !first.fast, "a first spike lights the body: {first:?}");
        // 40 spikes a second on screen: only the outline glows, and it stays lit between spikes
        let fast = at(&ctx, &mut h, 0.025, 260, flash(false));
        assert!(fast.flash.full == 0.0 && fast.flash.glow > 0.9 && fast.fast, "{fast:?}");
        let between = at(&ctx, &mut h, 0.045, 260, flash(false));
        assert!(between.flash.full == 0.0 && between.flash.glow > 0.8, "a steady glow, not a blink: {between:?}");
        // a second later, a spike after a pause flashes again (at most three full flashes a second)
        let slow = at(&ctx, &mut h, 1.045, 10_260, flash(false));
        assert!(slow.flash.full > 0.9 && !slow.fast, "{slow:?}");
        let calm = at(&ctx, &mut h, 2.0, 20_000, flash(true));
        assert!(calm.flash.full == 0.0 && calm.flash.glow > 0.9, "Reduce motion only glows: {calm:?}");
    }

    #[test]
    fn a_fast_cell_holds_its_fill_and_a_slow_one_drains() {
        let ctx = egui::Context::default();
        let mut h = SimHistory::new(0.1);
        let fill = |raw, fast| move |c: &egui::Context, _: &SimHistory| seen_fill(c, PopId(1), 0, raw, fast);
        // firing fast, the voltage jumping between reset and the firing line each frame: the fill climbs and holds
        let shown: Vec<f32> = (0..60).map(|k| at(&ctx, &mut h, k as f64 / 60.0, 0, fill(if k % 2 == 0 { 1.0 } else { 0.0 }, true))).collect();
        assert!(shown[30..].iter().all(|f| (f - FAST_FILL).abs() < 0.02), "a steady, nearly full body: {:?}", &shown[30..]);
        // slow again, the voltage reset: the body drains over FILL_DROP_S, not in one frame
        let next = at(&ctx, &mut h, 61.0 / 60.0, 0, fill(0.0, false));
        assert!(next > 0.5 * FAST_FILL, "{next}");
        let later = at(&ctx, &mut h, 61.0 / 60.0 + FILL_DROP_S, 0, fill(0.0, false));
        assert_eq!(later, 0.0);
        assert_eq!(at(&ctx, &mut h, 2.0, 0, fill(0.6, false)), 0.6, "a rising voltage shows at once");
    }

    #[test]
    fn a_group_firing_in_step_glows_instead_of_flashing() {
        let ctx = egui::Context::default();
        let mut h = SimHistory::new(0.1);
        let light = |act| move |c: &egui::Context, h: &SimHistory| group_light(c, h, PopId(1), act, false);
        assert!(at(&ctx, &mut h, 0.0, 10, light(1.0)).0, "the first spike may flash");
        // all cells at 40 a second for a second
        let frames: Vec<(bool, f32)> = (1..40).map(|k| at(&ctx, &mut h, k as f64 * 0.025, 10 + 250 * k, light(1.0))).collect();
        assert!(frames.iter().all(|(full, _)| !full), "no full flash while it fires fast");
        assert!(frames.last().unwrap().1 > 0.9, "a steady lit grid: {:?}", frames.last());
        let (_, glow) = at(&ctx, &mut h, 3.0, 10 + 250 * 40, light(0.0));
        assert!(glow < 0.1, "quiet again: {glow}");
    }
}
