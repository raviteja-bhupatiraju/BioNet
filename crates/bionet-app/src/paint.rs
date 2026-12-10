//! Mesh builders (pure) and painting helpers. `submit_neurons` is the single seam for a future wgpu callback.
use crate::lod::Lod;
use egui::epaint::{Mesh, Shape};
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke};

pub struct NeuronBatch {
    /// Screen positions.
    pub centers: Vec<Pos2>,
    pub colors: Vec<Color32>,
    pub size_px: f32,
    /// Dots or Circles.
    pub shape: Lod,
}

/// Segments so the polygon's edge deviates from a true circle by at most ~0.2 px (8 at tiny sizes, 64 at most).
pub fn circle_segments(radius_px: f32) -> usize {
    let r = radius_px.max(0.5);
    let half = (1.0 - 0.2 / r).clamp(-1.0, 1.0).acos();
    ((std::f32::consts::PI / half.max(1e-3)).ceil() as usize).clamp(8, 64)
}

pub fn build_neuron_mesh(b: &NeuronBatch) -> Mesh {
    let mut mesh = Mesh::default();
    let n = b.centers.len();
    match b.shape {
        Lod::Circles => {
            let seg = circle_segments(b.size_px);
            mesh.reserve_vertices(n * (seg + 1));
            mesh.reserve_triangles(n * seg);
            for (c, col) in b.centers.iter().zip(b.colors.iter()) {
                let base = mesh.vertices.len() as u32;
                mesh.colored_vertex(*c, *col);
                for k in 0..seg {
                    let a = k as f32 / seg as f32 * std::f32::consts::TAU;
                    mesh.colored_vertex(*c + vec2(a.cos(), a.sin()) * b.size_px, *col);
                }
                for k in 0..seg as u32 {
                    mesh.add_triangle(base, base + 1 + k, base + 1 + (k + 1) % seg as u32);
                }
            }
        }
        _ => {
            mesh.reserve_vertices(n * 4);
            mesh.reserve_triangles(n * 2);
            let h = b.size_px / 2.0;
            for (c, col) in b.centers.iter().zip(b.colors.iter()) {
                let base = mesh.vertices.len() as u32;
                mesh.colored_vertex(pos2(c.x - h, c.y - h), *col);
                mesh.colored_vertex(pos2(c.x + h, c.y - h), *col);
                mesh.colored_vertex(pos2(c.x + h, c.y + h), *col);
                mesh.colored_vertex(pos2(c.x - h, c.y + h), *col);
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.add_triangle(base, base + 2, base + 3);
            }
        }
    }
    mesh
}

/// Future GPU path: replace the body with an `egui_wgpu::Callback` drawing instanced quads.
pub fn submit_neurons(painter: &Painter, b: &NeuronBatch) {
    if b.centers.is_empty() {
        return;
    }
    painter.add(Shape::mesh(build_neuron_mesh(b)));
}

/// A cell's spike light this frame (DN3). A cell that fires at most three times a second on screen lights its
/// whole body (`full`); a faster one, and every cell under Reduce motion, only glows along its outline (`glow`), so
/// nothing large strobes (WCAG 2.3.1 allows three flashes a second).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flash {
    /// Whole-body flash, 1 at a spike and fading to 0.
    pub full: f32,
    /// Outline glow, 1 at a spike and decaying slowly, so steady fast firing reads as a steady glow.
    pub glow: f32,
}

/// How a one-cell group looks this frame (Designer 5b, D11).
pub struct CellLook {
    /// Voltage fill from reset (0, empty) to the firing line (1, which only a spike reaches: `canvas::SUB_FILL_MAX`).
    pub fill: f32,
    pub flash: Flash,
    /// The group's kind colour: the outline, dendrites, axon and the voltage fill.
    pub color: Color32,
    pub body_bg: Color32,
    pub flash_color: Color32,
    /// The dashed firing line the fill rises toward.
    pub ring_color: Color32,
    /// The spreading halo of a spike (off under Reduce motion; the body still lights up).
    pub halo: bool,
    /// Inputs on the right.
    pub flipped: bool,
    /// A double outline: the second group of its colour role (DN8).
    pub double: bool,
}

/// Radius of a cell body drawn in `body` (screen px): never so small that a spike flash is lost when zoomed out.
pub fn cell_radius(body: Rect) -> f32 {
    (0.3 * body.height()).max(3.0)
}

/// Vertical offsets of a cell's three dendrites, as a share of the body height.
const DENDRITES: [f32; 3] = [-0.32, 0.0, 0.32];

/// The outer end of a dendrite (the middle one reaches the input dot).
fn dendrite_tip(body: Rect, flipped: bool, dy: f32) -> Pos2 {
    let (in_x, side) = if flipped { (body.right(), -1.0) } else { (body.left(), 1.0) };
    pos2(in_x + side * 0.9 * (body.center().x - in_x).abs() * dy.abs(), body.center().y + dy * body.height())
}

/// The outer end of a cell's lowest dendrite (the Push dial joins it).
pub fn lower_dendrite_tip(body: Rect, flipped: bool) -> Pos2 {
    dendrite_tip(body, flipped, DENDRITES[2])
}

/// The radius of the dashed firing line inside a cell body of radius `r`: the voltage fill is full there.
pub fn firing_ring_radius(r: f32) -> f32 {
    0.8 * r
}

/// A neuron drawn as a cell: dendrites to the input side, a body that fills toward its dashed firing line as the
/// voltage rises, and an axon to the output side. On a spike the whole body lights up and a halo spreads out.
pub fn paint_cell(p: &Painter, body: Rect, look: &CellLook) {
    let c = body.center();
    let r = cell_radius(body);
    let side = if look.flipped { -1.0 } else { 1.0 };
    let w = (0.07 * body.height()).clamp(1.5, 4.0);
    let stroke = Stroke::new(w, look.color);
    let out_x = if look.flipped { body.left() } else { body.right() };
    for dy in DENDRITES {
        p.line_segment([c - vec2(side * r * 0.7, -dy * r), dendrite_tip(body, look.flipped, dy)], stroke);
    }
    p.line_segment([c + vec2(side * r, 0.0), pos2(out_x, c.y)], stroke);
    let flash = look.flash.full.clamp(0.0, 1.0);
    let ring = firing_ring_radius(r);
    let fill_r = ring * look.fill.clamp(0.0, 1.0);
    if flash > 0.0 && look.halo {
        p.circle_filled(c, r * (1.0 + 0.4 * (1.0 - flash)), crate::colors::with_alpha(look.color, (90.0 * flash) as u8));
    }
    p.circle_filled(c, r, look.body_bg);
    if flash > 0.0 {
        // the flash drains from the whole body in the flash colour back into the voltage fill, in solid colours
        // (an alpha fade over the dark body read as a grey disc)
        let rad = fill_r + (r - fill_r) * flash;
        p.circle_filled(c, rad, crate::colors::lerp(look.color, look.flash_color, flash));
    } else if fill_r > 0.0 {
        p.circle_filled(c, fill_r, look.color);
    }
    if r >= 6.0 && flash < 0.5 {
        let n = 32;
        let pts: Vec<Pos2> = (0..=n).map(|i| c + ring * vec2((i as f32 * std::f32::consts::TAU / n as f32).cos(), (i as f32 * std::f32::consts::TAU / n as f32).sin())).collect();
        let dash = (0.25 * ring).clamp(2.0, 6.0);
        for seg in dashed_polyline(&pts, dash, 0.7 * dash) {
            p.line_segment(seg, Stroke::new((0.25 * w).clamp(1.5, 2.0), look.ring_color));
        }
    }
    if look.double && r >= 8.0 {
        p.circle_stroke(c, r + w + 1.5, Stroke::new((0.6 * w).max(1.5), look.color));
    }
    let glow = look.flash.glow.clamp(0.0, 1.0);
    if glow > 0.0 {
        let lit = glow_color(look.color);
        p.circle_stroke(c, r + 2.5, Stroke::new(3.0, crate::colors::with_alpha(lit, (110.0 * glow) as u8)));
        p.circle_stroke(c, r, Stroke::new(w.max(3.0), crate::colors::lerp(look.color, lit, glow)));
        return;
    }
    p.circle_stroke(c, r, stroke);
}

/// The glow of a fast-firing part: its kind colour lightened toward white (olive on cream read as "sick", M1).
pub fn glow_color(kind: Color32) -> Color32 {
    crate::colors::lerp(kind, Color32::WHITE, 0.6)
}

/// Dash segments along a polyline: `on` px drawn, `off` px skipped. Zero-length pieces are dropped.
pub fn dashed_polyline(pts: &[Pos2], on: f32, off: f32) -> Vec<[Pos2; 2]> {
    let mut out = Vec::new();
    if pts.len() < 2 || on <= 0.0 {
        return out;
    }
    let mut drawing = true;
    let mut left = on;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b - a).length();
        if len <= 0.0 {
            continue;
        }
        let dir = (b - a) / len;
        let mut pos = 0.0f32;
        while pos < len - 1e-4 {
            let step = left.min(len - pos);
            if drawing && step > 1e-4 {
                out.push([a + dir * pos, a + dir * (pos + step)]);
            }
            pos += step;
            left -= step;
            if left <= 1e-4 {
                drawing = !drawing;
                left = if drawing { on } else { off.max(0.1) };
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(n: usize, shape: Lod) -> NeuronBatch {
        NeuronBatch {
            centers: (0..n).map(|i| pos2(i as f32 * 5.0, 0.0)).collect(),
            colors: vec![Color32::WHITE; n],
            size_px: 3.0,
            shape,
        }
    }

    #[test]
    fn mesh_counts_dots() {
        let m = build_neuron_mesh(&batch(25, Lod::Dots));
        assert_eq!((m.vertices.len(), m.indices.len()), (100, 150));
    }

    #[test]
    fn mesh_counts_circles() {
        let seg = circle_segments(3.0);
        let m = build_neuron_mesh(&batch(25, Lod::Circles));
        assert_eq!((m.vertices.len(), m.indices.len()), (25 * (seg + 1), 25 * seg * 3));
    }

    #[test]
    fn big_circles_are_smooth() {
        assert_eq!(circle_segments(0.5), 8);
        assert!(circle_segments(80.0) >= 40, "an 80 px radius disc must not look like a polygon");
        assert_eq!(circle_segments(10_000.0), 64);
    }

    #[test]
    fn mesh_empty() {
        assert_eq!(build_neuron_mesh(&batch(0, Lod::Dots)).vertices.len(), 0);
    }

    #[test]
    fn dashes() {
        let d = dashed_polyline(&[pos2(0.0, 0.0), pos2(20.0, 0.0)], 6.0, 4.0);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0], [pos2(0.0, 0.0), pos2(6.0, 0.0)]);
        assert_eq!(d[1], [pos2(10.0, 0.0), pos2(16.0, 0.0)]);
    }
}
