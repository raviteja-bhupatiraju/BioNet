//! WCAG contrast, CIELAB, colour-vision-deficiency simulation (pure math, used by the theme tests).
use egui::Color32;

pub fn srgb_to_linear(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(c: Color32) -> f64 {
    0.2126 * srgb_to_linear(c.r()) + 0.7152 * srgb_to_linear(c.g()) + 0.0722 * srgb_to_linear(c.b())
}

pub fn contrast_ratio(a: Color32, b: Color32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vision {
    Normal,
    Protan,
    Deutan,
    Tritan,
}

pub const ALL_VISIONS: [Vision; 4] = [Vision::Normal, Vision::Protan, Vision::Deutan, Vision::Tritan];

const PROTAN: [[f64; 3]; 3] = [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]];
const DEUTAN: [[f64; 3]; 3] = [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]];
const TRITAN: [[f64; 3]; 3] = [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]];

/// Linear RGB as seen with vision `v` (Machado et al. 2009, severity 1.0), clamped to [0, 1].
pub fn simulate_linear(c: Color32, v: Vision) -> [f64; 3] {
    let rgb = [srgb_to_linear(c.r()), srgb_to_linear(c.g()), srgb_to_linear(c.b())];
    let m = match v {
        Vision::Normal => return rgb,
        Vision::Protan => &PROTAN,
        Vision::Deutan => &DEUTAN,
        Vision::Tritan => &TRITAN,
    };
    let mut out = [0.0; 3];
    for (i, row) in m.iter().enumerate() {
        out[i] = (row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]).clamp(0.0, 1.0);
    }
    out
}

pub fn lab(c: Color32, v: Vision) -> [f64; 3] {
    let [r, g, b] = simulate_linear(c, v);
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f64| if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

pub fn delta_e76(a: Color32, b: Color32, v: Vision) -> f64 {
    let (la, lb) = (lab(a, v), lab(b, v));
    ((la[0] - lb[0]).powi(2) + (la[1] - lb[1]).powi(2) + (la[2] - lb[2]).powi(2)).sqrt()
}

pub fn min_pairwise_delta_e(colors: &[Color32], v: Vision) -> f64 {
    let mut m = f64::INFINITY;
    for i in 0..colors.len() {
        for j in i + 1..colors.len() {
            m = m.min(delta_e76(colors[i], colors[j], v));
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(h: u32) -> Color32 {
        Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
    }

    #[test]
    fn wcag_reference() {
        assert!((contrast_ratio(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 1e-6);
        assert!((contrast_ratio(rgb(0x777777), Color32::WHITE) - 4.478).abs() < 0.001);
    }

    #[test]
    fn lab_reference() {
        let w = lab(Color32::WHITE, Vision::Normal);
        assert!((w[0] - 100.0).abs() < 0.01 && w[1].abs() < 0.01 && w[2].abs() < 0.01, "{w:?}");
        let r = lab(rgb(0xFF0000), Vision::Normal);
        assert!((r[0] - 53.24).abs() < 0.05 && (r[1] - 80.09).abs() < 0.05 && (r[2] - 67.20).abs() < 0.05, "{r:?}");
    }

    #[test]
    fn palette_minima() {
        use crate::colors::*;
        let pal = [SKY_BLUE, BLUISH_GREEN, REDDISH_PURPLE, VERMILLION, ORANGE, YELLOW];
        let want = [33.4, 20.7, 17.0, 16.1];
        for (v, w) in ALL_VISIONS.iter().zip(want) {
            let m = min_pairwise_delta_e(&pal, *v);
            assert!((m - w).abs() < 0.2, "{v:?}: {m} vs {w}");
        }
        let exc_inh = [(Vision::Normal, 87.5), (Vision::Protan, 36.2), (Vision::Deutan, 17.9), (Vision::Tritan, 76.8)];
        for (v, w) in exc_inh {
            let d = delta_e76(rgb(0x009E73), rgb(0xCC79A7), v);
            assert!((d - w).abs() < 0.2, "{v:?}: {d} vs {w}");
        }
    }
}
