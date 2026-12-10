//! A small hand-painted plot for widgets, the Explain card and stepper frames (bench colours, ui-polish D3/D7).
use crate::plots::{format_tick, nice_ticks};
use crate::theme;
use egui::{pos2, vec2, Color32, Painter, Rect, Sense, Stroke, Ui};

pub const PALETTE: [Color32; 6] = [crate::colors::SKY_BLUE, crate::colors::ORANGE, crate::colors::BLUISH_GREEN, crate::colors::REDDISH_PURPLE, crate::colors::YELLOW, crate::colors::VERMILLION];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Line,
    Dashed,
    Points,
    Bars,
}

#[derive(Clone, Debug)]
pub struct Series {
    pub label: String,
    pub points: Vec<(f64, f64)>,
    pub style: Style,
    pub color: Option<Color32>,
}

#[derive(Clone, Debug, Default)]
pub struct MiniPlot {
    pub series: Vec<Series>,
    pub x_label: String,
    pub y_label: String,
    pub y_range: Option<(f64, f64)>,
    pub x_range: Option<(f64, f64)>,
    /// Vertical marker (e.g. the current slider value).
    pub marker_x: Option<f64>,
}

fn finite_range(v: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for x in v.filter(|x| x.is_finite()) {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    if lo > hi {
        return None;
    }
    if (hi - lo).abs() < 1e-12 {
        let d = if lo.abs() > 1e-9 { lo.abs() * 0.1 } else { 1.0 };
        return Some((lo - d, hi + d));
    }
    Some((lo, hi))
}

impl MiniPlot {
    pub fn ranges(&self) -> ((f64, f64), (f64, f64)) {
        let xr = self.x_range.or_else(|| finite_range(self.series.iter().flat_map(|s| s.points.iter().map(|p| p.0)))).unwrap_or((0.0, 1.0));
        let mut yr = self.y_range.or_else(|| finite_range(self.series.iter().flat_map(|s| s.points.iter().map(|p| p.1)))).unwrap_or((0.0, 1.0));
        if self.y_range.is_none() {
            if self.series.iter().any(|s| s.style == Style::Bars) {
                yr.0 = yr.0.min(0.0);
            }
            let pad = (yr.1 - yr.0) * 0.06;
            yr = (yr.0 - pad, yr.1 + pad);
        }
        (xr, yr)
    }

    /// Allocate `height` at the full available width and paint.
    pub fn ui(&self, ui: &mut Ui, height: f32) -> egui::Response {
        let w = ui.available_width().max(120.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
        self.paint(ui.painter(), rect, &theme::bench(ui.ctx()));
        resp
    }

    /// Plot rect inside `rect` (room for ticks and labels); `k`: Settings > Plot text size (`theme::plot_text`).
    pub fn plot_rect(rect: Rect, k: f32) -> Rect {
        Rect::from_min_max(rect.min + vec2(46.0 * k, 8.0 * k), rect.max - vec2(10.0, 30.0 * k))
    }

    pub fn paint(&self, p: &Painter, rect: Rect, b: &theme::Bench) {
        p.rect_filled(rect, theme::R_MD, b.plot_bg);
        let k = theme::plot_text(p.ctx());
        let pr = Self::plot_rect(rect, k);
        if pr.width() < 20.0 || pr.height() < 20.0 {
            return;
        }
        let ((x0, x1), (y0, y1)) = self.ranges();
        let sx = |x: f64| pr.left() + ((x - x0) / (x1 - x0)) as f32 * pr.width();
        let sy = |y: f64| pr.bottom() - ((y - y0) / (y1 - y0)) as f32 * pr.height();
        let font = egui::FontId::proportional(11.0 * k);
        let yt = nice_ticks(y0, y1, 5);
        let ys = if yt.len() > 1 { yt[1] - yt[0] } else { y1 - y0 };
        for t in yt {
            let y = sy(t);
            p.line_segment([pos2(pr.left(), y), pos2(pr.right(), y)], Stroke::new(1.0, b.plot_grid));
            p.text(pos2(pr.left() - 4.0, y), egui::Align2::RIGHT_CENTER, format_tick(t, ys), font.clone(), b.axis_text);
        }
        let xt = nice_ticks(x0, x1, 6);
        let xs = if xt.len() > 1 { xt[1] - xt[0] } else { x1 - x0 };
        for t in xt {
            let x = sx(t);
            p.line_segment([pos2(x, pr.top()), pos2(x, pr.bottom())], Stroke::new(1.0, b.plot_grid));
            p.text(pos2(x, pr.bottom() + 3.0), egui::Align2::CENTER_TOP, format_tick(t, xs), font.clone(), b.axis_text);
        }
        p.rect_stroke(pr, 0.0, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
        if !self.x_label.is_empty() {
            p.text(pos2(pr.center().x, rect.bottom() - 2.0), egui::Align2::CENTER_BOTTOM, &self.x_label, font.clone(), b.axis_text);
        }
        if !self.y_label.is_empty() {
            p.text(pos2(rect.left() + 4.0, rect.top() + 2.0), egui::Align2::LEFT_TOP, &self.y_label, font.clone(), b.axis_text);
        }
        let clip = p.with_clip_rect(pr.expand(2.0));
        let n_bars = self.series.iter().filter(|s| s.style == Style::Bars).count().max(1) as f32;
        let mut bar_k = 0.0;
        for (k, s) in self.series.iter().enumerate() {
            let col = s.color.unwrap_or(PALETTE[k % PALETTE.len()]);
            let pts: Vec<egui::Pos2> = s.points.iter().filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| pos2(sx(*x), sy(*y))).collect();
            match s.style {
                Style::Line => {
                    if pts.len() >= 2 {
                        clip.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
                    }
                }
                Style::Dashed => {
                    if pts.len() >= 2 {
                        clip.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.6, col), 6.0, 4.0));
                    }
                }
                Style::Points => {
                    for q in pts {
                        clip.circle_filled(q, 3.0, col);
                    }
                }
                Style::Bars => {
                    let nx = s.points.len().max(1) as f32;
                    let slot = pr.width() / nx;
                    let bw = (slot * 0.8 / n_bars).max(1.0);
                    let base = sy(0.0f64.clamp(y0, y1));
                    for q in pts {
                        let x = q.x - slot * 0.4 + bar_k * bw;
                        clip.rect_filled(Rect::from_min_max(pos2(x, q.y.min(base)), pos2(x + bw, q.y.max(base))), 1.0, col);
                    }
                    bar_k += 1.0;
                }
            }
        }
        if let Some(mx) = self.marker_x.filter(|m| *m >= x0 && *m <= x1) {
            let x = sx(mx);
            clip.line_segment([pos2(x, pr.top()), pos2(x, pr.bottom())], Stroke::new(1.0, b.highlight));
        }
        // legend
        let mut lx = pr.left() + 6.0;
        for (i, s) in self.series.iter().enumerate().filter(|(_, s)| !s.label.is_empty()) {
            let col = s.color.unwrap_or(PALETTE[i % PALETTE.len()]);
            let g = p.layout_no_wrap(s.label.clone(), font.clone(), b.card_title);
            let w = g.size().x + 16.0;
            if lx + w > pr.right() {
                break;
            }
            p.rect_filled(Rect::from_min_size(pos2(lx, pr.top() + 4.0), vec2(w, 14.0 * k)), 3.0, b.chip_bg);
            p.line_segment([pos2(lx + 3.0, pr.top() + 4.0 + 7.0 * k), pos2(lx + 10.0, pr.top() + 4.0 + 7.0 * k)], Stroke::new(2.0, col));
            p.galley(pos2(lx + 13.0, pr.top() + 4.0), g, b.card_title);
            lx += w + 6.0;
        }
    }

    /// Plot coordinates of a screen point inside `rect` (for click-to-pick; `k` as in `plot_rect`).
    pub fn from_screen(&self, rect: Rect, q: egui::Pos2, k: f32) -> (f64, f64) {
        let pr = Self::plot_rect(rect, k);
        let ((x0, x1), (y0, y1)) = self.ranges();
        (x0 + ((q.x - pr.left()) / pr.width()) as f64 * (x1 - x0), y0 + ((pr.bottom() - q.y) / pr.height()) as f64 * (y1 - y0))
    }
}

#[cfg(test)]
mod plot_text_tests {
    use super::*;

    #[test]
    fn gutters_grow_with_plot_text() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
        assert_eq!(MiniPlot::plot_rect(r, 1.0), Rect::from_min_max(pos2(46.0, 8.0), pos2(390.0, 170.0)));
        assert_eq!(MiniPlot::plot_rect(r, 1.5), Rect::from_min_max(pos2(69.0, 12.0), pos2(390.0, 155.0)));
    }
}
