//! World/screen transform, population grid layout, body rectangles, port positions.
use bionet_core::ports::PortDir;
use egui::{pos2, vec2, Pos2, Rect, Vec2};

pub const MIN_ZOOM: f32 = 0.05;
pub const MAX_ZOOM: f32 = 40.0;
pub const FIT_MAX_ZOOM: f32 = 4.0;
pub const FIT_MARGIN_PX: f32 = 40.0;
pub const NEURON_PITCH: f32 = 6.0;
pub const BODY_PAD: f32 = 10.0;
pub const BODY_MIN_SIZE: Vec2 = vec2(80.0, 60.0);
pub const PORT_RADIUS_PX: f32 = 5.0;
/// The strip along the canvas bottom that the Coach line (or its checklist link) takes: fits and drops keep parts
/// out of it, so the Coach never covers a part (Designer later 3).
pub const COACH_BAND_PX: f32 = 56.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewTransform {
    pub offset: Vec2,
    pub zoom: f32,
}

impl Default for ViewTransform {
    fn default() -> Self {
        ViewTransform { offset: Vec2::ZERO, zoom: 1.0 }
    }
}

impl ViewTransform {
    pub fn w2s(&self, origin: Pos2, w: Pos2) -> Pos2 {
        origin + self.offset + w.to_vec2() * self.zoom
    }
    pub fn s2w(&self, origin: Pos2, s: Pos2) -> Pos2 {
        ((s - origin - self.offset) / self.zoom).to_pos2()
    }
    pub fn w2s_rect(&self, origin: Pos2, r: Rect) -> Rect {
        Rect::from_min_max(self.w2s(origin, r.min), self.w2s(origin, r.max))
    }
    pub fn s2w_rect(&self, origin: Pos2, r: Rect) -> Rect {
        Rect::from_min_max(self.s2w(origin, r.min), self.s2w(origin, r.max))
    }
    pub fn pan(&mut self, delta_screen: Vec2) {
        self.offset += delta_screen;
    }
    /// Zoom keeping the world point under `anchor` fixed on screen.
    pub fn zoom_at(&mut self, origin: Pos2, anchor: Pos2, factor: f32) {
        let w = self.s2w(origin, anchor);
        self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        self.offset = (anchor - origin) - w.to_vec2() * self.zoom;
    }
    /// Fit world rect into a canvas of `size`; empty resets to centered.
    pub fn fit(bounds: Option<Rect>, size: Vec2) -> ViewTransform {
        let Some(b) = bounds else { return Self::reset_centered(size) };
        let bw = b.width().max(1.0);
        let bh = b.height().max(1.0);
        let m = FIT_MARGIN_PX;
        let zoom = ((size.x - 2.0 * m) / bw).min((size.y - 2.0 * m) / bh).clamp(MIN_ZOOM, FIT_MAX_ZOOM);
        ViewTransform { offset: size / 2.0 - b.center().to_vec2() * zoom, zoom }
    }
    /// `fit` above the Coach band (the canvas bottom strip stays free); a short canvas keeps all its height.
    pub fn fit_clear(bounds: Option<Rect>, size: Vec2) -> ViewTransform {
        Self::fit(bounds, size - vec2(0.0, coach_band(size.y)))
    }
    pub fn reset_centered(size: Vec2) -> ViewTransform {
        ViewTransform { offset: size / 2.0, zoom: 1.0 }
    }
}

/// The Coach band of a canvas `height` px high: none on a canvas too short to spare it.
pub fn coach_band(height: f32) -> f32 {
    if height >= 5.0 * COACH_BAND_PX { COACH_BAND_PX } else { 0.0 }
}

/// The part of a canvas parts should stay in: all of it but the Coach band.
pub fn clear_area(canvas: Rect) -> Rect {
    Rect::from_min_max(canvas.min, pos2(canvas.max.x, canvas.max.y - coach_band(canvas.height())))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout {
    pub cols: u32,
    pub rows: u32,
    pub size: u32,
    pub grid_min: Pos2,
}

pub fn grid_cols(n: u32) -> u32 {
    let mut c = 1u32;
    while (c as u64) * (c as u64) < n as u64 {
        c += 1;
    }
    c
}

pub fn grid_layout(center: Pos2, n: u32) -> GridLayout {
    let cols = grid_cols(n);
    let rows = n.div_ceil(cols).max(1);
    let w = cols as f32 * NEURON_PITCH;
    let h = rows as f32 * NEURON_PITCH;
    GridLayout { cols, rows, size: n, grid_min: pos2(center.x - w / 2.0, center.y - h / 2.0) }
}

impl GridLayout {
    pub fn grid_rect(&self) -> Rect {
        Rect::from_min_size(
            self.grid_min,
            vec2(self.cols as f32 * NEURON_PITCH, self.rows as f32 * NEURON_PITCH),
        )
    }
    pub fn neuron_pos(&self, i: u32) -> Pos2 {
        let c = (i % self.cols) as f32 + 0.5;
        let r = (i / self.cols) as f32 + 0.5;
        self.grid_min + vec2(c, r) * NEURON_PITCH
    }
    /// The neuron whose cell is closest to `w` (inside or outside the grid).
    pub fn nearest(&self, w: Pos2) -> u32 {
        let d = w - self.grid_min;
        let c = ((d.x / NEURON_PITCH).floor().max(0.0) as u32).min(self.cols - 1);
        let last_row = (self.size.max(1) - 1) / self.cols;
        let r = ((d.y / NEURON_PITCH).floor().max(0.0) as u32).min(last_row);
        (r * self.cols + c).min(self.size.max(1) - 1)
    }
    pub fn cell_at(&self, w: Pos2) -> Option<u32> {
        let d = w - self.grid_min;
        if d.x < 0.0 || d.y < 0.0 {
            return None;
        }
        let c = (d.x / NEURON_PITCH).floor();
        let r = (d.y / NEURON_PITCH).floor();
        if c >= self.cols as f32 || r >= self.rows as f32 {
            return None;
        }
        let idx = r as u32 * self.cols + c as u32;
        (idx < self.size).then_some(idx)
    }
}

/// Groups up to this size are drawn as a cluster of small cells (Designer 5b).
pub const CLUSTER_MAX: u32 = 12;

fn cluster_grid(n: u32) -> (u32, u32) {
    let cols = match n {
        0..=4 => n.max(1),
        5 | 6 | 9 => 3,
        _ => 4,
    };
    (cols, n.div_ceil(cols).max(1))
}

fn cluster_spacing(body: Rect, n: u32) -> f32 {
    let (cols, rows) = cluster_grid(n);
    (body.width() / cols as f32).min(body.height() / rows as f32)
}

/// Centre of cell `i` of a small group of `n` cells drawn in `body` (world or screen rect alike).
pub fn cluster_pos(body: Rect, n: u32, i: u32) -> Pos2 {
    let (cols, rows) = cluster_grid(n);
    let s = cluster_spacing(body, n);
    let row = i / cols;
    let in_row = if row == rows - 1 { n - row * cols } else { cols };
    let x0 = body.center().x - s * in_row as f32 / 2.0;
    let y0 = body.center().y - s * rows as f32 / 2.0;
    pos2(x0 + s * ((i % cols) as f32 + 0.5), y0 + s * (row as f32 + 0.5))
}

/// Radius of each small cell of a cluster.
pub fn cluster_radius(body: Rect, n: u32) -> f32 {
    0.3 * cluster_spacing(body, n)
}

/// The cluster cell nearest to `p`.
pub fn cluster_nearest(body: Rect, n: u32, p: Pos2) -> u32 {
    (0..n.max(1)).min_by(|a, b| (cluster_pos(body, n, *a) - p).length_sq().total_cmp(&(cluster_pos(body, n, *b) - p).length_sq())).unwrap_or(0)
}

/// Room per cell of a cluster (world units), so its small cells stay readable.
const CLUSTER_CELL: f32 = 30.0;

pub fn body_rect(center: Pos2, n: u32) -> Rect {
    if (2..=CLUSTER_MAX).contains(&n) {
        let (cols, rows) = cluster_grid(n);
        let size = vec2(cols as f32, rows as f32) * CLUSTER_CELL + vec2(16.0, 16.0);
        return Rect::from_center_size(center, size.max(BODY_MIN_SIZE));
    }
    let g = grid_layout(center, n).grid_rect().expand(BODY_PAD);
    let grow_x = (BODY_MIN_SIZE.x - g.width()).max(0.0) / 2.0;
    let grow_y = (BODY_MIN_SIZE.y - g.height()).max(0.0) / 2.0;
    g.expand2(vec2(grow_x, grow_y))
}

pub fn port_pos(body: Rect, dir: PortDir, k: usize, count: usize) -> Pos2 {
    port_pos_flipped(body, dir, k, count, false)
}

/// Like port_pos, but a flipped body has In ports on the right and Out ports on the left.
pub fn port_pos_flipped(body: Rect, dir: PortDir, k: usize, count: usize, flipped: bool) -> Pos2 {
    let x = if (dir == PortDir::In) != flipped { body.left() } else { body.right() };
    pos2(x, body.top() + body.height() * (k as f32 + 1.0) / (count as f32 + 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }
    fn near2(a: Pos2, b: Pos2) -> bool {
        near(a.x, b.x) && near(a.y, b.y)
    }

    #[test]
    fn clusters_fill_the_body_and_find_their_cells() {
        for n in 2..=CLUSTER_MAX {
            let body = body_rect(pos2(0.0, 0.0), n);
            for i in 0..n {
                let p = cluster_pos(body, n, i);
                assert!(body.shrink(cluster_radius(body, n) - 0.01).contains(p), "{n}/{i}: {p:?}");
                assert_eq!(cluster_nearest(body, n, p), i);
            }
        }
        let two = body_rect(pos2(0.0, 0.0), 2);
        assert!(near2(cluster_pos(two, 2, 0), pos2(-cluster_pos(two, 2, 1).x, 0.0)), "two cells side by side");
    }

    #[test]
    fn zoom_at_anchor_origin0() {
        let mut v = ViewTransform::default();
        let o = pos2(0.0, 0.0);
        v.zoom_at(o, pos2(100.0, 100.0), 2.0);
        assert!(near(v.zoom, 2.0));
        assert!(near(v.offset.x, -100.0) && near(v.offset.y, -100.0));
        assert!(near2(v.w2s(o, pos2(100.0, 100.0)), pos2(100.0, 100.0)));
        assert!(near2(v.w2s(o, pos2(0.0, 0.0)), pos2(-100.0, -100.0)));
    }

    #[test]
    fn zoom_at_anchor_with_origin() {
        let mut v = ViewTransform { offset: vec2(10.0, 20.0), zoom: 1.0 };
        let o = pos2(200.0, 50.0);
        assert!(near2(v.s2w(o, pos2(260.0, 120.0)), pos2(50.0, 50.0)));
        v.zoom_at(o, pos2(260.0, 120.0), 0.5);
        assert!(near(v.zoom, 0.5));
        assert!(near(v.offset.x, 35.0) && near(v.offset.y, 45.0));
        assert!(near2(v.w2s(o, pos2(50.0, 50.0)), pos2(260.0, 120.0)));
    }

    #[test]
    fn zoom_clamped() {
        let o = pos2(0.0, 0.0);
        let mut v = ViewTransform { offset: vec2(3.0, 4.0), zoom: 30.0 };
        let anchor = pos2(10.0, 10.0);
        let before = v.s2w(o, anchor);
        v.zoom_at(o, anchor, 2.0);
        assert!(near(v.zoom, 40.0));
        assert!(near2(v.s2w(o, anchor), before));
    }

    #[test]
    fn pan_adds() {
        let mut v = ViewTransform { offset: vec2(1.0, 1.0), zoom: 1.0 };
        v.pan(vec2(5.0, -3.0));
        assert!(near(v.offset.x, 6.0) && near(v.offset.y, -2.0));
    }

    #[test]
    fn fit_small() {
        let v = ViewTransform::fit(Some(Rect::from_min_max(pos2(-40.0, -40.0), pos2(40.0, 40.0))), vec2(800.0, 600.0));
        assert!(near(v.zoom, 4.0));
        assert!(near(v.offset.x, 400.0) && near(v.offset.y, 300.0));
    }

    #[test]
    fn fit_large() {
        let v = ViewTransform::fit(Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 500.0))), vec2(800.0, 600.0));
        assert!(near(v.zoom, 0.72));
        assert!(near(v.offset.x, 40.0) && near(v.offset.y, 120.0));
    }

    #[test]
    fn fit_clear_keeps_the_coach_band_free() {
        let b = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 500.0));
        let v = ViewTransform::fit_clear(Some(b), vec2(800.0, 600.0));
        let s = v.w2s_rect(Pos2::ZERO, b);
        assert!(s.bottom() <= 600.0 - COACH_BAND_PX - FIT_MARGIN_PX + 0.01, "{s:?}");
        assert_eq!(ViewTransform::fit_clear(Some(b), vec2(800.0, 200.0)), ViewTransform::fit(Some(b), vec2(800.0, 200.0)), "a short canvas keeps its height");
    }

    #[test]
    fn fit_none() {
        let v = ViewTransform::fit(None, vec2(800.0, 600.0));
        assert!(near(v.zoom, 1.0));
        assert!(near(v.offset.x, 400.0) && near(v.offset.y, 300.0));
    }

    #[test]
    fn grid_cols_values() {
        assert_eq!(grid_cols(1), 1);
        assert_eq!(grid_cols(50), 8);
        assert_eq!(grid_cols(100), 10);
        assert_eq!(grid_cols(250), 16);
        assert_eq!(grid_cols(1000), 32);
    }

    #[test]
    fn grid_100() {
        let g = grid_layout(pos2(0.0, 0.0), 100);
        assert_eq!((g.cols, g.rows), (10, 10));
        assert!(near2(g.grid_min, pos2(-30.0, -30.0)));
        assert!(near2(g.neuron_pos(0), pos2(-27.0, -27.0)));
        assert!(near2(g.neuron_pos(11), pos2(-21.0, -21.0)));
        assert!(near2(g.neuron_pos(99), pos2(27.0, 27.0)));
    }

    #[test]
    fn grid_50() {
        let g = grid_layout(pos2(0.0, 0.0), 50);
        assert_eq!((g.cols, g.rows), (8, 7));
        assert!(near2(g.grid_min, pos2(-24.0, -21.0)));
        assert!(near2(g.neuron_pos(9), pos2(-15.0, -12.0)));
        assert_eq!(g.cell_at(pos2(-21.0, 18.0)), Some(48));
        assert_eq!(g.cell_at(pos2(-9.0, 18.0)), None);
        assert_eq!(g.cell_at(pos2(35.0, 0.0)), None);
    }

    #[test]
    fn body_rects() {
        let c = pos2(0.0, 0.0);
        let chk = |n: u32, x0: f32, y0: f32, x1: f32, y1: f32| {
            let r = body_rect(c, n);
            assert!(near2(r.min, pos2(x0, y0)) && near2(r.max, pos2(x1, y1)), "n={n} got {r:?}");
        };
        chk(100, -40.0, -40.0, 40.0, 40.0);
        chk(1, -40.0, -30.0, 40.0, 30.0);
        chk(50, -40.0, -31.0, 40.0, 31.0);
        chk(1000, -106.0, -106.0, 106.0, 106.0);
    }

    #[test]
    fn ports_flipped() {
        let body = Rect::from_min_max(pos2(-40.0, -40.0), pos2(40.0, 40.0));
        assert!(near2(port_pos_flipped(body, PortDir::In, 0, 1, true), pos2(40.0, 0.0)));
        assert!(near2(port_pos_flipped(body, PortDir::Out, 0, 1, true), pos2(-40.0, 0.0)));
        assert!(near2(port_pos_flipped(body, PortDir::In, 0, 1, false), pos2(-40.0, 0.0)));
    }

    #[test]
    fn ports() {
        let body = Rect::from_min_max(pos2(-40.0, -40.0), pos2(40.0, 40.0));
        assert!(near2(port_pos(body, PortDir::In, 0, 1), pos2(-40.0, 0.0)));
        assert!(near2(port_pos(body, PortDir::Out, 0, 1), pos2(40.0, 0.0)));
        let p = port_pos(body, PortDir::Out, 1, 2);
        assert!(near(p.y, 13.3333) && near(p.x, 40.0));
    }
}
