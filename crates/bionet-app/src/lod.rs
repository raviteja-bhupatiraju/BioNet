//! Level of detail, culling, and the global neuron draw budget.
use crate::geom::{GridLayout, NEURON_PITCH};
use egui::Rect;
use std::ops::Range;

pub const LOD_DOTS_MIN_PITCH_PX: f32 = 3.0;
pub const LOD_CIRCLES_MIN_PITCH_PX: f32 = 12.0;
pub const LOD_INDEX_LABEL_MIN_PITCH_PX: f32 = 28.0;
pub const NEURON_DRAW_BUDGET: u32 = 150_000;
pub const PORTS_MIN_BODY_PX: f32 = 24.0;
pub const LABEL_MIN_BODY_PX: f32 = 40.0;
/// Height of a population card's header strip above its body (screen px).
pub const HEADER_PX: f32 = 22.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    Blob,
    Dots,
    Circles,
}

pub fn pitch_px(zoom: f32) -> f32 {
    NEURON_PITCH * zoom
}

pub fn lod_for_zoom(zoom: f32) -> Lod {
    let p = pitch_px(zoom);
    if p < LOD_DOTS_MIN_PITCH_PX {
        Lod::Blob
    } else if p < LOD_CIRCLES_MIN_PITCH_PX {
        Lod::Dots
    } else {
        Lod::Circles
    }
}

pub fn show_index_labels(zoom: f32) -> bool {
    pitch_px(zoom) >= LOD_INDEX_LABEL_MIN_PITCH_PX
}

pub fn show_ports(body_screen: Rect) -> bool {
    body_screen.height() >= PORTS_MIN_BODY_PX
}

pub fn show_label(body_screen: Rect) -> bool {
    body_screen.width() >= LABEL_MIN_BODY_PX
}

pub fn is_visible(body_screen: Rect, clip: Rect) -> bool {
    body_screen.expand(2.0).intersects(clip)
}

fn axis_range(vmin: f32, vmax: f32, gmin: f32, n: u32) -> Range<u32> {
    let a = ((vmin - gmin) / NEURON_PITCH).floor();
    let b = ((vmax - gmin) / NEURON_PITCH).ceil();
    let a = a.clamp(0.0, n as f32) as u32;
    let b = b.clamp(0.0, n as f32) as u32;
    if b <= a {
        0..0
    } else {
        a..b
    }
}

/// (cols, rows) of grid cells overlapping `visible_world`; both empty (0..0) if nothing is visible.
pub fn visible_cells(grid: &GridLayout, visible_world: Rect) -> (Range<u32>, Range<u32>) {
    let cols = axis_range(visible_world.min.x, visible_world.max.x, grid.grid_min.x, grid.cols);
    let rows = axis_range(visible_world.min.y, visible_world.max.y, grid.grid_min.y, grid.rows);
    if cols.is_empty() || rows.is_empty() {
        (0..0, 0..0)
    } else {
        (cols, rows)
    }
}

pub fn visible_count(grid: &GridLayout, visible_world: Rect) -> u32 {
    let (cols, rows) = visible_cells(grid, visible_world);
    let mut total = 0u32;
    for r in rows {
        let row_start = r * grid.cols;
        if row_start >= grid.size {
            break;
        }
        let in_row = (grid.size - row_start).min(grid.cols);
        let hi = cols.end.min(in_row);
        if hi > cols.start {
            total += hi - cols.start;
        }
    }
    total
}

/// Assign a LOD to each visible population in draw order, honouring the global budget.
pub fn assign_lod(zoom: f32, visible_counts: &[u32]) -> Vec<Lod> {
    let base = lod_for_zoom(zoom);
    if base == Lod::Blob {
        return vec![Lod::Blob; visible_counts.len()];
    }
    let mut total = 0u64;
    visible_counts
        .iter()
        .map(|&c| {
            if total + c as u64 > NEURON_DRAW_BUDGET as u64 {
                Lod::Blob
            } else {
                total += c as u64;
                base
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::grid_layout;
    use egui::{pos2, vec2};

    #[test]
    fn lod_thresholds() {
        assert_eq!(lod_for_zoom(0.25), Lod::Blob);
        assert_eq!(lod_for_zoom(0.5), Lod::Dots);
        assert_eq!(lod_for_zoom(1.999), Lod::Dots);
        assert_eq!(lod_for_zoom(2.0), Lod::Circles);
        assert_eq!(lod_for_zoom(5.0), Lod::Circles);
        assert!(!show_index_labels(4.6));
        assert!(show_index_labels(4.7));
    }

    #[test]
    fn budget() {
        assert_eq!(assign_lod(1.0, &[100_000, 40_000, 20_000]), vec![Lod::Dots, Lod::Dots, Lod::Blob]);
        assert_eq!(assign_lod(0.25, &[10]), vec![Lod::Blob]);
        assert_eq!(assign_lod(3.0, &[10, 10]), vec![Lod::Circles, Lod::Circles]);
    }

    #[test]
    fn visible_cells_quadrant() {
        let g = grid_layout(pos2(0.0, 0.0), 100);
        let vis = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        assert_eq!(visible_cells(&g, vis), (5..10, 5..10));
        assert_eq!(visible_count(&g, vis), 25);
    }

    #[test]
    fn visible_cells_outside() {
        let g = grid_layout(pos2(0.0, 0.0), 100);
        let vis = Rect::from_min_max(pos2(500.0, 500.0), pos2(600.0, 600.0));
        assert_eq!(visible_cells(&g, vis), (0..0, 0..0));
        assert_eq!(visible_count(&g, vis), 0);
    }

    #[test]
    fn visible_count_partial_row() {
        let g = grid_layout(pos2(0.0, 0.0), 50);
        assert_eq!(visible_count(&g, g.grid_rect()), 50);
    }

    #[test]
    fn culling() {
        let clip = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
        assert!(is_visible(Rect::from_min_max(pos2(-40.0, -40.0), pos2(40.0, 40.0)), clip));
        assert!(!is_visible(Rect::from_min_max(pos2(860.0, 260.0), pos2(940.0, 340.0)), clip));
    }

    #[test]
    fn ports_labels() {
        assert!(!show_ports(Rect::from_min_size(pos2(0.0, 0.0), vec2(80.0, 23.9))));
        assert!(show_ports(Rect::from_min_size(pos2(0.0, 0.0), vec2(80.0, 24.0))));
        assert!(!show_label(Rect::from_min_size(pos2(0.0, 0.0), vec2(39.9, 50.0))));
    }
}
