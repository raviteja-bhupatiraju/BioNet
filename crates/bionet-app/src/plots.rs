//! Raster and voltage plots: pure helpers (row mapping, series building, decimation) and the plot UI.
use crate::catalog::Catalog;
use crate::colors;
use crate::icons::{self, Icon};
use crate::widgets;
use crate::ids::{NeuronRef, PopId};
use crate::model::NetworkModel;
use crate::recording::SimHistory;
use crate::theme::{self, alpha, Bench};
use egui::{pos2, vec2, Color32, Pos2, Rect, Sense, Shape, Stroke, Ui};
use std::collections::BTreeMap;

pub fn row_to_neuron(row: i64, offsets: &[(PopId, u32, u32)]) -> Option<NeuronRef> {
    if row < 0 {
        return None;
    }
    offsets
        .iter()
        .find(|(_, first, size)| row >= *first as i64 && row < (*first as i64 + *size as i64))
        .map(|(pop, first, _)| NeuronRef { pop: *pop, index: (row - *first as i64) as u32 })
}

pub fn neuron_row(n: NeuronRef, offsets: &[(PopId, u32, u32)]) -> Option<u32> {
    offsets.iter().find(|(p, _, size)| *p == n.pop && n.index < *size).map(|(_, first, _)| first + n.index)
}

/// Raster points (t_ms, global row) per population, newest `cap` points overall, ascending in time per population.
pub fn raster_series(h: &SimHistory, offsets: &[(PopId, u32, u32)], t_end: f64, window: f64, cap: usize) -> BTreeMap<PopId, Vec<[f64; 2]>> {
    let mut out: BTreeMap<PopId, Vec<[f64; 2]>> = BTreeMap::new();
    for s in h.spikes_in_window(t_end, window).take(cap) {
        if let Some(row) = neuron_row(NeuronRef { pop: s.pop, index: s.idx }, offsets) {
            out.entry(s.pop).or_default().push([s.step as f64 * h.dt_ms, row as f64]);
        }
    }
    for v in out.values_mut() {
        v.reverse();
    }
    out
}

/// Index range of the samples of `tr` with `lo <= t <= hi` (t = step * dt). Samples are in step order, so the
/// window is found by bisection instead of a scan over the whole history.
pub fn trace_window(tr: &crate::recording::Trace, dt: f64, lo: f64, hi: f64) -> (usize, usize) {
    let n = tr.steps.len().min(tr.values.len());
    let a = tr.steps.partition_point(|s| (*s as f64 * dt) < lo).min(n);
    let b = tr.steps.partition_point(|s| (*s as f64 * dt) <= hi).clamp(a, n);
    (a, b)
}

/// One-pixel cells over a rect, stamped with a group number: `first` is true the first time a point of that group
/// lands in its cell (points outside the rect always count as first).
pub struct PixelCells {
    origin: Pos2,
    w: usize,
    h: usize,
    stamp: Vec<u32>,
}

impl PixelCells {
    pub fn new(rect: Rect) -> Self {
        let w = rect.width().max(0.0).ceil() as usize + 1;
        let h = rect.height().max(0.0).ceil() as usize + 1;
        PixelCells { origin: rect.min, w, h, stamp: vec![0; w * h] }
    }

    pub fn first(&mut self, p: Pos2, group: u32) -> bool {
        let (x, y) = ((p.x - self.origin.x).floor(), (p.y - self.origin.y).floor());
        if x < 0.0 || y < 0.0 || x as usize >= self.w || y as usize >= self.h {
            return true;
        }
        let s = &mut self.stamp[y as usize * self.w + x as usize];
        if *s == group {
            return false;
        }
        *s = group;
        true
    }
}

/// Min/max decimation: per contiguous bucket keep the min and max sample, ordered by x.
pub fn decimate_minmax(xs: &[f64], ys: &[f64], buckets: usize) -> Vec<[f64; 2]> {
    let n = xs.len().min(ys.len());
    if buckets == 0 || buckets * 2 >= n {
        return (0..n).map(|i| [xs[i], ys[i]]).collect();
    }
    let chunk = n.div_ceil(buckets);
    let mut out = Vec::with_capacity(buckets * 2);
    let mut start = 0;
    while start < n {
        let end = (start + chunk).min(n);
        let mut lo = start;
        let mut hi = start;
        for i in start..end {
            if ys[i] < ys[lo] {
                lo = i;
            }
            if ys[i] > ys[hi] {
                hi = i;
            }
        }
        if lo == hi {
            out.push([xs[lo], ys[lo]]);
        } else {
            let (a, b) = if lo < hi { (lo, hi) } else { (hi, lo) };
            out.push([xs[a], ys[a]]);
            out.push([xs[b], ys[b]]);
        }
        start = end;
    }
    out
}

/// The trace whose sample nearest in x has the smallest |y - p.y|, if within `y_tol`.
pub fn nearest_trace(traces: &[(NeuronRef, Vec<[f64; 2]>)], p: [f64; 2], y_tol: f64) -> Option<NeuronRef> {
    let mut best: Option<(NeuronRef, f64)> = None;
    for (n, pts) in traces {
        let Some(s) = pts.iter().min_by(|a, b| (a[0] - p[0]).abs().total_cmp(&(b[0] - p[0]).abs())) else { continue };
        let dy = (s[1] - p[1]).abs();
        if dy <= y_tol && best.is_none_or(|(_, d)| dy < d) {
            best = Some((*n, dy));
        }
    }
    best.map(|(n, _)| n)
}

pub const RASTER_POINT_CAP: usize = 100_000;

#[derive(Clone, Debug, Default)]
pub struct PlotView {
    pub t_end: f64,
    pub hover_t: Option<f64>,
    pub review_t: Option<f64>,
}

/// Data <-> screen transform of one plot. y0 is at rect.bottom, y1 at rect.top.
#[derive(Clone, Copy, Debug)]
pub struct PlotXf {
    pub rect: Rect,
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

impl PlotXf {
    pub fn to_screen(&self, x: f64, y: f64) -> Pos2 {
        let fx = (x - self.x0) / (self.x1 - self.x0);
        let fy = (y - self.y0) / (self.y1 - self.y0);
        pos2(self.rect.left() + fx as f32 * self.rect.width(), self.rect.bottom() - fy as f32 * self.rect.height())
    }
    pub fn from_screen(&self, p: Pos2) -> (f64, f64) {
        let fx = (p.x - self.rect.left()) as f64 / self.rect.width() as f64;
        let fy = (self.rect.bottom() - p.y) as f64 / self.rect.height() as f64;
        (self.x0 + fx * (self.x1 - self.x0), self.y0 + fy * (self.y1 - self.y0))
    }
}

/// Tick positions: step = 10^floor(log10(raw)) * m, m the smallest of {1, 2, 5, 10} with step >= raw.
pub fn nice_ticks(lo: f64, hi: f64, target: usize) -> Vec<f64> {
    if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) || target == 0 {
        return Vec::new();
    }
    let raw = (hi - lo) / target as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let m = [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| mag * m >= raw - 1e-12).unwrap_or(10.0);
    let step = mag * m;
    let mut k = (lo / step - 1e-9).ceil();
    let mut out = Vec::new();
    while k * step <= hi + step * 1e-9 {
        out.push(k * step);
        k += 1.0;
    }
    out
}

/// Pixel bands of each population, row 0 at `top`.
/// One raster band: a group's rows between `y0` and `y1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub pop: PopId,
    pub size: u32,
    pub y0: f32,
    pub y1: f32,
}

impl Band {
    fn row_h(&self) -> f32 {
        (self.y1 - self.y0) / self.size.max(1) as f32
    }
    pub fn y_of(&self, idx: u32) -> f32 {
        self.y0 + (idx as f32 + 0.5) * self.row_h()
    }
}

/// A group in the raster: (pop, size, is an input).
pub type RasterGroup = (PopId, u32, bool);

/// Most of the raster an input group (random spikes, a beat) may take while built neurons share it (D12).
pub const INPUT_SHARE_MAX: f32 = 0.35;
/// The smallest band, so a one-cell neuron is a readable, labelled row next to a big group.
pub const BAND_MIN_H: f32 = 18.0;

/// Heights for `sizes` in `space`, proportional to size with a floor of `min_h` each.
fn share_out(sizes: &[u32], space: f32, min_h: f32) -> Vec<f32> {
    let mut fixed = vec![false; sizes.len()];
    loop {
        let free: f32 = space - fixed.iter().filter(|f| **f).count() as f32 * min_h;
        let weight: u32 = sizes.iter().zip(&fixed).filter(|(_, f)| !**f).map(|(s, _)| *s).sum();
        let h: Vec<f32> = sizes.iter().zip(&fixed).map(|(s, f)| if *f { min_h } else { free * *s as f32 / weight.max(1) as f32 }).collect();
        let newly: Vec<usize> = (0..sizes.len()).filter(|&k| !fixed[k] && h[k] < min_h).collect();
        if newly.is_empty() {
            return h;
        }
        newly.into_iter().for_each(|k| fixed[k] = true);
    }
}

/// Raster bands in drawing order: inputs on top, then neurons (the caller orders each class, e.g. left to right on
/// the canvas). Inputs take at most `INPUT_SHARE_MAX` of the height while neurons are present, and every band is at
/// least `BAND_MIN_H` tall when the room allows it (D12).
pub fn raster_bands(groups: &[RasterGroup], top: f32, bottom: f32) -> Vec<Band> {
    if groups.is_empty() {
        return Vec::new();
    }
    let h = (bottom - top).max(1.0);
    let min_h = BAND_MIN_H.min(h / groups.len() as f32);
    let (ins, outs): (Vec<RasterGroup>, Vec<RasterGroup>) = groups.iter().partition(|g| g.2);
    let size_of = |gs: &[RasterGroup]| gs.iter().map(|g| g.1.max(1)).sum::<u32>() as f32;
    let in_space = match (ins.is_empty(), outs.is_empty()) {
        (true, _) => 0.0,
        (false, true) => h,
        (false, false) => {
            let fair = h * size_of(&ins) / (size_of(&ins) + size_of(&outs));
            fair.min(h * INPUT_SHARE_MAX).max(ins.len() as f32 * min_h).min(h - outs.len() as f32 * min_h)
        }
    };
    let mut y = top;
    let mut out = Vec::with_capacity(groups.len());
    for (gs, space) in [(&ins, in_space), (&outs, h - in_space)] {
        let sizes: Vec<u32> = gs.iter().map(|g| g.1.max(1)).collect();
        for (g, gh) in gs.iter().zip(share_out(&sizes, space, min_h)) {
            out.push(Band { pop: g.0, size: g.1, y0: y, y1: y + gh });
            y += gh;
        }
    }
    out
}

/// The model's groups for the raster: inputs, then neurons, each class left to right on the canvas.
pub fn raster_groups(model: &NetworkModel, catalog: &Catalog) -> Vec<RasterGroup> {
    let mut g: Vec<(RasterGroup, f32, f32)> = model
        .pops
        .values()
        .map(|p| {
            let input = catalog.get(&p.component).is_some_and(|c| c.kind == bionet_core::ir::Kind::Input);
            ((p.id, p.size, input), p.pos.x, p.pos.y)
        })
        .collect();
    g.sort_by(|a, b| b.0 .2.cmp(&a.0 .2).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
    g.into_iter().map(|(g, _, _)| g).collect()
}

/// The neuron drawn at height `y`, if any.
pub fn band_neuron_at(bands: &[Band], y: f32) -> Option<NeuronRef> {
    let b = bands.iter().find(|b| y >= b.y0 && y < b.y1)?;
    let idx = (((y - b.y0) / b.row_h()).floor() as u32).min(b.size.saturating_sub(1));
    Some(NeuronRef { pop: b.pop, index: idx })
}

/// The firing lines (v_th) to draw: the focused neuron's group, else every traced one-cell group, without repeats.
fn firing_lines(cx: &PlotsCtx, traces: &[(NeuronRef, Vec<[f64; 2]>)]) -> Vec<f64> {
    let pops: Vec<PopId> = match cx.focus {
        Some(f) => vec![f.pop],
        None => traces.iter().map(|(n, _)| n.pop).filter(|p| cx.model.pops.get(p).is_some_and(|q| q.size == 1)).collect(),
    };
    let mut out: Vec<f64> = Vec::new();
    for pop in pops {
        if let Some(v) = pop_vth(cx, pop).filter(|v| !out.iter().any(|o| (o - v).abs() < 1e-9)) {
            out.push(v);
        }
    }
    out
}

/// A group's firing line (v_th): its own value, else its component's default.
fn pop_vth(cx: &PlotsCtx, pop: PopId) -> Option<f64> {
    let p = cx.model.pops.get(&pop)?;
    cx.model.param(pop, "v_th").or_else(|| cx.catalog.get(&p.component).and_then(|c| c.params.iter().find(|d| d.name == "v_th").map(|d| d.default)))
}

/// A voltage in the plot's words: one decimal and a true minus sign ("\u{2212}64.2 mV").
pub fn mv_text(v: f64) -> String {
    format!("{v:.1} mV").replace('-', "\u{2212}")
}

/// The name of a traced neuron: the part's name, or "name · cell k" for a cell of a group.
fn trace_name(cx: &PlotsCtx, n: NeuronRef) -> String {
    match cx.model.pops.get(&n.pop) {
        Some(p) if p.size == 1 => p.name.clone(),
        Some(p) => format!("{} \u{b7} cell {}", p.name, n.index),
        None => String::new(),
    }
}

/// One plot of the voltage card: the shared plot, or one neuron's lane (DN1).
struct VoltPane {
    area: Rect,
    xf: PlotXf,
    /// The traces it draws (indices into the card's traces).
    idx: std::ops::Range<usize>,
    zoomed: bool,
    lane: bool,
}

/// The voltage card's panes: one lane per one-cell neuron, each with its own y-range and zoom, when 2 to
/// `MAX_LANES` of them are traced and the lanes fit. When they do not fit, the focused neuron (else the one the
/// lesson step watches) gets the whole plot with its own zoom, the others stay as legend chips (M2); else one
/// shared plot.
fn volt_panes(cx: &PlotsCtx, traces: &[(NeuronRef, Vec<[f64; 2]>)], area: Rect, x0: f64, x1: f64) -> Vec<VoltPane> {
    let one_cell = traces.iter().all(|(n, _)| cx.model.pops.get(&n.pop).is_some_and(|p| p.size == 1));
    let focus = cx.focus.and_then(|f| traces.iter().position(|(n, _)| *n == f));
    let solo = focus.or_else(|| traces.iter().position(|(n, _)| Some(n.pop) == cx.watched)).filter(|_| one_cell && (2..=MAX_LANES).contains(&traces.len()));
    let pane = |a: Rect, idx: std::ops::Range<usize>, lane: bool| {
        let (y0, y1, zoomed) = y_range(&traces[idx.clone()]);
        VoltPane { area: a, xf: PlotXf { rect: a, x0, x1, y0, y1 }, idx, zoomed, lane }
    };
    match lane_heights(traces.len(), focus, area.height()).filter(|_| one_cell) {
        Some(hs) => {
            let mut y = area.top();
            hs.iter()
                .enumerate()
                .map(|(k, h)| {
                    let a = Rect::from_min_max(pos2(area.left(), y), pos2(area.right(), y + h));
                    y += h + LANE_GAP;
                    pane(a, k..k + 1, true)
                })
                .collect()
        }
        None => vec![pane(area, solo.map_or(0..traces.len(), |k| k..k + 1), false)],
    }
}

/// Grid, firing line, evidence, traces and (for a lane) the neuron's name and voltage of one pane.
fn paint_volt_pane(vp: &egui::Painter, cx: &PlotsCtx, traces: &[(NeuronRef, Vec<[f64; 2]>)], pane: &VoltPane, k: usize, pt: PlotText) {
    let b = cx.bench;
    let (a, xf) = (pane.area, &pane.xf);
    let sub = &traces[pane.idx.clone()];
    if pane.lane && k % 2 == 1 {
        vp.rect_filled(a, 0.0, b.plot_band_alt);
    }
    let yt = nice_ticks(xf.y0, xf.y1, if a.height() >= 90.0 { 4 } else { 2 });
    let ystep = if yt.len() > 1 { yt[1] - yt[0] } else { 1.0 };
    for v in &yt {
        let y = xf.to_screen(xf.x0, *v).y;
        vp.line_segment([pos2(a.left(), y), pos2(a.right(), y)], Stroke::new(1.0, b.plot_grid));
        vp.text(pos2(a.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), pt.mono(10.5), b.axis_text);
    }
    // the firing line of the lane's neuron; on a shared plot the focused neuron's, else every traced cell's (D2)
    let vths = match sub.first() {
        Some((n, _)) if pane.lane => pop_vth(cx, n.pop).into_iter().collect(),
        _ => firing_lines(cx, traces),
    };
    for vth in vths {
        if vth >= xf.y0 && vth <= xf.y1 {
            let y = xf.to_screen(xf.x0, vth).y;
            for seg in crate::paint::dashed_polyline(&[pos2(a.left(), y), pos2(a.right(), y)], 6.0, 4.0) {
                vp.line_segment(seg, Stroke::new(1.0, alpha(b.highlight, 170)));
            }
            vp.text(pos2(a.right() - 2.0, y - 2.0), egui::Align2::RIGHT_BOTTOM, "firing line", pt.prop(10.0), b.highlight);
        }
    }
    if pane.zoomed {
        vp.text(pos2(a.right() - 2.0, a.top() + 2.0), egui::Align2::RIGHT_TOP, "zoomed in", pt.prop(10.0), b.card_sub);
    }
    let clip = vp.with_clip_rect(a);
    for (pop, t0, t1) in &cx.evidence {
        if sub.iter().any(|(n, _)| n.pop == *pop) {
            let (xa, xz) = (xf.to_screen(*t0, 0.0).x.max(a.left()), xf.to_screen(*t1, 0.0).x.min(a.right()));
            if xz > xa {
                clip.rect_filled(Rect::from_min_max(pos2(xa, a.top()), pos2(xz, a.bottom())), 0.0, alpha(b.highlight, 18));
            }
        }
    }
    for (n, pts) in sub {
        if pts.len() < 2 {
            continue;
        }
        let col = pop_col(cx, n.pop);
        // full colour and 2 px in a lane or when focused; a shared plot fades the others a little (never on white)
        let stroke = match (pane.lane || sub.len() == 1 || Some(*n) == cx.focus, b.light) {
            (true, _) => Stroke::new(2.0, col),
            (false, true) => Stroke::new(1.6, col),
            (false, false) => Stroke::new(1.4, alpha(col, 170)),
        };
        clip.add(Shape::line(pts.iter().map(|p| xf.to_screen(p[0], p[1])).collect(), stroke));
    }
    if let Some((n, pts)) = sub.first().filter(|_| pane.lane) {
        // the name tag sits on the plot's background, above the grid, firing line and trace
        let name = vp.layout_no_wrap(trace_name(cx, *n), pt.bold(11.5), pop_col(cx, n.pop));
        let val = vp.layout_no_wrap(pts.last().map(|v| mv_text(v[1])).unwrap_or_default(), pt.mono(10.5), b.card_sub);
        let at = a.left_top() + vec2(4.0, 2.0);
        let tag = Rect::from_min_size(at, vec2(name.size().x + 8.0 + val.size().x + 8.0, name.size().y + 2.0));
        vp.rect_filled(tag, 4.0, alpha(b.plot_bg, 230));
        let wn = name.size().x;
        vp.galley(at + vec2(4.0, 1.0), name, pop_col(cx, n.pop));
        vp.galley(at + vec2(4.0 + wn + 6.0, 2.0), val, b.card_sub);
    }
}

/// A trace that moves only a little (all of it within 3 mV) gets a y-range of its own
/// data plus 1 mV, so the bump the card talks about can be seen (D2). None = use the usual range.
pub fn small_change_range(traces: &[(NeuronRef, Vec<[f64; 2]>)]) -> Option<(f64, f64)> {
    let ys = traces.iter().flat_map(|(_, p)| p.iter().map(|q| q[1]));
    let (lo, hi) = ys.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), y| (lo.min(y), hi.max(y)));
    let span = hi - lo;
    (span.is_finite() && span > 0.2 && span < 3.0).then_some((lo - 1.0, hi + 1.0))
}

/// The y-range of a plot or lane: the zoomed small-change range when it applies, else `voltage_range`.
fn y_range(traces: &[(NeuronRef, Vec<[f64; 2]>)]) -> (f64, f64, bool) {
    match small_change_range(traces) {
        Some((lo, hi)) => (lo, hi, true),
        None => {
            let (lo, hi) = voltage_range(traces);
            (lo, hi, false)
        }
    }
}

/// Most one-cell neurons the voltage card draws in lanes of their own (DN1); more share one plot.
pub const MAX_LANES: usize = 4;
/// Lowest lane that still reads as a plot.
pub const LANE_MIN_H: f32 = 34.0;
const LANE_GAP: f32 = 8.0;

/// Heights of the stacked voltage lanes for `n` one-cell neurons in `height` px (gaps excluded): the focused lane
/// takes 60 %, the others share the rest. None = draw one shared plot (one trace, more than `MAX_LANES`, or lanes
/// lower than `LANE_MIN_H`).
pub fn lane_heights(n: usize, focus: Option<usize>, height: f32) -> Option<Vec<f32>> {
    if !(2..=MAX_LANES).contains(&n) {
        return None;
    }
    let room = height - LANE_GAP * (n - 1) as f32;
    let even = vec![room / n as f32; n];
    let focused = focus.filter(|f| *f < n).map(|f| (0..n).map(|k| if k == f { 0.6 * room } else { 0.4 * room / (n - 1) as f32 }).collect::<Vec<f32>>());
    // a focused lane that would squeeze the others below the minimum gives up its extra room
    focused.into_iter().chain([even]).find(|hs| hs.iter().all(|h| *h >= LANE_MIN_H))
}

/// Default (-75, -45); otherwise the data range padded by 2, snapped outward to multiples of 5, united with the default.
pub fn voltage_range(traces: &[(NeuronRef, Vec<[f64; 2]>)]) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (_, pts) in traces {
        for p in pts {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
        }
    }
    if !lo.is_finite() {
        return (-75.0, -45.0);
    }
    let lo = ((lo - 2.0) / 5.0).floor() * 5.0;
    let hi = ((hi + 2.0) / 5.0).ceil() * 5.0;
    (lo.min(-75.0), hi.max(-45.0))
}

pub fn format_tick(v: f64, step: f64) -> String {
    let decimals = (-step.log10().floor()).max(0.0) as usize;
    let s = format!("{v:.decimals$}");
    match s.strip_prefix('-') {
        Some(rest) if rest.chars().all(|c| c == '0' || c == '.') => rest.to_string(),
        _ => s,
    }
}

pub fn raster_readout(t: f64, n: Option<(&str, u32)>) -> String {
    match n {
        Some((name, i)) => format!("{t:.1} ms \u{b7} {name} #{i}"),
        None => format!("{t:.1} ms"),
    }
}

pub fn voltage_readout(t: f64, hit: Option<(&str, u32, f64)>) -> String {
    match hit {
        Some((name, i, v)) => format!("{t:.1} ms \u{b7} {name} #{i} \u{b7} {v:.1} mV"),
        None => format!("{t:.1} ms"),
    }
}

pub struct PlotsCtx<'a> {
    pub model: &'a NetworkModel,
    pub history: &'a SimHistory,
    pub catalog: &'a Catalog,
    pub focus: Option<NeuronRef>,
    pub window_ms: &'a mut f64,
    pub follow: &'a mut bool,
    pub running: bool,
    pub view: &'a mut PlotView,
    pub pop_colors: &'a std::collections::BTreeMap<PopId, Color32>,
    pub bench: Bench,
    pub now_s: f64,
    /// Lab tools are on: the research instruments can be added beside the Scope.
    pub lab_tools: bool,
    /// Where the step's checks look: (group, from, to) ms, highlighted on both plots (D2).
    pub evidence: Vec<(PopId, f64, f64)>,
    /// The group whose voltage the lesson step checks: the Voltage card opens on it, and its neuron keeps a plot of
    /// its own when the lanes do not fit (M2).
    pub watched: Option<PopId>,
    /// The open lesson and step: each step opens the compact Scope on its own tab (Voltage when it watches one).
    pub lesson_step: Option<(usize, usize)>,
}

const HEADER_H: f32 = 26.0;
/// Below this Scope height the two cards share the strip as tabs.
pub const COMPACT_BELOW_H: f32 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScopeTab {
    Spikes,
    Voltage,
}
/// Where the compact Scope keeps its tab: one per lesson step, so each step opens on its own default.
pub(crate) fn compact_tab_id(lesson_step: Option<(usize, usize)>) -> egui::Id {
    egui::Id::unique(("scope_compact_tab", lesson_step))
}

/// Room kept free at the right of the Scope header for the window buttons (100 ms / 500 ms / 2 s).
pub const LEGEND_RESERVE: f32 = 230.0;
const GAP: f32 = 12.0;

/// Plot text sizes and the gutters that hold them (Settings > Plot text size, read from `theme::plot_text`). Every
/// text the plot painters of this file draw is sized here; at `k = 1.0` (Normal) the plots are exactly as before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotText {
    pub k: f32,
}

impl PlotText {
    pub const NORMAL: PlotText = PlotText { k: 1.0 };
    pub fn of(ctx: &egui::Context) -> PlotText {
        PlotText { k: theme::plot_text(ctx) }
    }
    /// A Normal-size length (points) at this scale.
    pub fn px(self, normal: f32) -> f32 {
        normal * self.k
    }
    pub fn prop(self, normal: f32) -> egui::FontId {
        egui::FontId::proportional(self.px(normal))
    }
    pub fn mono(self, normal: f32) -> egui::FontId {
        egui::FontId::monospace(self.px(normal))
    }
    pub fn bold(self, normal: f32) -> egui::FontId {
        egui::FontId::new(self.px(normal), theme::bold())
    }
}

fn pop_col(cx: &PlotsCtx, p: PopId) -> Color32 {
    cx.pop_colors.get(&p).copied().unwrap_or(colors::POP_OTHER)
}

fn card_frame(painter: &egui::Painter, card: Rect, b: &Bench, title: &str, pt: PlotText) {
    painter.rect(card, egui::CornerRadius::same(theme::R_LG), b.plot_bg, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    painter.text(card.min + vec2(12.0, pt.px(13.0)), egui::Align2::LEFT_CENTER, title, pt.bold(12.0), b.card_title);
}

fn plot_area(card: Rect, pt: PlotText) -> Rect {
    Rect::from_min_max(card.min + vec2(pt.px(58.0), pt.px(26.0)), card.max - vec2(10.0, pt.px(24.0)))
}

/// Left gutter of the raster card: room for the longest group name (11.5 pt bold) plus 16 px, at least the standard
/// 58 px and at most 30 % of the card (a longer name still ends in "…").
pub fn raster_gutter(name_w: f32, card_w: f32) -> f32 {
    raster_gutter_at(name_w, card_w, 1.0)
}

/// `raster_gutter` at plot text scale `k`: the 58 px minimum grows with the text.
pub fn raster_gutter_at(name_w: f32, card_w: f32, k: f32) -> f32 {
    let min = 58.0 * k;
    (name_w + 16.0).clamp(min, (card_w * 0.3).max(min))
}

/// The raster's plot area: like `plot_area`, with the left gutter sized for the group names.
fn raster_area(card: Rect, name_w: f32, pt: PlotText) -> Rect {
    let mut a = plot_area(card, pt);
    a.min.x = card.min.x + raster_gutter_at(name_w, card.width(), pt.k);
    a
}

/// From this simulated time on, the Scope's time axis counts seconds ("51.1 s", not "51100"; DN2).
pub const SECONDS_FROM_MS: f64 = 10_000.0;

/// The time axis label and the factor from ms to its unit.
pub fn time_axis_unit(x1_ms: f64) -> (&'static str, f64) {
    if x1_ms >= SECONDS_FROM_MS { ("t (s)", 1e-3) } else { ("t (ms)", 1.0) }
}

fn draw_x_axis(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, pt: PlotText) {
    let (label, k) = time_axis_unit(xf.x1);
    draw_x_axis_scaled(painter, area, xf, b, label, k, pt);
}

fn draw_x_axis_labeled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str, pt: PlotText) {
    draw_x_axis_scaled(painter, area, xf, b, label, 1.0, pt);
}

/// The x axis with ticks in data units times `k`.
fn draw_x_axis_scaled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str, k: f64, pt: PlotText) {
    // The axis label ends 1 px above the card's 24 px bottom gutter, so its descenders are never clipped (review
    // D16); tick numbers that would run into it are skipped.
    let lg = painter.layout_no_wrap(label.to_string(), pt.prop(11.0), b.axis_text);
    let label_left = area.right() - lg.size().x;
    let ticks = nice_ticks(xf.x0 * k, xf.x1 * k, 6);
    let step = if ticks.len() > 1 { ticks[1] - ticks[0] } else { 1.0 };
    let mut last_right = f32::NEG_INFINITY;
    for t in ticks {
        let x = xf.to_screen(t / k, xf.y0).x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], Stroke::new(1.0, b.plot_grid));
        let g = painter.layout_no_wrap(format_tick(t, step), pt.mono(10.5), b.axis_text);
        let left = x - g.size().x / 2.0;
        if left > last_right + 4.0 && left + g.size().x <= area.right() + 6.0 && left + g.size().x <= label_left - 6.0 {
            last_right = left + g.size().x;
            painter.galley(pos2(left, area.bottom() + 3.0), g, b.axis_text);
        }
    }
    let label_top = area.bottom() + pt.px(23.0) - lg.size().y;
    painter.galley(pos2(label_left, label_top), lg, b.axis_text);
}

fn readout_chip(painter: &egui::Painter, card: Rect, pointer: Pos2, text: &str, b: &Bench, pt: PlotText) {
    let g = painter.layout_no_wrap(text.to_string(), pt.prop(12.0), b.card_title);
    let size = g.size() + vec2(12.0, 6.0);
    let mut min = pointer + vec2(12.0, 12.0);
    if min.x + size.x > card.right() - 2.0 {
        min.x = pointer.x - 12.0 - size.x;
    }
    if min.y + size.y > card.bottom() - 2.0 {
        min.y = pointer.y - 12.0 - size.y;
    }
    let r = Rect::from_min_size(min, size);
    painter.rect(r, egui::CornerRadius::same(6), b.chip_bg, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    painter.galley(r.min + vec2(6.0, 3.0), g, b.card_title);
}

/// Empty-state texts of the two plot cards: (long, short, tiny) for wide, narrow and very narrow cards.
pub type EmptyTexts = (&'static str, &'static str, &'static str);
pub const RASTER_EMPTY: EmptyTexts = ("Add a part from the shelf to see its spikes here.", "Add a part to see spikes.", "Add a part.");
pub const RASTER_PRESS_RUN: EmptyTexts = ("Press Run to see spikes here.", "Press Run to see spikes.", "Press Run.");
pub const VOLTAGE_EMPTY: EmptyTexts = ("Click a neuron to see its voltage here.", "Click a neuron to see its voltage.", "Click a neuron.");
/// A neuron drawn as a cell is always recorded: it only waits for a run (D3).
pub const VOLTAGE_PRESS_RUN: EmptyTexts = ("Press Run to see the voltage here.", "Press Run to see the voltage.", "Press Run.");
/// A neuron is recorded but has no samples yet (B18).
pub const VOLTAGE_FOCUSED: EmptyTexts = ("Recording the neuron you clicked. Press Run or Step to see its voltage.", "Press Run to see its voltage.", "Press Run.");
/// The simulation ran, and no neuron has spiked at all (B9).
pub const RASTER_NO_SPIKES: EmptyTexts = ("No spikes yet. Give it a bigger push or a stronger link.", "No spikes yet: not enough input.", "No spikes yet.");
/// Spikes happened, but none in the time window shown.
pub const RASTER_NO_SPIKES_HERE: EmptyTexts = ("No spikes in this time window. Double-click the plot to jump back to now.", "No spikes in this window.", "No spikes here.");

/// The raster's empty-state text: none while spikes are in view. `ran`: the clock has moved; `ever_spiked`: any
/// neuron spiked since the last build.
pub fn raster_empty(total_rows: u32, any_in_window: bool, ran: bool, ever_spiked: bool) -> Option<EmptyTexts> {
    if total_rows == 0 {
        Some(RASTER_EMPTY)
    } else if any_in_window {
        None
    } else if !ran {
        Some(RASTER_PRESS_RUN)
    } else if ever_spiked {
        Some(RASTER_NO_SPIKES_HERE)
    } else {
        Some(RASTER_NO_SPIKES)
    }
}

/// The voltage card's empty-state text: none while a trace has samples. `recorded`: a neuron is recorded without a
/// click (a one-cell neuron is always recorded).
pub fn voltage_empty(has_samples: bool, focused: bool, recorded: bool) -> Option<EmptyTexts> {
    if has_samples {
        None
    } else if focused {
        Some(VOLTAGE_FOCUSED)
    } else if recorded {
        Some(VOLTAGE_PRESS_RUN)
    } else {
        Some(VOLTAGE_EMPTY)
    }
}
/// Narrowest line the long (short) empty-state text wraps to before a shorter text is used instead.
pub const EMPTY_LONG_W: f32 = 180.0;
pub const EMPTY_SHORT_W: f32 = 110.0;

/// Which empty-state text fits lines `line` px wide (polish item 6: no one-word-per-line columns at 900-1024 px
/// windows): the longest text whose lines are at least `EMPTY_*_W` wide and whose widest word (`word_w`) fits.
pub fn empty_text(texts: EmptyTexts, line: f32, word_w: &dyn Fn(&str) -> f32) -> &'static str {
    let fits = |t: &str| t.split_whitespace().all(|word| word_w(word) <= line);
    if line >= EMPTY_LONG_W && fits(texts.0) {
        texts.0
    } else if line >= EMPTY_SHORT_W && fits(texts.1) {
        texts.1
    } else {
        texts.2
    }
}

/// Paint the empty-state text centred in the plot `area`, wrapped between words. When the plot is too narrow even
/// for the short text, the text uses the whole `card` width on a backdrop (axis labels do not show through).
/// Returns its size.
fn empty_note(p: &egui::Painter, card: Rect, area: Rect, texts: EmptyTexts, col: Color32, bg: Color32, pt: PlotText) -> egui::Vec2 {
    let size = pt.px(if card.width() < 240.0 { 11.5 } else { 13.0 });
    let font = egui::FontId::proportional(size);
    let in_plot = area.width() - 16.0 >= pt.px(EMPTY_SHORT_W);
    let line = if in_plot { area.width() - 16.0 } else { card.width() - 12.0 }.clamp(30.0, pt.px(360.0));
    let word_w = |w: &str| p.layout_no_wrap(w.to_string(), font.clone(), col).size().x;
    // the choice of text works in Normal-size units, so every plot text size picks it by words per line
    let text = empty_text(texts, line / pt.k, &|w: &str| word_w(w) / pt.k);
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font, col, line);
    job.halign = egui::Align::Center;
    let g = p.layout_job(job);
    let sz = g.size();
    let cx = if in_plot { area.center().x } else { card.center().x };
    if !in_plot {
        p.rect_filled(Rect::from_center_size(pos2(cx, area.center().y), sz + vec2(8.0, 4.0)), 4.0, bg);
    }
    p.galley(pos2(cx, area.center().y - sz.y / 2.0), g, col);
    sz
}

/// Most legend chips a figure shows; more series are summed up as "+N more".
pub const FIG_LEGEND_MAX: usize = 6;

/// How many legend chips of widths `widths` fit in `room` px (chips `gap` apart), with at most `max` chips and room
/// for the "+N more" label (`more_w(n)` px) when some are left out. Returns (shown, hidden).
pub fn legend_fit(widths: &[f32], room: f32, gap: f32, more_w: &dyn Fn(usize) -> f32, max: usize) -> (usize, usize) {
    let n = widths.len();
    let mut shown = if n > max { max.saturating_sub(1) } else { n };
    loop {
        let hidden = n - shown;
        let used: f32 = widths[..shown].iter().map(|w| w + gap).sum::<f32>() + if hidden > 0 { more_w(hidden) } else { 0.0 };
        if used <= room || shown == 0 {
            return if used <= room { (shown, hidden) } else { (0, 0) };
        }
        shown -= 1;
    }
}

/// The legend's "more" label for `left` groups in `room` px: "+3 more", else "+3", else nothing.
pub fn legend_more_label(left: usize, room: f32, width: &dyn Fn(&str) -> f32) -> Option<String> {
    [format!("+{left} more"), format!("+{left}")].into_iter().find(|s| width(s) <= room)
}

/// Raster (left) and voltage (right). Returns a neuron the user clicked, if any.
pub fn plots_ui(ui: &mut Ui, cx: &mut PlotsCtx) -> Option<NeuronRef> {
    let b = cx.bench;
    let t = theme::tokens(ui.ctx());
    let pt = PlotText::of(ui.ctx());
    let mut focus_req = None;
    // The panel's content size must equal its current size: take the available rect once and fill it exactly.
    let area = ui.available_rect_before_wrap();
    let t_now = cx.history.t_ms();
    let window = *cx.window_ms;
    if *cx.follow {
        cx.view.t_end = t_now.max(window);
        cx.view.review_t = None;
    }
    cx.view.t_end = cx.view.t_end.clamp(window, t_now.max(window));
    let t_end = cx.view.t_end;
    let (x0, x1) = (t_end - window, t_end);

    // a short strip (900x600 windows) shows one card at a time, picked by Spikes | Voltage (D16)
    let compact = area.height() < COMPACT_BELOW_H;
    let tab_id = compact_tab_id(cx.lesson_step);
    let mut tab: ScopeTab = ui.data(|d| d.get_temp(tab_id)).unwrap_or(if cx.focus.is_some() || cx.watched.is_some() { ScopeTab::Voltage } else { ScopeTab::Spikes });
    // header
    let header = Rect::from_min_size(area.min, vec2(area.width(), HEADER_H));
    let mut hdr = ui.new_child(egui::UiBuilder::new().max_rect(header).layout(egui::Layout::left_to_right(egui::Align::Center)));
    {
        let mut w = *cx.window_ms;
        let (_, ch) = egui::containers::Sides::new().show(
            &mut hdr,
            |ui| {
                if compact {
                    widgets::segmented(ui, &mut tab, &[(ScopeTab::Spikes, "Spikes"), (ScopeTab::Voltage, "Voltage")]);
                } else {
                    ui.label(theme::overline("SPIKES", &t));
                }
                // the legend stops before the window buttons and says how many groups it left out (P2-19)
                let limit = header.right() - LEGEND_RESERVE;
                let n = cx.model.pops.len();
                let text_w = |ui: &Ui, s: &str| ui.painter().layout_no_wrap(s.to_string(), pt.prop(12.0), t.text_muted).size().x;
                for (k, (id, p)) in cx.model.pops.iter().enumerate() {
                    let w = text_w(ui, &p.name) + 22.0;
                    let more_w = if k + 1 < n { text_w(ui, &format!("+{} more", n - k - 1)) + 8.0 } else { 0.0 };
                    if ui.cursor().min.x + w + more_w > limit {
                        let names: Vec<&str> = cx.model.pops.values().skip(k).map(|p| p.name.as_str()).collect();
                        let room = limit - ui.cursor().min.x;
                        // "+3 more", or "+3" when even that does not fit (never a clipped "+3 mo"; polish item 6)
                        if let Some(label) = legend_more_label(n - k, room, &|s: &str| text_w(ui, s)) {
                            ui.label(theme::muted(label, &t).size(pt.px(12.0))).on_hover_text(names.join(", "));
                        }
                        break;
                    }
                    widgets::swatch(ui, pop_col(cx, *id));
                    ui.label(theme::muted(&p.name, &t).size(pt.px(12.0)));
                }
            },
            |ui| {
                // a lesson run sets the window to its own length: shown as one more, selected choice (D2)
                let fit = crate::ribbon::time_text(w);
                let mut opts = vec![(100.0, "100 ms"), (500.0, "500 ms"), (2000.0, "2 s")];
                if !opts.iter().any(|(v, _)| *v == w) {
                    opts.insert(0, (w, fit.as_str()));
                }
                widgets::segmented(ui, &mut w, &opts)
            },
        );
        if ch {
            *cx.window_ms = w;
        }
    }

    let cards_h = (area.height() - HEADER_H - 8.0).max(40.0);
    let cards = Rect::from_min_size(area.min + vec2(0.0, HEADER_H + 4.0), vec2(area.width(), cards_h));
    let (raster_card, volt_card) = if compact {
        ui.data_mut(|d| d.insert_temp(tab_id, tab));
        // the hidden card is laid out below the strip, where the panel's clip hides it and no pointer reaches it
        let hidden = cards.translate(vec2(0.0, 10_000.0));
        if tab == ScopeTab::Spikes { (cards, hidden) } else { (hidden, cards) }
    } else {
        let rw = ((cards.width() - GAP) * 0.55).max(100.0);
        let raster_card = Rect::from_min_size(cards.min, vec2(rw, cards.height()));
        (raster_card, Rect::from_min_max(pos2(raster_card.max.x + GAP, cards.min.y), cards.max))
    };
    // the raster's left gutter fits the group names ("Excitatory (E)" was cut to "Excitat…" in 48 px)
    let name_w = cx.model.pops.values().map(|p| ui.painter().layout_no_wrap(p.name.clone(), pt.bold(11.5), b.axis_text).size().x).fold(0.0, f32::max);
    let r_area = raster_area(raster_card, name_w, pt);
    let v_area = plot_area(volt_card, pt);
    let painter = ui.painter().clone();

    // data
    let total_rows: u32 = cx.model.pops.values().map(|p| p.size).sum();
    let lo = t_end - window;
    let mut traces: Vec<(NeuronRef, Vec<[f64; 2]>)> = Vec::new();
    for (n, tr) in &cx.history.traces {
        let dt = cx.history.dt_ms;
        let (a, b) = trace_window(tr, dt, lo, t_end);
        let mut xs = Vec::with_capacity(b - a);
        let mut ys = Vec::with_capacity(b - a);
        for (s, v) in tr.steps.range(a..b).zip(tr.values.range(a..b)) {
            xs.push(*s as f64 * dt);
            ys.push(*v as f64);
        }
        traces.push((*n, decimate_minmax(&xs, &ys, v_area.width().max(10.0) as usize)));
    }
    let panes = volt_panes(cx, &traces, v_area, x0, x1);
    let rxf = PlotXf { rect: r_area, x0, x1, y0: 0.0, y1: total_rows.max(1) as f64 };
    let vxf = panes[0].xf;

    // interaction
    let r_resp = ui.interact(r_area, ui.scope_id().with("raster_plot"), Sense::click_and_drag());
    let v_resp = ui.interact(v_area, ui.scope_id().with("voltage_plot"), Sense::click_and_drag());
    let mut hover_t = None;
    if let Some(p) = r_resp.hover_pos() {
        hover_t = Some(rxf.from_screen(p).0);
    }
    if let Some(p) = v_resp.hover_pos() {
        hover_t = Some(vxf.from_screen(p).0);
    }
    cx.view.hover_t = hover_t.or(cx.view.review_t);
    for (resp, w) in [(&r_resp, r_area.width()), (&v_resp, v_area.width())] {
        if resp.dragged_by(egui::PointerButton::Primary) {
            let dx = resp.drag_delta().x;
            if dx != 0.0 {
                *cx.follow = false;
                cx.view.review_t = None;
                cx.view.t_end = (cx.view.t_end - dx as f64 / w as f64 * window).clamp(window, t_now.max(window));
            }
        }
        if resp.double_clicked() {
            *cx.follow = true;
        }
    }

    // ---- raster ----
    card_frame(&painter, raster_card, &b, "Raster: one dot per spike", pt);
    let rp = painter.with_clip_rect(raster_card);
    draw_x_axis(&rp, r_area, &rxf, &b, pt);
    let bands = raster_bands(&raster_groups(cx.model, cx.catalog), r_area.top(), r_area.bottom());
    for (k, Band { pop, y0, y1, .. }) in bands.iter().enumerate() {
        if k % 2 == 1 {
            rp.rect_filled(Rect::from_min_max(pos2(r_area.left(), *y0), pos2(r_area.right(), *y1)), 0.0, b.plot_band_alt);
        }
        if k > 0 {
            rp.line_segment([pos2(r_area.left(), *y0), pos2(r_area.right(), *y0)], Stroke::new(1.0, b.plot_grid));
        }
        if y1 - y0 >= pt.px(14.0) {
            if let Some(p) = cx.model.pops.get(pop) {
                // fit the name into the left gutter (shortened with an ellipsis, never cut at the card edge; P2-19)
                let gutter = r_area.left() - raster_card.left() - 10.0;
                let mut job = egui::text::LayoutJob::single_section(p.name.clone(), egui::TextFormat::simple(pt.bold(11.5), pop_col(cx, *pop)));
                job.wrap = egui::text::TextWrapping { max_width: gutter, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
                let g = rp.layout_job(job);
                rp.galley(pos2(r_area.left() - 6.0 - g.size().x, (y0 + y1) / 2.0 - g.size().y / 2.0), g, pop_col(cx, *pop));
            }
        }
    }
    for (pop, a, z) in &cx.evidence {
        if let Some(band) = bands.iter().find(|b| b.pop == *pop) {
            let (xa, xz) = (rxf.to_screen(*a, 0.0).x.max(r_area.left()), rxf.to_screen(*z, 0.0).x.min(r_area.right()));
            if xz > xa {
                rp.rect_filled(Rect::from_min_max(pos2(xa, band.y0), pos2(xz, band.y1)), 0.0, alpha(b.highlight, 24));
            }
        }
    }
    let focus_y = cx.focus.and_then(|n| bands.iter().find(|b| b.pop == n.pop && n.index < b.size).map(|b| b.y_of(n.index)));
    let mut focus_pts: Vec<Pos2> = Vec::new();
    let mark_h: Vec<f32> = bands.iter().map(|b| (b.row_h() * 0.8).clamp(1.5, 6.0)).collect();
    // Screen points per band, newest first; the same spikes as `raster_series`, without the per-frame map.
    let mut per_pop: Vec<Vec<Pos2>> = vec![Vec::new(); bands.len()];
    let mut any_spike = false;
    let dt = cx.history.dt_ms;
    for s in cx.history.spikes_in_window(t_end, window).take(RASTER_POINT_CAP) {
        let Some(k) = bands.iter().position(|b| b.pop == s.pop && s.idx < b.size) else { continue };
        any_spike = true;
        let c = pos2(rxf.to_screen(s.step as f64 * dt, 0.0).x, bands[k].y_of(s.idx));
        if c.x < r_area.left() - 1.0 || c.x > r_area.right() + 1.0 {
            continue;
        }
        if cx.focus == Some(NeuronRef { pop: s.pop, index: s.idx }) {
            focus_pts.push(c);
        }
        per_pop[k].push(c);
    }
    focus_pts.reverse();
    // Dense rasters put many marks on the same pixel: one mark per (pixel cell, population) draws the same picture
    // with a bounded vertex count.
    let mut cells = PixelCells::new(r_area.expand2(vec2(2.0, 0.0)));
    let mut mesh = egui::epaint::Mesh::default();
    let n_pts: usize = per_pop.iter().map(Vec::len).sum();
    mesh.reserve_vertices(n_pts * 4);
    mesh.reserve_triangles(n_pts * 2);
    for (k, pts) in per_pop.iter().enumerate() {
        let col = pop_col(cx, bands[k].pop);
        for c in pts.iter().rev() {
            if !cells.first(*c, k as u32 + 1) {
                continue;
            }
            mesh.add_colored_rect(Rect::from_center_size(*c, vec2(2.0, mark_h[k])), col);
        }
    }
    if !mesh.is_empty() {
        rp.with_clip_rect(r_area.expand2(vec2(2.0, 0.0))).add(Shape::mesh(mesh));
    }
    if let Some(y) = focus_y {
        rp.line_segment([pos2(r_area.left(), y), pos2(r_area.right(), y)], Stroke::new(1.0, alpha(b.focus, 150)));
        for c in focus_pts {
            rp.add(Shape::convex_polygon(vec![c + vec2(0.0, -3.5), c + vec2(3.5, 0.0), c + vec2(0.0, 3.5), c + vec2(-3.5, 0.0)], b.focus, Stroke::NONE));
        }
    }
    let ran = cx.history.latest_step.is_some();
    let ever = ran && !any_spike && cx.history.last_spike.values().any(|v| v.iter().any(|s| *s != u64::MAX));
    match raster_empty(total_rows, any_spike, ran, ever) {
        Some(texts) if texts == RASTER_PRESS_RUN => {
            let g = rp.layout_no_wrap(RASTER_PRESS_RUN.0.to_string(), pt.prop(13.0), b.card_sub);
            let total = g.size().x + pt.px(22.0);
            if total <= r_area.width() - 8.0 {
                let c = r_area.center();
                icons::paint(&rp, pos2(c.x - total / 2.0 + pt.px(7.0), c.y), pt.px(14.0), Icon::Play, b.card_sub);
                rp.galley(pos2(c.x - total / 2.0 + pt.px(22.0), c.y - g.size().y / 2.0), g, b.card_sub);
            } else {
                empty_note(&rp, raster_card, r_area, RASTER_PRESS_RUN, b.card_sub, b.plot_bg, pt);
            }
        }
        Some(texts) => {
            empty_note(&rp, raster_card, r_area, texts, b.card_sub, b.plot_bg, pt);
        }
        None => {}
    }
    if let Some(ht) = cx.view.hover_t {
        let x = rxf.to_screen(ht, 0.0).x;
        if x >= r_area.left() && x <= r_area.right() {
            rp.line_segment([pos2(x, r_area.top()), pos2(x, r_area.bottom())], Stroke::new(1.0, alpha(b.crosshair, 140)));
        }
    }
    if let Some(p) = r_resp.hover_pos() {
        rp.line_segment([pos2(r_area.left(), p.y), pos2(r_area.right(), p.y)], Stroke::new(1.0, alpha(b.crosshair, 90)));
        let n = band_neuron_at(&bands, p.y);
        let name = n.and_then(|n| cx.model.pops.get(&n.pop)).map(|p| p.name.clone());
        let tt = rxf.from_screen(p).0;
        let text = raster_readout(tt, n.zip(name.as_deref()).map(|(n, nm)| (nm, n.index)));
        readout_chip(&painter.with_clip_rect(raster_card), raster_card, p, &text, &b, pt);
    }
    if r_resp.clicked() {
        if let Some(p) = r_resp.interact_pointer_pos() {
            focus_req = band_neuron_at(&bands, p.y);
        }
    }

    // ---- voltage ----
    card_frame(&painter, volt_card, &b, "Voltage", pt);
    let vp = painter.with_clip_rect(volt_card);
    draw_x_axis(&vp, v_area, &vxf, &b, pt);
    vp.text(pos2(volt_card.min.x + 12.0, v_area.top() + 4.0), egui::Align2::LEFT_TOP, "mV", pt.prop(11.0), b.axis_text);
    for (k, pane) in panes.iter().enumerate() {
        paint_volt_pane(&vp, cx, &traces, pane, k, pt);
    }
    let recorded = cx.model.pops.values().any(|p| p.size == 1 && cx.catalog.first_probe_state(&p.component).is_some());
    if let Some(texts) = voltage_empty(traces.iter().any(|(_, p)| p.len() >= 2), cx.focus.is_some(), recorded) {
        let g = empty_note(&vp, volt_card, v_area, texts, b.card_sub, b.plot_bg, pt);
        if g.y + 40.0 < v_area.height() {
            let c = v_area.center();
            icons::paint(&vp, pos2(c.x, c.y - g.y / 2.0 - 14.0), 18.0, Icon::Probe, b.card_sub);
        }
    }
    // legend chips (title row, right aligned, at most 4); lanes carry their own names instead
    if !panes[0].lane {
        let font = pt.prop(11.0);
        let mfont = pt.mono(11.0);
        let mut x = volt_card.max.x - 10.0;
        let shown = traces.len().min(4);
        // the chip of the neuron that has the plot to itself is outlined
        let plotted = (panes[0].idx.len() == 1 && traces.len() > 1).then(|| traces[panes[0].idx.start].0).or(cx.focus);
        if traces.len() > 4 {
            let g = vp.layout_no_wrap(format!("+{}", traces.len() - 4), font.clone(), b.card_sub);
            x -= g.size().x;
            vp.galley(pos2(x, volt_card.min.y + pt.px(13.0) - g.size().y / 2.0), g, b.card_sub);
            x -= 6.0;
        }
        for (n, _) in traces.iter().take(shown).rev() {
            let latest = cx.history.traces.get(n).and_then(|t| t.values.back()).copied();
            let label = vp.layout_no_wrap(trace_name(cx, *n), font.clone(), b.card_title);
            let val = vp.layout_no_wrap(latest.map(|v| mv_text(v as f64)).unwrap_or_default(), mfont.clone(), b.card_sub);
            let w = 8.0 + 10.0 + 4.0 + label.size().x + 6.0 + val.size().x + 8.0;
            let r = Rect::from_min_size(pos2(x - w, volt_card.min.y + pt.px(3.0)), vec2(w, pt.px(20.0)));
            if r.min.x < volt_card.min.x + pt.px(70.0) {
                break;
            }
            let resp = ui.interact(r, ui.scope_id().with(("legend", n.pop.0, n.index)), Sense::click());
            let outline = if Some(*n) == plotted { Stroke::new(1.0, b.focus) } else { Stroke::NONE };
            vp.rect(r, egui::CornerRadius::same(10), b.chip_bg, outline, egui::StrokeKind::Inside);
            vp.rect_filled(Rect::from_center_size(pos2(r.min.x + 13.0, r.center().y), vec2(10.0, 10.0)), 3.0, pop_col(cx, n.pop));
            vp.galley(pos2(r.min.x + 22.0, r.center().y - label.size().y / 2.0), label.clone(), b.card_title);
            vp.galley(pos2(r.min.x + 22.0 + label.size().x + 6.0, r.center().y - val.size().y / 2.0), val, b.card_sub);
            if resp.clicked() {
                focus_req = Some(*n);
            }
            x = r.min.x - 6.0;
        }
    }
    let pane_at = |p: Pos2| panes.iter().find(|q| p.y <= q.area.bottom() + LANE_GAP / 2.0).unwrap_or(&panes[panes.len() - 1]);
    let mut hit_info: Option<(String, u32, f64, Pos2)> = None;
    if let Some(p) = v_resp.hover_pos() {
        let pane = pane_at(p);
        let (tt, yy) = pane.xf.from_screen(p);
        let tol = if pane.lane { f64::INFINITY } else { 4.0 };
        let near = nearest_trace(&traces[pane.idx.clone()], [tt, yy], tol);
        if let Some(n) = near {
            if let Some((_, pts)) = traces.iter().find(|(m, _)| *m == n) {
                if let Some(s) = pts.iter().min_by(|a, c| (a[0] - tt).abs().total_cmp(&(c[0] - tt).abs())) {
                    let name = cx.model.pops.get(&n.pop).map(|p| p.name.clone()).unwrap_or_default();
                    hit_info = Some((name, n.index, s[1], pane.xf.to_screen(s[0], s[1])));
                }
            }
        }
    }
    if let Some(ht) = cx.view.hover_t {
        let x = vxf.to_screen(ht, 0.0).x;
        if x >= v_area.left() && x <= v_area.right() {
            vp.line_segment([pos2(x, v_area.top()), pos2(x, v_area.bottom())], Stroke::new(1.0, alpha(b.crosshair, 140)));
        }
    }
    if let Some(p) = v_resp.hover_pos() {
        let tt = vxf.from_screen(p).0;
        let text = voltage_readout(tt, hit_info.as_ref().map(|(n, i, v, _)| (n.as_str(), *i, *v)));
        if let Some((_, _, _, sp)) = &hit_info {
            vp.circle_filled(*sp, 4.0, b.crosshair);
        }
        readout_chip(&vp, volt_card, p, &text, &b, pt);
    }
    if v_resp.clicked() {
        if let Some(p) = v_resp.interact_pointer_pos() {
            let pane = pane_at(p);
            let (tt, yy) = pane.xf.from_screen(p);
            // a lane is one neuron: a click anywhere in it picks that neuron
            let tol = if pane.lane { f64::INFINITY } else { 2.0 };
            if let Some(n) = nearest_trace(&traces[pane.idx.clone()], [tt, yy], tol) {
                focus_req = Some(n);
            }
        }
    }
    let _ = (cx.running, cx.now_s);
    ui.allocate_rect(area, Sense::hover());
    focus_req
}

// ---------------------------------------------------------------------------------------------------------------
// Instrument figures (docs/plans/l-instruments.md I3): one hand-painted renderer for every `instruments::Figure`.

use crate::instruments::figure::{Figure, LineStyle, MarkerShape, SeriesColor};

/// Top gutter of a figure card whose y axis has a label: title row (0..26), label row (26..40), plot.
pub const FIGURE_TOP_WITH_YLABEL: f32 = 42.0;

/// Screen layout of a figure card.
#[derive(Clone, Copy, Debug)]
pub struct FigureLayout {
    pub card: Rect,
    pub area: Rect,
    pub xf: PlotXf,
}

/// Plot area inside the card (same gutters as the Scope cards, grown with the plot text) and the data transform.
pub fn figure_layout(card: Rect, fig: &Figure, pt: PlotText) -> FigureLayout {
    let mut area = plot_area(card, pt);
    if !fig.y_label.is_empty() {
        // room for the y-axis label between the title row and the plot, so they never overlap (P3-23)
        area.min.y = card.min.y + pt.px(FIGURE_TOP_WITH_YLABEL);
    }
    let ((x0, x1), (y0, y1)) = fig.view_ranges();
    FigureLayout { card, area, xf: PlotXf { rect: area, x0, x1, y0, y1 } }
}

/// Screen points of a data polyline; min/max decimated to about 2 points per pixel when x is non-decreasing.
pub fn screen_polyline(xf: &PlotXf, pts: &[[f64; 2]]) -> Vec<Pos2> {
    let monotone = pts.windows(2).all(|w| w[1][0] >= w[0][0]);
    let buckets = (xf.rect.width().max(10.0) * 2.0) as usize;
    let src: Vec<[f64; 2]> = if monotone && pts.len() > buckets * 2 {
        let xs: Vec<f64> = pts.iter().map(|p| p[0]).collect();
        let ys: Vec<f64> = pts.iter().map(|p| p[1]).collect();
        decimate_minmax(&xs, &ys, buckets)
    } else {
        pts.to_vec()
    };
    src.iter().filter(|p| p[0].is_finite() && p[1].is_finite()).map(|p| {
        let q = xf.to_screen(p[0], p[1]);
        pos2(q.x.clamp(-1e6, 1e6), q.y.clamp(-1e6, 1e6))
    }).collect()
}

/// Heatmap texture of the last painted figure revision.
#[derive(Default)]
pub struct HeatTex {
    rev: u64,
    tex: Option<egui::TextureHandle>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FigureOut {
    pub hovered: Option<[f64; 2]>,
    pub clicked: Option<[f64; 2]>,
}

fn styled_line(p: &egui::Painter, pts: &[Pos2], style: LineStyle, stroke: Stroke) {
    if pts.len() < 2 {
        return;
    }
    match style {
        LineStyle::Solid => {
            p.add(Shape::line(pts.to_vec(), stroke));
        }
        LineStyle::Dashed | LineStyle::Dotted => {
            let (on, off) = if style == LineStyle::Dashed { (7.0, 4.0) } else { (2.0, 3.0) };
            for seg in crate::paint::dashed_polyline(pts, on, off) {
                p.line_segment(seg, stroke);
            }
        }
    }
}

fn fmt_num(v: f64) -> String {
    let a = v.abs();
    if a != 0.0 && !(1e-3..1e5).contains(&a) {
        format!("{v:.3e}")
    } else if a >= 100.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.4}")
    }
}

/// Paint `fig` into `card`. `rev` changes whenever the figure was recomputed (heatmap texture cache key).
pub fn paint_figure(ui: &mut Ui, card: Rect, fig: &Figure, rev: u64, b: &Bench, id: egui::Id, heat: &mut HeatTex) -> FigureOut {
    let mut out = FigureOut::default();
    let painter = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
    let pt = PlotText::of(ui.ctx());
    card_frame(&painter, card, b, &fig.title, pt);
    let lay = figure_layout(card, fig, pt);
    let (area, xf) = (lay.area, lay.xf);
    if area.width() < 20.0 || area.height() < 20.0 {
        return out;
    }
    let resp = ui.interact(area, id, Sense::click());
    let empty = fig.is_empty();
    if !empty {
        draw_x_axis_labeled(&painter, area, &xf, b, &fig.x_label, pt);
        let yt = nice_ticks(xf.y0, xf.y1, 4);
        let ystep = if yt.len() > 1 { yt[1] - yt[0] } else { 1.0 };
        for v in &yt {
            let y = xf.to_screen(xf.x0, *v).y;
            painter.line_segment([pos2(area.left(), y), pos2(area.right(), y)], Stroke::new(1.0, b.plot_grid));
            painter.text(pos2(area.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), pt.mono(10.5), b.axis_text);
        }
        painter.text(pos2(card.min.x + 12.0, area.top() - 2.0), egui::Align2::LEFT_BOTTOM, &fig.y_label, pt.prop(11.0), b.axis_text);
    }
    let clip = painter.with_clip_rect(area.intersect(painter.clip_rect()));
    // heatmap (texture, nearest filtering)
    if let Some(h) = &fig.heatmap {
        if heat.rev != rev || heat.tex.is_none() {
            let mut px = Vec::with_capacity(h.nx * h.ny);
            let span = (h.hi - h.lo).max(1e-12);
            for r in (0..h.ny).rev() {
                for c in 0..h.nx {
                    let v = h.values[r * h.nx + c];
                    px.push(if v.is_finite() { crate::instruments::figure::viridis((v - h.lo) / span) } else { b.plot_bg });
                }
            }
            let img = egui::ColorImage::new([h.nx.max(1), h.ny.max(1)], px);
            heat.tex = Some(ui.ctx().load_texture(format!("heat-{:?}", id), img, egui::TextureOptions::NEAREST));
            heat.rev = rev;
        }
        if let Some(t) = &heat.tex {
            let r = Rect::from_two_pos(xf.to_screen(h.x.0, h.y.0), xf.to_screen(h.x.1, h.y.1));
            clip.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        // colour bar in the title row
        let bar = Rect::from_min_size(pos2(card.right() - pt.px(190.0), card.top() + pt.px(13.0) - 5.0), vec2(90.0, 10.0));
        let mut mesh = egui::epaint::Mesh::default();
        let n = 24;
        for k in 0..n {
            let x0 = bar.left() + bar.width() * k as f32 / n as f32;
            let x1 = bar.left() + bar.width() * (k + 1) as f32 / n as f32;
            mesh.add_colored_rect(Rect::from_min_max(pos2(x0, bar.top()), pos2(x1, bar.bottom())), crate::instruments::figure::viridis((k as f32 + 0.5) / n as f32));
        }
        painter.add(Shape::mesh(mesh));
        painter.text(pos2(bar.left() - 4.0, bar.center().y), egui::Align2::RIGHT_CENTER, format!("{:.1}", h.lo), pt.mono(10.0), b.axis_text);
        painter.text(pos2(bar.right() + 4.0, bar.center().y), egui::Align2::LEFT_CENTER, format!("{:.1} {}", h.hi, h.label), pt.mono(10.0), b.axis_text);
    }
    // bands
    for band in &fig.bands {
        let col = alpha(band.color.resolve(b), 45);
        let mut mesh = egui::epaint::Mesh::default();
        for i in 0..band.x.len() {
            let lo = xf.to_screen(band.x[i], band.lo[i]);
            let hi = xf.to_screen(band.x[i], band.hi[i]);
            mesh.colored_vertex(lo, col);
            mesh.colored_vertex(hi, col);
            if i > 0 {
                let k = (2 * i) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
        clip.add(Shape::mesh(mesh));
    }
    // bars
    for bars in &fig.bars {
        let col = bars.color.resolve(b);
        for (i, hgt) in bars.heights.iter().enumerate() {
            if *hgt == 0.0 {
                continue;
            }
            let r = Rect::from_two_pos(xf.to_screen(bars.edges[i], 0.0), xf.to_screen(bars.edges[i + 1], *hgt));
            clip.rect(r.shrink2(vec2(0.5, 0.0)), 0.0, alpha(col, 120), Stroke::new(1.0, col), egui::StrokeKind::Inside);
        }
    }
    // vector field
    if !fig.arrows.is_empty() {
        let cell = (area.width() / 21.0).min(area.height() / 15.0);
        let len = 0.42 * cell;
        let base = b.axis_text;
        for a in &fig.arrows {
            let p = xf.to_screen(a.at[0], a.at[1]);
            let sx = area.width() as f64 / (xf.x1 - xf.x0);
            let sy = area.height() as f64 / (xf.y1 - xf.y0);
            let d = vec2((a.dir[0] * sx) as f32, (-a.dir[1] * sy) as f32);
            if !(d.x.is_finite() && d.y.is_finite()) || d.length() == 0.0 {
                continue;
            }
            let u = d.normalized();
            let tip = p + u * len * 0.5;
            let tail = p - u * len * 0.5;
            let c = alpha(base, (60.0 + 140.0 * a.strength) as u8);
            let st = Stroke::new(1.0, c);
            clip.line_segment([tail, tip], st);
            let n = vec2(-u.y, u.x);
            clip.line_segment([tip, tip - u * 4.0 + n * 2.5], st);
            clip.line_segment([tip, tip - u * 4.0 - n * 2.5], st);
        }
    }
    // reference lines
    for rl in &fig.ref_lines {
        let (a, c) = if rl.vertical {
            let x = xf.to_screen(rl.at, xf.y0).x;
            (pos2(x, area.top()), pos2(x, area.bottom()))
        } else {
            let y = xf.to_screen(xf.x0, rl.at).y;
            (pos2(area.left(), y), pos2(area.right(), y))
        };
        for seg in crate::paint::dashed_polyline(&[a, c], 5.0, 4.0) {
            clip.line_segment(seg, Stroke::new(1.0, alpha(b.highlight, 170)));
        }
        if !rl.label.is_empty() {
            // vertical lines are labelled at their bottom end: the readout box (top left) never covers them (review D15)
            let at = if rl.vertical { pos2(a.x + 3.0, area.bottom() - 2.0) } else { pos2(area.right() - 3.0, a.y - 2.0) };
            let al = if rl.vertical { egui::Align2::LEFT_BOTTOM } else { egui::Align2::RIGHT_BOTTOM };
            clip.text(at, al, &rl.label, pt.prop(10.5), b.highlight);
        }
    }
    // scatter (raster ticks)
    for s in &fig.scatter {
        let col = s.color.resolve(b);
        let row_px = (area.height() as f64 / (xf.y1 - xf.y0).abs().max(1e-9)) as f32;
        let h = (row_px * 0.8).clamp(1.5, 6.0);
        let mut mesh = egui::epaint::Mesh::default();
        for p in &s.points {
            let c = xf.to_screen(p[0], p[1]);
            if area.expand(2.0).contains(c) {
                mesh.add_colored_rect(Rect::from_center_size(c, vec2(2.0, h)), col);
            }
        }
        clip.add(Shape::mesh(mesh));
    }
    // lines
    for l in &fig.lines {
        let pts = screen_polyline(&xf, &l.points);
        styled_line(&clip, &pts, l.style, Stroke::new(l.width, l.color.resolve(b)));
    }
    // markers
    for m in &fig.markers {
        let c = xf.to_screen(m.at[0], m.at[1]);
        if !area.expand(4.0).contains(c) {
            continue;
        }
        let col = m.color.resolve(b);
        match m.shape {
            MarkerShape::Filled => {
                clip.circle(c, 4.5, col, Stroke::new(1.5, b.plot_bg));
            }
            MarkerShape::Hollow => {
                clip.circle(c, 4.5, b.plot_bg, Stroke::new(2.0, col));
            }
            MarkerShape::Square => {
                clip.rect(Rect::from_center_size(c, vec2(9.0, 9.0)), 0.0, b.plot_bg, Stroke::new(2.0, col), egui::StrokeKind::Middle);
            }
            MarkerShape::Cross => {
                let st = Stroke::new(1.6, col);
                clip.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], st);
                clip.line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], st);
            }
        }
    }
    // readout box and notes (top-left of the plot)
    let mut ty = area.top() + 6.0;
    if !fig.readout.is_empty() {
        let font = pt.mono(11.0);
        let fit = ((area.height() * 0.45 / pt.px(14.0)) as usize).clamp(1, 8);
        // lines wrap at the plot width, so a long line is never cut by the plot's clip at a large plot text size
        let gs: Vec<_> = fig.readout.iter().take(fit).map(|l| painter.layout(l.clone(), font.clone(), b.card_title, (area.width() - 24.0).max(40.0))).collect();
        let w = gs.iter().map(|g| g.size().x).fold(0.0, f32::max).min(area.width() - 12.0);
        let h: f32 = gs.iter().map(|g| g.size().y).sum();
        let r = Rect::from_min_size(pos2(area.left() + 6.0, ty), vec2(w + 12.0, h + 8.0));
        clip.rect(r, egui::CornerRadius::same(6), alpha(b.chip_bg, 225), Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
        let mut y = r.top() + 4.0;
        for g in gs {
            let gh = g.size().y;
            clip.galley(pos2(r.left() + 6.0, y), g, b.card_title);
            y += gh;
        }
        ty = r.bottom() + 4.0;
    }
    for n in fig.notes.iter().take(3) {
        let g = painter.layout(n.clone(), pt.prop(11.0), b.highlight, area.width() - 16.0);
        let gh = g.size().y;
        clip.galley(pos2(area.left() + 8.0, ty), g, b.highlight);
        ty += gh + 2.0;
    }
    // legend chips (title row, right aligned)
    {
        let font = pt.prop(11.0);
        let x = card.right() - if fig.heatmap.is_some() { pt.px(200.0) } else { 10.0 };
        let mut items: Vec<(String, SeriesColor, LineStyle)> = Vec::new();
        for l in fig.lines.iter().filter(|l| l.legend && !l.points.is_empty()) {
            if !items.iter().any(|(n, _, _)| *n == l.label) {
                items.push((l.label.clone(), l.color, l.style));
            }
        }
        for s in &fig.bars {
            items.push((s.label.clone(), s.color, LineStyle::Solid));
        }
        for s in &fig.scatter {
            items.push((s.label.clone(), s.color, LineStyle::Solid));
        }
        let title_w = painter.layout_no_wrap(fig.title.clone(), pt.bold(12.0), b.card_title).size().x;
        let min_x = card.left() + 12.0 + title_w + 16.0;
        // at most FIG_LEGEND_MAX chips, in series order, never over the title; the rest as "+N more" (polish item 7)
        let galleys: Vec<_> = items.iter().map(|(label, _, _)| painter.layout_no_wrap(label.clone(), font.clone(), b.card_title)).collect();
        let widths: Vec<f32> = galleys.iter().map(|g| 8.0 + 18.0 + 4.0 + g.size().x + 8.0).collect();
        let more_w = |n: usize| painter.layout_no_wrap(format!("+{n} more"), font.clone(), b.card_sub).size().x + 6.0;
        let (shown, hidden) = legend_fit(&widths, x - min_x, 6.0, &more_w, FIG_LEGEND_MAX);
        let total: f32 = widths[..shown].iter().map(|w| w + 6.0).sum::<f32>() + if hidden > 0 { more_w(hidden) } else { 0.0 };
        let mut lx = x - total;
        for (k, g) in galleys.into_iter().enumerate().take(shown) {
            let (_, col, style) = &items[k];
            let r = Rect::from_min_size(pos2(lx, card.top() + pt.px(3.0)), vec2(widths[k], pt.px(20.0)));
            painter.rect(r, egui::CornerRadius::same(10), b.chip_bg, Stroke::NONE, egui::StrokeKind::Inside);
            let ly = r.center().y;
            styled_line(&painter, &[pos2(r.left() + 8.0, ly), pos2(r.left() + 26.0, ly)], *style, Stroke::new(2.0, col.resolve(b)));
            painter.galley(pos2(r.left() + 30.0, ly - g.size().y / 2.0), g, b.card_title);
            lx = r.right() + 6.0;
        }
        if hidden > 0 {
            painter.text(pos2(lx, card.top() + pt.px(13.0)), egui::Align2::LEFT_CENTER, format!("+{hidden} more"), font, b.card_sub);
        }
    }
    if let Some(msg) = fig.empty.as_ref().filter(|_| empty) {
        let g = painter.layout(msg.clone(), pt.prop(13.0), b.card_sub, (area.width() - 40.0).max(60.0));
        let c = area.center();
        painter.galley(pos2(c.x - g.size().x / 2.0, c.y - g.size().y / 2.0), g, b.card_sub);
    }
    if let Some(p) = resp.hover_pos() {
        let (x, y) = xf.from_screen(p);
        out.hovered = Some([x, y]);
        clip.line_segment([pos2(p.x, area.top()), pos2(p.x, area.bottom())], Stroke::new(1.0, alpha(b.crosshair, 90)));
        clip.line_segment([pos2(area.left(), p.y), pos2(area.right(), p.y)], Stroke::new(1.0, alpha(b.crosshair, 90)));
        if !empty {
            readout_chip(&painter, card, p, &format!("{} = {} \u{b7} {} = {}", short_label(&fig.x_label), fmt_num(x), short_label(&fig.y_label), fmt_num(y)), b, pt);
        }
    }
    if resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let (x, y) = xf.from_screen(p);
            out.clicked = Some([x, y]);
        }
    }
    out
}

fn short_label(s: &str) -> &str {
    s.split(" (").next().unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recording::ProbeLayout;
    use egui::{pos2, vec2, Rect};

    #[test]
    fn plot_text_scales_fonts_and_gutters() {
        let pt = PlotText { k: 1.5 };
        assert_eq!(pt.prop(11.0).size, 16.5);
        assert_eq!(pt.mono(10.5).size, 15.75);
        assert_eq!(pt.mono(10.5).family, egui::FontFamily::Monospace);
        assert_eq!(pt.bold(12.0).size, 18.0);
        let card = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 300.0));
        assert_eq!(plot_area(card, PlotText::NORMAL), Rect::from_min_max(pos2(58.0, 26.0), pos2(590.0, 276.0)));
        assert_eq!(plot_area(card, pt), Rect::from_min_max(pos2(87.0, 39.0), pos2(590.0, 264.0)));
        let fig = crate::instruments::figure::Figure::new("V", "t (ms)", "v (mV)");
        assert_eq!(figure_layout(card, &fig, pt).area.min.y, 63.0);
        assert_eq!(figure_layout(card, &fig, PlotText::NORMAL).area.min.y, 42.0);
        assert_eq!(raster_gutter_at(20.0, 500.0, 1.5), 87.0);
        assert_eq!(raster_gutter_at(20.0, 500.0, 1.0), raster_gutter(20.0, 500.0));
        assert_eq!(raster_gutter_at(400.0, 500.0, 1.5), 150.0);
    }

    fn offs() -> Vec<(PopId, u32, u32)> {
        vec![(PopId(1), 0, 100), (PopId(2), 100, 50)]
    }

    #[test]
    fn trace_window_matches_scan() {
        let mut tr = crate::recording::Trace::default();
        for s in (0..500u64).map(|k| k * 3 + k % 2) {
            tr.steps.push_back(s);
            tr.values.push_back(s as f32);
        }
        let dt = 0.1;
        for (lo, hi) in [(-5.0, 1.0), (0.0, 0.0), (10.0, 50.0), (12.3, 12.4), (100.0, 1000.0), (149.0, 149.9), (40.0, 30.0)] {
            let scan: Vec<usize> = (0..tr.steps.len()).filter(|&i| {
                let t = tr.steps[i] as f64 * dt;
                t >= lo && t <= hi
            }).collect();
            let (a, b) = trace_window(&tr, dt, lo, hi);
            assert_eq!((a..b).collect::<Vec<_>>(), scan, "window {lo}..{hi}");
        }
    }

    #[test]
    fn pixel_cells_keep_one_mark_per_cell_and_group() {
        let mut c = PixelCells::new(Rect::from_min_size(pos2(10.0, 10.0), egui::vec2(20.0, 5.0)));
        assert!(c.first(pos2(12.2, 11.5), 1));
        assert!(!c.first(pos2(12.9, 11.0), 1), "same pixel, same group");
        assert!(c.first(pos2(13.1, 11.0), 1), "next pixel");
        assert!(c.first(pos2(12.5, 11.5), 2), "other group in the same pixel");
        assert!(c.first(pos2(5.0, 11.0), 1) && c.first(pos2(5.0, 11.0), 1), "outside the rect never merges");
    }
    fn nr(p: u32, i: u32) -> NeuronRef {
        NeuronRef { pop: PopId(p), index: i }
    }

    #[test]
    fn rows() {
        let o = offs();
        assert_eq!(row_to_neuron(0, &o), Some(nr(1, 0)));
        assert_eq!(row_to_neuron(99, &o), Some(nr(1, 99)));
        assert_eq!(row_to_neuron(100, &o), Some(nr(2, 0)));
        assert_eq!(row_to_neuron(120, &o), Some(nr(2, 20)));
        assert_eq!(row_to_neuron(149, &o), Some(nr(2, 49)));
        assert_eq!(row_to_neuron(150, &o), None);
        assert_eq!(row_to_neuron(-1, &o), None);
        assert_eq!(neuron_row(nr(2, 20), &o), Some(120));
    }

    #[test]
    fn decimate_example() {
        let xs: Vec<f64> = (0..10).map(|x| x as f64).collect();
        let ys = [0.0, 5.0, 1.0, 4.0, 2.0, 9.0, 3.0, 8.0, 7.0, 6.0];
        assert_eq!(decimate_minmax(&xs, &ys, 2), vec![[0.0, 0.0], [1.0, 5.0], [5.0, 9.0], [6.0, 3.0]]);
    }

    #[test]
    fn decimate_passthrough() {
        let xs = [0.0, 1.0, 2.0, 3.0];
        let ys = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(decimate_minmax(&xs, &ys, 10).len(), 4);
    }

    #[test]
    fn nearest_trace_pick() {
        let a = (nr(1, 0), vec![[0.0, -60.0], [10.0, -60.0]]);
        let b = (nr(1, 1), vec![[0.0, -50.0], [10.0, -50.0]]);
        let t = vec![a, b];
        assert_eq!(nearest_trace(&t, [5.0, -51.0], 2.0), Some(nr(1, 1)));
        assert_eq!(nearest_trace(&t, [5.0, -55.0], 2.0), None);
    }

    #[test]
    fn nice_ticks_cases() {
        assert_eq!(nice_ticks(0.0, 100.0, 5), vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
        assert_eq!(nice_ticks(-12.5, 487.5, 6), vec![0.0, 100.0, 200.0, 300.0, 400.0]);
        assert_eq!(nice_ticks(-75.0, -45.0, 4), vec![-70.0, -60.0, -50.0]);
        assert!(nice_ticks(5.0, 5.0, 4).is_empty());
    }

    #[test]
    fn xf_roundtrip() {
        let xf = PlotXf { rect: Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 100.0)), x0: 0.0, x1: 10.0, y0: -80.0, y1: -40.0 };
        let p = xf.to_screen(5.0, -60.0);
        assert_eq!(p, pos2(100.0, 50.0));
        let (x, y) = xf.from_screen(p);
        assert!((x - 5.0).abs() < 1e-9 && (y + 60.0).abs() < 1e-9);
    }

    #[test]
    fn bands_share_by_size_when_all_are_neurons() {
        let b = raster_bands(&[(PopId(1), 100, false), (PopId(2), 300, false)], 0.0, 400.0);
        assert_eq!(b.iter().map(|b| (b.pop, b.y0, b.y1)).collect::<Vec<_>>(), vec![(PopId(1), 0.0, 100.0), (PopId(2), 100.0, 400.0)]);
    }

    #[test]
    fn built_cells_get_room_next_to_a_big_input() {
        // 10 random spikes and two one-cell neurons in a 200 px raster (D12)
        let b = raster_bands(&[(PopId(1), 10, true), (PopId(2), 1, false), (PopId(3), 1, false)], 0.0, 200.0);
        assert!((b[0].y1 - b[0].y0 - 70.0).abs() < 1e-3, "inputs capped at 35%: {b:?}");
        assert!(b[1..].iter().all(|b| b.y1 - b.y0 >= BAND_MIN_H), "{b:?}");
        assert!((b[2].y1 - 200.0).abs() < 1e-3);
        assert_eq!(band_neuron_at(&b, 100.0), Some(nr(2, 0)));
        assert_eq!(band_neuron_at(&b, 69.0), Some(nr(1, 9)));
        // many small groups next to a big one still get the floor
        let b = raster_bands(&[(PopId(1), 1000, false), (PopId(2), 1, false), (PopId(3), 1, false)], 0.0, 300.0);
        assert!(b.iter().all(|b| b.y1 - b.y0 >= BAND_MIN_H - 1e-3), "{b:?}");
    }

    #[test]
    fn each_neuron_gets_its_own_lane() {
        assert_eq!(lane_heights(1, None, 200.0), None, "one trace keeps the shared plot");
        assert_eq!(lane_heights(5, None, 400.0), None, "more than four share one plot");
        let even = lane_heights(2, None, 208.0).unwrap();
        assert_eq!(even, vec![100.0, 100.0]);
        let focused = lane_heights(2, Some(1), 208.0).unwrap();
        assert!((focused[1] - 120.0).abs() < 1e-3 && (focused[0] - 80.0).abs() < 1e-3, "{focused:?}");
        // four lanes in a short card: the focused lane gives up its extra room before the lanes go
        let four = lane_heights(4, Some(0), 190.0).unwrap();
        assert!(four.iter().all(|h| (*h - four[0]).abs() < 1e-3), "{four:?}");
        assert_eq!(lane_heights(4, None, 120.0), None, "lanes lower than the minimum: one plot");
    }

    #[test]
    fn a_lane_zooms_on_its_own_small_bump() {
        // 2.1: the sender spikes, the listener bumps by 0.8 mV; shared, the bump is lost in the sender's range
        let sender = (nr(1, 0), vec![[0.0, -65.0], [10.0, -50.0], [11.0, -70.0]]);
        let listener = (nr(2, 0), vec![[0.0, -65.0], [30.0, -64.2], [60.0, -64.9]]);
        let both = [sender.clone(), listener.clone()];
        assert!(!y_range(&both).2, "the shared plot cannot zoom");
        let (lo, hi, zoomed) = y_range(std::slice::from_ref(&listener));
        assert!(zoomed && hi - lo < 4.0, "the listener's lane zooms in: {lo}..{hi}");
    }

    #[test]
    fn long_runs_count_seconds() {
        assert_eq!(time_axis_unit(1200.0), ("t (ms)", 1.0));
        assert_eq!(time_axis_unit(51_300.0), ("t (s)", 1e-3));
        assert_eq!(format_tick(51.1, 0.1), "51.1");
        assert_eq!(mv_text(-64.24), "\u{2212}64.2 mV");
    }

    #[test]
    fn voltage_range_cases() {
        assert_eq!(voltage_range(&[]), (-75.0, -45.0));
        let bump = vec![(nr(1, 0), vec![[0.0, -65.0], [1.0, -64.2], [2.0, -65.0]])];
        assert_eq!(small_change_range(&bump), Some((-66.0, -63.2)));
        let flat = vec![(nr(1, 0), vec![[0.0, -65.0], [1.0, -65.0]])];
        assert_eq!(small_change_range(&flat), None, "a flat line keeps the usual range");
        let saw = vec![(nr(1, 0), vec![[0.0, -70.0], [1.0, -50.0]])];
        assert_eq!(small_change_range(&saw), None);
        let tr = vec![(nr(1, 0), vec![[0.0, -82.3], [1.0, -48.0]])];
        assert_eq!(voltage_range(&tr), (-85.0, -45.0));
    }

    #[test]
    fn readouts() {
        assert_eq!(raster_readout(123.45, Some(("E", 7))), "123.5 ms \u{b7} E #7");
        assert_eq!(voltage_readout(10.0, Some(("cells", 0, -61.24))), "10.0 ms \u{b7} cells #0 \u{b7} -61.2 mV");
        assert_eq!(raster_readout(3.0, None), "3.0 ms");
    }

    #[test]
    fn format_tick_cases() {
        assert_eq!(format_tick(0.0, 20.0), "0");
        assert_eq!(format_tick(-0.0, 1.0), "0");
        assert_eq!(format_tick(2.5, 0.5), "2.5");
        assert_eq!(format_tick(100.0, 100.0), "100");
    }

    #[test]
    fn overlay_aligns() {
        use crate::instruments::figure::{Figure, LineSeries, LineStyle, SeriesColor};
        use crate::instruments::overlay::{overlay_series, RefStore};
        use crate::instruments::spec::Overlay;
        // a trace and the same samples as a book CSV overlay land on the same pixels at default zoom
        let pts: Vec<[f64; 2]> = (0..5000).map(|k| [k as f64 * 0.02, -65.0 + 100.0 * (-(k as f64 * 0.02 - 7.0).powi(2)).exp()]).collect();
        let mut csv = String::from("t_ms,v\n");
        for p in &pts {
            csv.push_str(&format!("{:?},{:?}\n", p[0], p[1]));
        }
        let mut refs = RefStore::new(None);
        refs.insert_text("book/reference/out/fig.csv", &csv);
        let ov = overlay_series(&refs, &Overlay { csv: "book/reference/out/fig.csv".into(), x_col: "t_ms".into(), y_col: "v".into(), label: "book".into(), figure: None, at: None }).unwrap();
        let mut fig = Figure::new("V", "t (ms)", "v (mV)");
        fig.lines.push(LineSeries::new("sim", pts.clone(), SeriesColor::Palette(0), LineStyle::Solid));
        fig.lines.push(ov);
        let lay = figure_layout(Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(900.0, 300.0)), &fig, PlotText::NORMAL);
        let a = screen_polyline(&lay.xf, &fig.lines[0].points);
        let b = screen_polyline(&lay.xf, &fig.lines[1].points);
        assert_eq!(a.len(), b.len());
        let dev = a.iter().zip(&b).map(|(p, q)| (*p - *q).length()).fold(0.0f32, f32::max);
        assert!(dev < 0.5, "max deviation {dev} px");
        assert!(lay.area.contains(a[0]) || (a[0].x - lay.area.left()).abs() < lay.area.width());
    }

    #[test]
    fn figure_legend_capped() {
        let more = |_n: usize| 50.0;
        // 40 series of 80 px in plenty of room: 5 chips + "+35 more"
        assert_eq!(legend_fit(&[80.0; 40], 2000.0, 6.0, &more, FIG_LEGEND_MAX), (5, 35));
        // few series that fit: all of them
        assert_eq!(legend_fit(&[80.0; 3], 400.0, 6.0, &more, FIG_LEGEND_MAX), (3, 0));
        // little room: fewer chips, the rest counted
        assert_eq!(legend_fit(&[80.0; 40], 230.0, 6.0, &more, FIG_LEGEND_MAX), (2, 38));
        // no room at all: nothing (never over the title)
        assert_eq!(legend_fit(&[80.0; 40], 10.0, 6.0, &more, FIG_LEGEND_MAX), (0, 0));
    }

    #[test]
    fn raster_cap() {
        let mut h = SimHistory::new(0.1);
        h.reset(0.1, &[(PopId(1), 100)]);
        for s in 1..=10u64 {
            h.ingest_frame(s, &[("p1".to_string(), vec![s as u32])], &[], &ProbeLayout::new());
        }
        let o = vec![(PopId(1), 0, 100)];
        let r = raster_series(&h, &o, 1.0, 10.0, 3);
        let pts = &r[&PopId(1)];
        assert_eq!(pts.len(), 3);
        let rows: Vec<f64> = pts.iter().map(|p| p[1]).collect();
        assert_eq!(rows, vec![8.0, 9.0, 10.0]);
    }

    #[test]
    fn raster_empty_text_after_run() {
        assert_eq!(raster_empty(0, false, false, false), Some(RASTER_EMPTY));
        assert_eq!(raster_empty(10, false, false, false), Some(RASTER_PRESS_RUN));
        assert_eq!(raster_empty(10, false, true, false), Some(RASTER_NO_SPIKES));
        assert_eq!(raster_empty(10, false, true, true), Some(RASTER_NO_SPIKES_HERE));
        assert_eq!(raster_empty(10, true, true, true), None);
        assert!(RASTER_NO_SPIKES.0.starts_with("No spikes yet") && RASTER_NO_SPIKES.1.starts_with("No spikes yet") && RASTER_NO_SPIKES.2.starts_with("No spikes yet"));
    }

    #[test]
    fn voltage_empty_text_when_focused() {
        assert_eq!(voltage_empty(false, true, false), Some(VOLTAGE_FOCUSED));
        assert_eq!(voltage_empty(false, false, false), Some(VOLTAGE_EMPTY));
        assert_eq!(voltage_empty(false, false, true), Some(VOLTAGE_PRESS_RUN));
        assert_eq!(voltage_empty(true, true, true), None);
    }

    #[test]
    fn raster_gutter_fits_group_names() {
        assert_eq!(raster_gutter(20.0, 500.0), 58.0);
        assert_eq!(raster_gutter(85.0, 500.0), 101.0);
        assert_eq!(raster_gutter(400.0, 500.0), 150.0);
        assert_eq!(raster_gutter(85.0, 100.0), 58.0);
    }
}

#[cfg(all(test, feature = "mock"))]
mod scope_layout_tests {
    /// Review D16: the time-axis label "t (ms)" of both Scope cards is drawn whole (not cut by the card's clip).
    #[test]
    fn time_label_fits_inside_the_scope_cards() {
        let h = crate::shot::build_scene_themed("ws_lab", crate::theme::ThemeChoice::Dark).unwrap();
        let mut found = 0;
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                if t.galley.text() == "t (ms)" {
                    let r = egui::Rect::from_min_size(t.pos, t.galley.size());
                    assert!(r.max.y <= c.clip_rect.max.y + 0.5, "\"t (ms)\" is cut: text {r:?}, clip {:?}", c.clip_rect);
                    found += 1;
                }
            }
        }
        assert_eq!(found, 2, "one time label per Scope card");
    }

    /// Integration pass: the raster's row labels show the whole group names of the demo (no "Excitat…").
    #[test]
    fn raster_group_names_are_not_cut() {
        let h = crate::shot::build_scene_themed("ws_lab", crate::theme::ThemeChoice::Dark).unwrap();
        let mut cut = Vec::new();
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let s = t.galley.text();
                if ["Random input", "Excitatory (E)", "Inhibitory (I)"].contains(&s) && t.galley.elided {
                    cut.push(s.to_string());
                }
            }
        }
        assert!(cut.is_empty(), "raster names shortened with an ellipsis: {cut:?}");
    }

    /// Backlog-1 P: at every Plot text size the Scope's texts keep their size factor, are not cut by their card and
    /// do not overlap each other.
    #[test]
    fn scope_text_fits_at_every_plot_text_size() {
        use crate::settings::PlotTextSize;
        use egui::Rect;
        struct Item {
            text: String,
            rect: Rect,
            clip: Rect,
            size: f32,
            elided: bool,
        }
        fn walk(s: &egui::Shape, clip: Rect, out: &mut Vec<Item>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, out)),
                egui::Shape::Text(t) => out.push(Item {
                    text: t.galley.text().to_string(),
                    rect: Rect::from_min_size(t.pos, t.galley.size()),
                    clip,
                    size: t.galley.job.sections[0].format.font_id.size,
                    elided: t.galley.elided,
                }),
                _ => {}
            }
        }
        let mut problems: Vec<String> = Vec::new();
        for (name, size) in [("plots", PlotTextSize::Normal), ("plots+large", PlotTextSize::Large), ("plots+xl", PlotTextSize::ExtraLarge)] {
            let k = size.scale();
            let mut h = crate::shot::build_scene_themed(name, crate::theme::ThemeChoice::Dark).unwrap();
            h.hover(h.app.canvas_rect.center());
            h.frames(2);
            let mut items = Vec::new();
            for c in &h.last_shapes {
                walk(&c.shape, c.clip_rect, &mut items);
            }
            if crate::theme::plot_text(&h.ctx) != k {
                problems.push(format!("{name}: plot_text is {}", crate::theme::plot_text(&h.ctx)));
            }
            let title = items.iter().find(|i| i.text == "Raster: one dot per spike").expect("raster title").rect;
            let cards: Vec<&Item> = items.iter().filter(|i| i.clip.min.y >= title.min.y - 20.0).collect();
            let ms: Vec<&&Item> = cards.iter().filter(|i| i.text == "t (ms)").collect();
            if ms.len() != 2 || ms.iter().any(|i| (i.size - 11.0 * k).abs() > 0.01) {
                problems.push(format!("{name}: \"t (ms)\" x{} sizes {:?}", ms.len(), ms.iter().map(|i| i.size).collect::<Vec<_>>()));
            }
            for i in &cards {
                if !i.clip.expand(0.5).contains_rect(i.rect) {
                    problems.push(format!("{name}: {:?} is cut: text {:?}, clip {:?}", i.text, i.rect, i.clip));
                }
                if ["Random input", "Excitatory (E)", "Inhibitory (I)"].contains(&i.text.as_str()) && i.elided {
                    problems.push(format!("{name}: {:?} is elided", i.text));
                }
            }
            for (a, ia) in cards.iter().enumerate() {
                for ib in &cards[a + 1..] {
                    if ia.rect.shrink(0.5).intersects(ib.rect.shrink(0.5)) {
                        problems.push(format!("{name}: {:?} {:?} overlaps {:?} {:?}", ia.text, ia.rect, ib.text, ib.rect));
                    }
                }
            }
            if !items.iter().any(|i| i.text == "Excitatory (E)" && (i.size - 12.0 * k).abs() < 0.01) {
                problems.push(format!("{name}: no header legend \"Excitatory (E)\" at {}", 12.0 * k));
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
