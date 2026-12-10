//! Theme-free description of a plot, produced by the pure instrument computations and painted by
//! `plots::paint_figure`. Colours are roles or palette indices, resolved against the `Bench` at paint time.
use crate::colors;
use crate::theme::Bench;
use egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeriesColor {
    /// Okabe-Ito data palette entry (cycles).
    Palette(usize),
    /// A fixed RGB colour (population colours).
    Rgb(u8, u8, u8),
    /// Textbook reference curve (CSV overlay).
    Reference,
    /// Closed-form curve.
    Analytic,
    /// dx/dt = 0.
    XNull,
    /// dy/dt = 0.
    YNull,
    /// Faint guide colour (vector field, reset jumps).
    Guide,
}

/// Okabe-Ito order used for series on the dark bench.
pub const PALETTE: [Color32; 6] = [colors::SKY_BLUE, colors::ORANGE, colors::BLUISH_GREEN, colors::REDDISH_PURPLE, colors::YELLOW, colors::VERMILLION];

/// Dash pattern for palette series k: hue alone never distinguishes series k >= 3, and series k and k + 6 (same
/// hue) never share a style, so the first 12 series are all distinct (review D13).
pub fn palette_style(k: usize) -> LineStyle {
    match k % 12 {
        0..=2 => LineStyle::Solid,
        3 | 4 | 6 | 8 => LineStyle::Dashed,
        5 | 7 | 9 => LineStyle::Dotted,
        _ => LineStyle::Solid,
    }
}

impl SeriesColor {
    pub fn resolve(self, b: &Bench) -> Color32 {
        match self {
            SeriesColor::Palette(k) => b.ink(PALETTE[k % PALETTE.len()]),
            SeriesColor::Rgb(r, g, bl) => Color32::from_rgb(r, g, bl),
            SeriesColor::Reference => b.card_title,
            SeriesColor::Analytic => b.highlight,
            SeriesColor::XNull => b.ink(colors::ORANGE),
            SeriesColor::YNull => b.ink(colors::SKY_BLUE),
            SeriesColor::Guide => crate::theme::alpha(b.axis_text, 150),
        }
    }
    pub fn from_color(c: Color32) -> Self {
        SeriesColor::Rgb(c.r(), c.g(), c.b())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineSeries {
    pub label: String,
    pub points: Vec<[f64; 2]>,
    pub color: SeriesColor,
    pub style: LineStyle,
    pub width: f32,
    /// Shown as a legend chip.
    pub legend: bool,
}

impl LineSeries {
    pub fn new(label: impl Into<String>, points: Vec<[f64; 2]>, color: SeriesColor, style: LineStyle) -> Self {
        LineSeries { label: label.into(), points, color, style, width: 1.6, legend: true }
    }
    pub fn palette(label: impl Into<String>, points: Vec<[f64; 2]>, k: usize) -> Self {
        Self::new(label, points, SeriesColor::Palette(k), palette_style(k))
    }
    pub fn quiet(mut self) -> Self {
        self.legend = false;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
}

/// Histogram bars: `heights[i]` over [edges[i], edges[i+1]).
#[derive(Clone, Debug, PartialEq)]
pub struct Bars {
    pub label: String,
    pub edges: Vec<f64>,
    pub heights: Vec<f64>,
    pub color: SeriesColor,
}

/// A direction sample of a vector field at `at` (data units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrow {
    pub at: [f64; 2],
    pub dir: [f64; 2],
    /// 0..1, drawn as opacity.
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerShape {
    /// Stable fixed point.
    Filled,
    /// Unstable fixed point.
    Hollow,
    /// Saddle.
    Square,
    /// Trajectory start.
    Cross,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub at: [f64; 2],
    pub shape: MarkerShape,
    pub color: SeriesColor,
    pub label: String,
}

/// Row-major values: `values[row * nx + col]`, row 0 at y0 (bottom).
#[derive(Clone, Debug, PartialEq)]
pub struct Heatmap {
    pub x: (f64, f64),
    pub y: (f64, f64),
    pub nx: usize,
    pub ny: usize,
    pub values: Vec<f32>,
    pub lo: f32,
    pub hi: f32,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefLine {
    /// true = vertical at x = `at`, false = horizontal at y = `at`.
    pub vertical: bool,
    pub at: f64,
    pub label: String,
}

/// Shaded area between two curves sharing the x samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub x: Vec<f64>,
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
    pub color: SeriesColor,
}

/// Event marks (raster): small vertical ticks at each point.
#[derive(Clone, Debug, PartialEq)]
pub struct Scatter {
    pub label: String,
    pub points: Vec<[f64; 2]>,
    pub color: SeriesColor,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Figure {
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub x_range: Option<(f64, f64)>,
    pub y_range: Option<(f64, f64)>,
    pub scatter: Vec<Scatter>,
    pub bands: Vec<Band>,
    pub bars: Vec<Bars>,
    pub heatmap: Option<Heatmap>,
    pub arrows: Vec<Arrow>,
    pub lines: Vec<LineSeries>,
    pub markers: Vec<Marker>,
    pub ref_lines: Vec<RefLine>,
    /// Lines of the readout box (top-left of the plot).
    pub readout: Vec<String>,
    /// Inline notes (missing data, missing CSV) shown under the readout.
    pub notes: Vec<String>,
    /// Shown centred when there is nothing to draw.
    pub empty: Option<String>,
}

impl Figure {
    pub fn new(title: impl Into<String>, x_label: impl Into<String>, y_label: impl Into<String>) -> Self {
        Figure { title: title.into(), x_label: x_label.into(), y_label: y_label.into(), ..Default::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.lines.iter().all(|l| l.points.is_empty()) && self.scatter.iter().all(|s| s.points.is_empty()) && self.bars.is_empty() && self.heatmap.is_none() && self.arrows.is_empty() && self.markers.is_empty() && self.bands.is_empty()
    }

    /// Data bounds of everything drawn (finite values only).
    pub fn data_bounds(&self) -> Option<((f64, f64), (f64, f64))> {
        let (mut x0, mut x1, mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        let mut add = |x: f64, y: f64| {
            if x.is_finite() && y.is_finite() {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        };
        for l in &self.lines {
            for p in &l.points {
                add(p[0], p[1]);
            }
        }
        for s in &self.scatter {
            for p in &s.points {
                add(p[0], p[1]);
            }
        }
        for b in &self.bars {
            for (i, h) in b.heights.iter().enumerate() {
                add(b.edges[i], 0.0);
                add(b.edges[i + 1], *h);
            }
        }
        for b in &self.bands {
            for i in 0..b.x.len() {
                add(b.x[i], b.lo[i]);
                add(b.x[i], b.hi[i]);
            }
        }
        if let Some(h) = &self.heatmap {
            add(h.x.0, h.y.0);
            add(h.x.1, h.y.1);
        }
        for a in &self.arrows {
            add(a.at[0], a.at[1]);
        }
        for m in &self.markers {
            add(m.at[0], m.at[1]);
        }
        x0.is_finite().then_some(((x0, x1), (y0, y1)))
    }

    /// The ranges the painter uses: explicit ranges, else the data bounds padded by 5 % (degenerate spans widened).
    pub fn view_ranges(&self) -> ((f64, f64), (f64, f64)) {
        let b = self.data_bounds().unwrap_or(((0.0, 1.0), (0.0, 1.0)));
        let pad = |(lo, hi): (f64, f64)| {
            let span = hi - lo;
            if span <= 1e-12 * (1.0 + lo.abs()) {
                let w = (lo.abs() * 0.1).max(1.0);
                (lo - w, hi + w)
            } else {
                (lo - 0.05 * span, hi + 0.05 * span)
            }
        };
        let mut xr = self.x_range.unwrap_or_else(|| pad(b.0));
        let mut yr = self.y_range.unwrap_or_else(|| pad(b.1));
        if self.x_range.is_none() && self.heatmap.is_some() {
            xr = b.0;
        }
        if self.y_range.is_none() && self.heatmap.is_some() {
            yr = b.1;
        }
        if self.y_range.is_none() && !self.bars.is_empty() && yr.0 < 0.0 && b.1 .0 >= 0.0 {
            yr.0 = 0.0;
        }
        (xr, yr)
    }
}

/// Viridis anchors (perceptually uniform, colour-blind safe, monotone luminance).
pub const VIRIDIS: [u32; 10] = [0x440154, 0x482878, 0x3E4A89, 0x31688E, 0x26828E, 0x1F9E89, 0x35B779, 0x6DCD59, 0xB4DE2C, 0xFDE725];

/// Colour of `t` in [0, 1] on the viridis map (clamped; NaN gives the low end).
pub fn viridis(t: f32) -> Color32 {
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    let f = t * (VIRIDIS.len() - 1) as f32;
    let i = (f.floor() as usize).min(VIRIDIS.len() - 2);
    let u = f - i as f32;
    let c = |h: u32| [(h >> 16) as f32, ((h >> 8) & 0xFF) as f32, (h & 0xFF) as f32];
    let (a, b) = (c(VIRIDIS[i]), c(VIRIDIS[i + 1]));
    let m = |k: usize| (a[k] + (b[k] - a[k]) * u).round() as u8;
    Color32::from_rgb(m(0), m(1), m(2))
}

#[cfg(test)]
mod tests {
    #[test]
    fn first_12_series_distinct() {
        let mut seen = std::collections::HashSet::new();
        for k in 0..12 {
            assert!(seen.insert((k % PALETTE.len(), palette_style(k))), "series {k} repeats an earlier colour and style");
        }
    }

    use super::*;
    use crate::contrast::{luminance, min_pairwise_delta_e, ALL_VISIONS};

    #[test]
    fn palette_cvd() {
        for v in ALL_VISIONS {
            let m = min_pairwise_delta_e(&PALETTE[..4], v);
            assert!(m >= 15.0, "{v:?}: {m}");
        }
        assert_eq!(palette_style(0), LineStyle::Solid);
        assert_ne!(palette_style(3), LineStyle::Solid);
        assert_ne!(palette_style(5), LineStyle::Solid);
        // nullcline roles differ in style as well as hue
        assert_ne!(SeriesColor::XNull.resolve(&Bench::DARK), SeriesColor::YNull.resolve(&Bench::DARK));
    }

    #[test]
    fn viridis_monotone() {
        let mut last = -1.0;
        for k in 0..=100 {
            let l = luminance(viridis(k as f32 / 100.0));
            assert!(l >= last - 1e-9, "step {k}: {l} < {last}");
            last = l;
        }
        assert_eq!(viridis(0.0), Color32::from_rgb(0x44, 0x01, 0x54));
        assert_eq!(viridis(1.0), Color32::from_rgb(0xFD, 0xE7, 0x25));
        assert_eq!(viridis(f32::NAN), viridis(0.0));
    }

    #[test]
    fn ranges() {
        let mut f = Figure::new("t", "x", "y");
        assert!(f.is_empty());
        f.lines.push(LineSeries::palette("a", vec![[0.0, 1.0], [10.0, 3.0]], 0));
        let ((x0, x1), (y0, y1)) = f.view_ranges();
        assert!((x0 + 0.5).abs() < 1e-12 && (x1 - 10.5).abs() < 1e-12 && (y0 - 0.9).abs() < 1e-12 && (y1 - 3.1).abs() < 1e-12);
        f.x_range = Some((0.0, 5.0));
        assert_eq!(f.view_ranges().0, (0.0, 5.0));
    }
}
