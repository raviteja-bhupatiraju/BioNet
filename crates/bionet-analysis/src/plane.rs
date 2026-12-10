//! Phase-plane tools on two states of a model: vector field, nullclines, fixed points, Jacobian
//! and the trace/determinant classification of book §7.3.1.
use crate::expr::EvalError;
use crate::model::{ModelError, OdeModel};
use std::fmt;

/// Two states of a model; every other state is frozen at `base`.
#[derive(Clone, Debug)]
pub struct Plane {
    pub model: OdeModel,
    pub ix: usize,
    pub iy: usize,
    pub base: Vec<f64>,
    pub t: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldSample {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
}

/// Polylines (in (x, y) coordinates) where dx/dt = 0 (`x_null`) and dy/dt = 0 (`y_null`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nullclines {
    pub x_null: Vec<Vec<(f64, f64)>>,
    pub y_null: Vec<Vec<(f64, f64)>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedPointKind {
    Saddle,
    StableNode,
    UnstableNode,
    StableSpiral,
    UnstableSpiral,
    Center,
    StableStar,
    UnstableStar,
    StableDegenerateNode,
    UnstableDegenerateNode,
    NonIsolated,
}

impl FixedPointKind {
    pub fn name(self) -> &'static str {
        match self {
            FixedPointKind::Saddle => "saddle",
            FixedPointKind::StableNode => "stable node",
            FixedPointKind::UnstableNode => "unstable node",
            FixedPointKind::StableSpiral => "stable spiral",
            FixedPointKind::UnstableSpiral => "unstable spiral",
            FixedPointKind::Center => "center",
            FixedPointKind::StableStar => "stable star",
            FixedPointKind::UnstableStar => "unstable star",
            FixedPointKind::StableDegenerateNode => "stable degenerate node",
            FixedPointKind::UnstableDegenerateNode => "unstable degenerate node",
            FixedPointKind::NonIsolated => "non-isolated",
        }
    }

    pub fn is_stable(self) -> bool {
        matches!(
            self,
            FixedPointKind::StableNode | FixedPointKind::StableSpiral | FixedPointKind::StableStar | FixedPointKind::StableDegenerateNode
        )
    }
}

impl fmt::Display for FixedPointKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FixedPoint {
    pub x: f64,
    pub y: f64,
    pub jacobian: [[f64; 2]; 2],
    pub trace: f64,
    pub det: f64,
    /// (re, im), sorted by real part descending (then imaginary part descending).
    pub eigenvalues: [(f64, f64); 2],
    pub kind: FixedPointKind,
}

impl FixedPoint {
    pub fn from_jacobian(x: f64, y: f64, j: [[f64; 2]; 2]) -> FixedPoint {
        FixedPoint { x, y, jacobian: j, trace: j[0][0] + j[1][1], det: det(&j), eigenvalues: eigen2(&j), kind: classify(&j) }
    }

    /// "unstable spiral (τ = 0.268, Δ = 0.857)"
    pub fn readout(&self) -> String {
        format!("{} (τ = {:.3}, Δ = {:.3})", self.kind, self.trace, self.det)
    }
}

fn det(j: &[[f64; 2]; 2]) -> f64 {
    j[0][0] * j[1][1] - j[0][1] * j[1][0]
}

/// Eigenvalues of a real 2×2 matrix as (re, im), larger real part first.
pub fn eigen2(j: &[[f64; 2]; 2]) -> [(f64, f64); 2] {
    let tr = j[0][0] + j[1][1];
    let disc = tr * tr - 4.0 * det(j);
    if disc >= 0.0 {
        // lambda^2 - tr lambda + det = 0, roots q and det/q (cancellation-free)
        let sign = if tr < 0.0 { -1.0 } else { 1.0 };
        let q = 0.5 * (tr + sign * disc.sqrt());
        let (a, b) = if q == 0.0 { (0.0, 0.0) } else { (q, det(j) / q) };
        let (r1, r2) = (a.max(b), a.min(b));
        [(r1, 0.0), (r2, 0.0)]
    } else {
        let im = (-disc).sqrt() / 2.0;
        [(tr / 2.0, im), (tr / 2.0, -im)]
    }
}

/// Book §7.3.1: saddle (Δ < 0), non-isolated (Δ = 0), center (Δ > 0, τ = 0), spiral (τ² < 4Δ),
/// node (τ² > 4Δ), star or degenerate node (τ² = 4Δ; star iff J is a multiple of the identity).
/// Equalities use a relative tolerance of 1e-9 of the matrix scale.
pub fn classify(j: &[[f64; 2]; 2]) -> FixedPointKind {
    let scale = j.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs())).max(f64::MIN_POSITIVE);
    let eps = 1e-9 * scale;
    let (tr, d) = (j[0][0] + j[1][1], det(j));
    let disc = tr * tr - 4.0 * d;
    let stable = tr < 0.0;
    if d.abs() <= eps * scale {
        FixedPointKind::NonIsolated
    } else if d < 0.0 {
        FixedPointKind::Saddle
    } else if tr.abs() <= eps {
        FixedPointKind::Center
    } else if disc.abs() <= 4.0 * eps * scale {
        let scalar = j[0][1].abs() <= eps && j[1][0].abs() <= eps && (j[0][0] - j[1][1]).abs() <= eps;
        match (scalar, stable) {
            (true, true) => FixedPointKind::StableStar,
            (true, false) => FixedPointKind::UnstableStar,
            (false, true) => FixedPointKind::StableDegenerateNode,
            (false, false) => FixedPointKind::UnstableDegenerateNode,
        }
    } else if disc < 0.0 {
        if stable {
            FixedPointKind::StableSpiral
        } else {
            FixedPointKind::UnstableSpiral
        }
    } else if stable {
        FixedPointKind::StableNode
    } else {
        FixedPointKind::UnstableNode
    }
}

impl Plane {
    /// `x` and `y` are state names; the other states sit at the model's initial state.
    pub fn new(model: OdeModel, x: &str, y: &str) -> Result<Plane, ModelError> {
        let ix = model.state_index(x).ok_or_else(|| ModelError::UnknownState(x.into()))?;
        let iy = model.state_index(y).ok_or_else(|| ModelError::UnknownState(y.into()))?;
        if ix == iy {
            return Err(ModelError::NotTwoStates(format!("phase plane needs two different states, got {x} twice")));
        }
        let base = model.initial_state()?;
        Ok(Plane { model, ix, iy, base, t: 0.0 })
    }

    pub fn with_base(mut self, base: Vec<f64>) -> Plane {
        self.base = base;
        self
    }

    pub fn with_time(mut self, t: f64) -> Plane {
        self.t = t;
        self
    }

    fn point(&self, x: f64, y: f64) -> Vec<f64> {
        let mut p = self.base.clone();
        p[self.ix] = x;
        p[self.iy] = y;
        p
    }

    pub fn f(&self, x: f64, y: f64) -> Result<(f64, f64), EvalError> {
        let r = self.model.rhs(self.t, &self.point(x, y))?;
        Ok((r[self.ix], r[self.iy]))
    }

    pub fn jacobian(&self, x: f64, y: f64) -> Result<[[f64; 2]; 2], EvalError> {
        let p = self.point(x, y);
        let e = |i, j| self.model.jac_entry(i, j, self.t, &p);
        Ok([[e(self.ix, self.ix)?, e(self.ix, self.iy)?], [e(self.iy, self.ix)?, e(self.iy, self.iy)?]])
    }

    /// Central differences with step h.
    pub fn jacobian_fd(&self, x: f64, y: f64, h: f64) -> Result<[[f64; 2]; 2], EvalError> {
        let (a1, b1) = self.f(x + h, y)?;
        let (a0, b0) = self.f(x - h, y)?;
        let (c1, d1) = self.f(x, y + h)?;
        let (c0, d0) = self.f(x, y - h)?;
        let k = 0.5 / h;
        Ok([[(a1 - a0) * k, (c1 - c0) * k], [(b1 - b0) * k, (d1 - d0) * k]])
    }

    fn grid(r: (f64, f64), n: usize) -> Vec<f64> {
        let n = n.max(2);
        (0..n).map(|i| r.0 + (r.1 - r.0) * i as f64 / (n - 1) as f64).collect()
    }

    pub fn vector_field(&self, xr: (f64, f64), yr: (f64, f64), nx: usize, ny: usize) -> Result<Vec<FieldSample>, EvalError> {
        let (xs, ys) = (Self::grid(xr, nx), Self::grid(yr, ny));
        let mut out = Vec::with_capacity(xs.len() * ys.len());
        for &y in &ys {
            for &x in &xs {
                let (dx, dy) = self.f(x, y)?;
                out.push(FieldSample { x, y, dx, dy });
            }
        }
        Ok(out)
    }

    /// Marching squares on the sign of each component over an nx × ny grid; segments are joined
    /// into polylines. Zero crossings are located by linear interpolation along cell edges.
    pub fn nullclines(&self, xr: (f64, f64), yr: (f64, f64), nx: usize, ny: usize) -> Result<Nullclines, EvalError> {
        let (xs, ys) = (Self::grid(xr, nx), Self::grid(yr, ny));
        let mut fx = vec![vec![0.0; xs.len()]; ys.len()];
        let mut fy = fx.clone();
        for (j, &y) in ys.iter().enumerate() {
            for (i, &x) in xs.iter().enumerate() {
                let (a, b) = self.f(x, y)?;
                fx[j][i] = a;
                fy[j][i] = b;
            }
        }
        Ok(Nullclines { x_null: contour(&xs, &ys, &fx), y_null: contour(&xs, &ys, &fy) })
    }

    /// Newton's method from (x, y), at most 100 iterations; Err-free None if it does not converge.
    pub fn newton(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let (mut x, mut y) = (x, y);
        for _ in 0..100 {
            let (a, b) = self.f(x, y).ok()?;
            if !(a.is_finite() && b.is_finite()) {
                return None;
            }
            let j = self.jacobian(x, y).ok()?;
            let d = det(&j);
            if d == 0.0 || !d.is_finite() {
                return None;
            }
            let dx = (a * j[1][1] - b * j[0][1]) / d;
            let dy = (b * j[0][0] - a * j[1][0]) / d;
            x -= dx;
            y -= dy;
            if dx.abs() <= 1e-13 * (1.0 + x.abs()) && dy.abs() <= 1e-13 * (1.0 + y.abs()) {
                let (a, b) = self.f(x, y).ok()?;
                let scale = 1.0 + self.f(x + 1.0, y).map(|(p, q)| p.abs() + q.abs()).unwrap_or(1.0);
                return (a.abs() + b.abs() <= 1e-9 * scale).then_some((x, y));
            }
        }
        None
    }

    pub fn fixed_point_at(&self, x: f64, y: f64) -> Result<FixedPoint, EvalError> {
        Ok(FixedPoint::from_jacobian(x, y, self.jacobian(x, y)?))
    }

    /// Newton from every point of a seeds × seeds grid over the box; roots inside the box
    /// (slightly enlarged), deduplicated, sorted by x then y.
    pub fn fixed_points(&self, xr: (f64, f64), yr: (f64, f64), seeds: usize) -> Vec<FixedPoint> {
        let (xs, ys) = (Self::grid(xr, seeds), Self::grid(yr, seeds));
        let (wx, wy) = ((xr.1 - xr.0).abs(), (yr.1 - yr.0).abs());
        let inside = |x: f64, y: f64| {
            x >= xr.0.min(xr.1) - 0.01 * wx && x <= xr.0.max(xr.1) + 0.01 * wx && y >= yr.0.min(yr.1) - 0.01 * wy && y <= yr.0.max(yr.1) + 0.01 * wy
        };
        let mut roots: Vec<(f64, f64)> = Vec::new();
        for &y0 in &ys {
            for &x0 in &xs {
                if let Some((x, y)) = self.newton(x0, y0) {
                    let dup = roots.iter().any(|&(a, b)| (a - x).abs() <= 1e-7 * (1.0 + wx) && (b - y).abs() <= 1e-7 * (1.0 + wy));
                    if inside(x, y) && !dup {
                        roots.push((x, y));
                    }
                }
            }
        }
        roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        roots.into_iter().filter_map(|(x, y)| self.fixed_point_at(x, y).ok()).collect()
    }
}

/// Marching-squares zero contour of `f` sampled at f[j][i] = f(xs[i], ys[j]).
fn contour(xs: &[f64], ys: &[f64], f: &[Vec<f64>]) -> Vec<Vec<(f64, f64)>> {
    let interp = |p: (f64, f64, f64), q: (f64, f64, f64)| -> (f64, f64) {
        let s = if p.2 == q.2 { 0.5 } else { p.2 / (p.2 - q.2) };
        (p.0 + s * (q.0 - p.0), p.1 + s * (q.1 - p.1))
    };
    let mut segs: Vec<((f64, f64), (f64, f64))> = Vec::new();
    for j in 0..ys.len().saturating_sub(1) {
        for i in 0..xs.len().saturating_sub(1) {
            // corners counter-clockwise: (i,j) (i+1,j) (i+1,j+1) (i,j+1)
            let c = [
                (xs[i], ys[j], f[j][i]),
                (xs[i + 1], ys[j], f[j][i + 1]),
                (xs[i + 1], ys[j + 1], f[j + 1][i + 1]),
                (xs[i], ys[j + 1], f[j + 1][i]),
            ];
            if c.iter().any(|p| !p.2.is_finite()) {
                continue;
            }
            let pts: Vec<(f64, f64)> =
                (0..4).filter_map(|e| {
                    let (p, q) = (c[e], c[(e + 1) % 4]);
                    ((p.2 < 0.0) != (q.2 < 0.0)).then(|| interp(p, q))
                })
                .collect();
            match pts.len() {
                2 => segs.push((pts[0], pts[1])),
                4 => {
                    // saddle cell: disambiguate with the centre value
                    let centre = c.iter().map(|p| p.2).sum::<f64>() / 4.0;
                    if (centre < 0.0) == (c[0].2 < 0.0) {
                        segs.push((pts[0], pts[1]));
                        segs.push((pts[2], pts[3]));
                    } else {
                        segs.push((pts[0], pts[3]));
                        segs.push((pts[1], pts[2]));
                    }
                }
                _ => {}
            }
        }
    }
    join_segments(segs)
}

fn join_segments(mut segs: Vec<((f64, f64), (f64, f64))>) -> Vec<Vec<(f64, f64)>> {
    let close = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= 1e-12 * (1.0 + a.0.abs()) && (a.1 - b.1).abs() <= 1e-12 * (1.0 + a.1.abs());
    let mut lines = Vec::new();
    while let Some((a, b)) = segs.pop() {
        let mut line = vec![a, b];
        loop {
            let end = *line.last().unwrap_or(&a);
            let start = line[0];
            if let Some(k) = segs.iter().position(|s| close(s.0, end) || close(s.1, end)) {
                let s = segs.swap_remove(k);
                line.push(if close(s.0, end) { s.1 } else { s.0 });
            } else if let Some(k) = segs.iter().position(|s| close(s.0, start) || close(s.1, start)) {
                let s = segs.swap_remove(k);
                line.insert(0, if close(s.0, start) { s.1 } else { s.0 });
            } else {
                break;
            }
        }
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification_table() {
        use FixedPointKind::*;
        assert_eq!(classify(&[[3.0, 3.0], [-1.0 / 3.0, 0.0]]), UnstableNode);
        assert_eq!(classify(&[[-1.0, 0.0], [0.0, 2.0]]), Saddle);
        assert_eq!(classify(&[[0.0, 1.0], [-2.0, 0.0]]), Center);
        assert_eq!(classify(&[[-0.1, 1.0], [-2.0, -0.1]]), StableSpiral);
        assert_eq!(classify(&[[0.1, 1.0], [-2.0, 0.1]]), UnstableSpiral);
        assert_eq!(classify(&[[-2.0, 0.0], [0.0, -2.0]]), StableStar);
        assert_eq!(classify(&[[2.0, 1.0], [0.0, 2.0]]), UnstableDegenerateNode);
        assert_eq!(classify(&[[-1.0, -2.0], [-3.0, -4.0]]), Saddle);
        assert_eq!(classify(&[[1.0, 2.0], [2.0, 4.0]]), NonIsolated);
        assert_eq!(classify(&[[-3.0, 0.0], [0.0, -1.0]]), StableNode);
    }

    #[test]
    fn eigenvalues() {
        let e = eigen2(&[[3.0, 3.0], [-1.0 / 3.0, 0.0]]);
        assert!((e[0].0 - 2.618033988749895).abs() < 1e-12 && (e[1].0 - 0.3819660112501051).abs() < 1e-12, "{e:?}");
        let e = eigen2(&[[0.0, 1.0], [-2.0, 0.0]]);
        assert_eq!(e[0].0, 0.0);
        assert!((e[0].1 - 2f64.sqrt()).abs() < 1e-15 && e[1].1 < 0.0);
        let e = eigen2(&[[-1.0, 0.0], [0.0, 2.0]]);
        assert_eq!((e[0].0, e[1].0), (2.0, -1.0));
        let e = eigen2(&[[0.0, 0.0], [0.0, 0.0]]);
        assert_eq!((e[0].0, e[1].0), (0.0, 0.0));
    }
}
