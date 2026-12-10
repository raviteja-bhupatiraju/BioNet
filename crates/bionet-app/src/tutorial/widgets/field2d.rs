//! Widget kind `field2d`: direction field, nullclines, fixed points and trajectories of a 2-D expression system;
//! plane `trace_det` adds the tau-Delta plane with a draggable point (W-field, W-trace-det, W-trap).
use super::explorer::{question_ui, slider};
use super::spec::{Field2d, Plane};
use super::{QuestionState, WidgetCtx, WidgetOut};
use crate::theme;
use crate::tutorial::expr;
use bionet_core::ir::Expr;
use egui::{pos2, vec2, Color32, Painter, Rect, Sense, Stroke, Ui};
use std::collections::BTreeMap;

pub const FIELD_H: f32 = 300.0;

#[derive(Clone, Debug, Default)]
pub struct State {
    pub params: BTreeMap<String, f64>,
    pub starts: Vec<(f64, f64)>,
    pub region: Option<([f64; 2], [f64; 2])>,
    pub questions: BTreeMap<String, QuestionState>,
    parsed: Option<(Result<Expr, String>, Result<Expr, String>)>,
    cache_key: u64,
    cache: Option<Computed>,
}

#[derive(Clone, Debug, Default)]
pub struct Computed {
    pub arrows: Vec<((f64, f64), (f64, f64))>,
    pub x_null: Vec<[(f64, f64); 2]>,
    pub y_null: Vec<[(f64, f64); 2]>,
    pub fixed: Vec<FixedPt>,
    pub trajectories: Vec<Vec<(f64, f64)>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FixedPt {
    pub x: f64,
    pub y: f64,
    pub kind: bionet_analysis::FixedPointKind,
    pub tau: f64,
    pub delta: f64,
}

impl FixedPt {
    pub fn readout(&self) -> String {
        format!("{} (\u{03C4} = {:.3}, \u{0394} = {:.3})", self.kind.name(), self.tau, self.delta)
    }
}

impl State {
    pub fn new(w: &Field2d) -> Self {
        State {
            params: w.params.iter().map(|p| (p.name.clone(), p.value)).collect(),
            starts: w.starts.iter().map(|p| (p.x, p.y)).collect(),
            region: w.region.as_ref().map(|r| (r.x, r.y)),
            ..Default::default()
        }
    }
}

/// The right-hand side as a closure-friendly evaluator.
pub struct Rhs<'a> {
    pub dx: &'a Expr,
    pub dy: &'a Expr,
    pub xn: &'a str,
    pub yn: &'a str,
    pub scope: BTreeMap<String, f64>,
}

impl Rhs<'_> {
    pub fn f(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let mut sc = self.scope.clone();
        sc.insert(self.xn.to_string(), x);
        sc.insert(self.yn.to_string(), y);
        let a = bionet_analysis::eval(self.dx, &sc).ok()?;
        let b = bionet_analysis::eval(self.dy, &sc).ok()?;
        (a.is_finite() && b.is_finite()).then_some((a, b))
    }
    pub fn jac(&self, x: f64, y: f64) -> Option<[[f64; 2]; 2]> {
        let h = 1e-6 * (1.0 + x.abs().max(y.abs()));
        let (fxp, fxm) = (self.f(x + h, y)?, self.f(x - h, y)?);
        let (fyp, fym) = (self.f(x, y + h)?, self.f(x, y - h)?);
        Some([[(fxp.0 - fxm.0) / (2.0 * h), (fyp.0 - fym.0) / (2.0 * h)], [(fxp.1 - fxm.1) / (2.0 * h), (fyp.1 - fym.1) / (2.0 * h)]])
    }
}

/// Fixed points by Newton from a grid of seeds; duplicates merged.
pub fn fixed_points(r: &Rhs, xr: (f64, f64), yr: (f64, f64)) -> Vec<FixedPt> {
    let mut out: Vec<FixedPt> = Vec::new();
    let n = 9;
    for i in 0..n {
        for j in 0..n {
            let (mut x, mut y) = (xr.0 + (xr.1 - xr.0) * (i as f64 + 0.5) / n as f64, yr.0 + (yr.1 - yr.0) * (j as f64 + 0.5) / n as f64);
            let mut ok = false;
            for _ in 0..40 {
                let (Some((a, b)), Some(jm)) = (r.f(x, y), r.jac(x, y)) else { break };
                let det = jm[0][0] * jm[1][1] - jm[0][1] * jm[1][0];
                if det.abs() < 1e-14 {
                    break;
                }
                let dx = (a * jm[1][1] - b * jm[0][1]) / det;
                let dy = (b * jm[0][0] - a * jm[1][0]) / det;
                x -= dx;
                y -= dy;
                if dx.abs() + dy.abs() < 1e-12 * (1.0 + x.abs() + y.abs()) {
                    ok = true;
                    break;
                }
            }
            let (wx, wy) = (xr.1 - xr.0, yr.1 - yr.0);
            if !ok || x < xr.0 - 0.25 * wx || x > xr.1 + 0.25 * wx || y < yr.0 - 0.25 * wy || y > yr.1 + 0.25 * wy {
                continue;
            }
            if out.iter().any(|p| (p.x - x).abs() < 1e-6 * (1.0 + wx) && (p.y - y).abs() < 1e-6 * (1.0 + wy)) {
                continue;
            }
            if let Some(jm) = r.jac(x, y) {
                let tau = jm[0][0] + jm[1][1];
                let delta = jm[0][0] * jm[1][1] - jm[0][1] * jm[1][0];
                out.push(FixedPt { x, y, kind: bionet_analysis::classify(&jm), tau, delta });
            }
        }
    }
    out
}

/// Zero contour of `g` on an n x n grid (marching squares, segments).
pub fn contour(g: &dyn Fn(f64, f64) -> Option<f64>, xr: (f64, f64), yr: (f64, f64), n: usize) -> Vec<[(f64, f64); 2]> {
    let xs: Vec<f64> = (0..=n).map(|i| xr.0 + (xr.1 - xr.0) * i as f64 / n as f64).collect();
    let ys: Vec<f64> = (0..=n).map(|j| yr.0 + (yr.1 - yr.0) * j as f64 / n as f64).collect();
    let v: Vec<Vec<Option<f64>>> = xs.iter().map(|x| ys.iter().map(|y| g(*x, *y)).collect()).collect();
    let mut segs = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let vals: Vec<Option<f64>> = c.iter().map(|(a, b)| v[*a][*b]).collect();
            if vals.iter().any(|x| x.is_none()) {
                continue;
            }
            let vals: Vec<f64> = vals.into_iter().map(|x| x.unwrap()).collect();
            let mut pts = Vec::new();
            for e in 0..4 {
                let (a, b) = (e, (e + 1) % 4);
                let (va, vb) = (vals[a], vals[b]);
                if (va < 0.0) != (vb < 0.0) {
                    let t = va / (va - vb);
                    let pa = (xs[c[a].0], ys[c[a].1]);
                    let pb = (xs[c[b].0], ys[c[b].1]);
                    pts.push((pa.0 + t * (pb.0 - pa.0), pa.1 + t * (pb.1 - pa.1)));
                }
            }
            if pts.len() == 2 {
                segs.push([pts[0], pts[1]]);
            } else if pts.len() == 4 {
                segs.push([pts[0], pts[1]]);
                segs.push([pts[2], pts[3]]);
            }
        }
    }
    segs
}

/// RK4 trajectory from (x, y), stopping when it leaves 3x the window or becomes non-finite.
pub fn trajectory(r: &Rhs, x0: f64, y0: f64, dt: f64, t_max: f64, xr: (f64, f64), yr: (f64, f64)) -> Vec<(f64, f64)> {
    let mut pts = vec![(x0, y0)];
    let (mut x, mut y) = (x0, y0);
    let n = ((t_max / dt.abs()).ceil() as usize).min(20_000);
    let (wx, wy) = (xr.1 - xr.0, yr.1 - yr.0);
    for _ in 0..n {
        let Some(k1) = r.f(x, y) else { break };
        let Some(k2) = r.f(x + 0.5 * dt * k1.0, y + 0.5 * dt * k1.1) else { break };
        let Some(k3) = r.f(x + 0.5 * dt * k2.0, y + 0.5 * dt * k2.1) else { break };
        let Some(k4) = r.f(x + dt * k3.0, y + dt * k3.1) else { break };
        x += dt / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        y += dt / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        if !(x.is_finite() && y.is_finite()) || x < xr.0 - wx || x > xr.1 + wx || y < yr.0 - wy || y > yr.1 + wy {
            break;
        }
        pts.push((x, y));
    }
    pts
}

pub fn compute(w: &Field2d, st: &mut State) -> Option<Computed> {
    if st.parsed.is_none() {
        st.parsed = Some((expr::parse(&w.dx), expr::parse(&w.dy)));
    }
    let (Ok(dx), Ok(dy)) = st.parsed.clone().unwrap() else { return None };
    let mut scope: BTreeMap<String, f64> = BTreeMap::new();
    scope.insert("pi".into(), std::f64::consts::PI);
    for c in &w.consts {
        scope.insert(c.name.clone(), c.value);
    }
    for p in &w.params {
        scope.insert(p.name.clone(), st.params.get(&p.name).copied().unwrap_or(p.value));
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    use std::hash::{Hash, Hasher};
    for (k, v) in &scope {
        k.hash(&mut h);
        v.to_bits().hash(&mut h);
    }
    for (a, b) in &st.starts {
        a.to_bits().hash(&mut h);
        b.to_bits().hash(&mut h);
    }
    let key = h.finish();
    if key == st.cache_key && st.cache.is_some() {
        return st.cache.clone();
    }
    let r = Rhs { dx: &dx, dy: &dy, xn: &w.x.name, yn: &w.y.name, scope };
    let (xr, yr) = ((w.x.min, w.x.max), (w.y.min, w.y.max));
    let mut c = Computed::default();
    if w.vector_field || w.plane == Plane::TraceDet {
        for i in 0..17 {
            for j in 0..13 {
                let x = xr.0 + (xr.1 - xr.0) * (i as f64 + 0.5) / 17.0;
                let y = yr.0 + (yr.1 - yr.0) * (j as f64 + 0.5) / 13.0;
                if let Some(v) = r.f(x, y) {
                    c.arrows.push(((x, y), v));
                }
            }
        }
    }
    if w.nullclines {
        c.x_null = contour(&|x, y| r.f(x, y).map(|v| v.0), xr, yr, 80);
        c.y_null = contour(&|x, y| r.f(x, y).map(|v| v.1), xr, yr, 80);
    }
    if w.fixed_points || w.plane == Plane::TraceDet {
        c.fixed = fixed_points(&r, xr, yr);
    }
    for (x0, y0) in &st.starts {
        c.trajectories.push(trajectory(&r, *x0, *y0, w.integrate.dt, w.integrate.t_max, xr, yr));
        if w.integrate.backward {
            c.trajectories.push(trajectory(&r, *x0, *y0, -w.integrate.dt, w.integrate.t_max, xr, yr));
        }
    }
    st.cache_key = key;
    st.cache = Some(c.clone());
    Some(c)
}

fn arrow(p: &Painter, a: egui::Pos2, dir: egui::Vec2, len: f32, col: Color32) {
    let d = if dir.length() > 0.0 { dir.normalized() } else { return };
    let b = a + d * len;
    p.line_segment([a - d * len * 0.5, b - d * len * 0.5], Stroke::new(1.2, col));
    let n = vec2(-d.y, d.x);
    let tip = b - d * len * 0.5;
    p.add(egui::Shape::convex_polygon(vec![tip, tip - d * 4.0 + n * 2.2, tip - d * 4.0 - n * 2.2], col, Stroke::NONE));
}

fn paint_plane(p: &Painter, rect: Rect, w: &Field2d, c: &Computed, region: Option<([f64; 2], [f64; 2])>, b: &theme::Bench) -> egui::emath::RectTransform {
    p.rect_filled(rect, theme::R_MD, b.plot_bg);
    let k = theme::plot_text(p.ctx());
    let pr = rect.shrink2(vec2(24.0 * k, 18.0 * k));
    let from = Rect::from_min_max(pos2(w.x.min as f32, w.y.max as f32), pos2(w.x.max as f32, w.y.min as f32));
    let xf = egui::emath::RectTransform::from_to(from, pr);
    let sp = |x: f64, y: f64| xf.transform_pos(pos2(x as f32, y as f32));
    p.rect_stroke(pr, 0.0, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    if w.x.min < 0.0 && w.x.max > 0.0 {
        p.line_segment([sp(0.0, w.y.min), sp(0.0, w.y.max)], Stroke::new(1.0, b.plot_grid));
    }
    if w.y.min < 0.0 && w.y.max > 0.0 {
        p.line_segment([sp(w.x.min, 0.0), sp(w.x.max, 0.0)], Stroke::new(1.0, b.plot_grid));
    }
    let clip = p.with_clip_rect(pr);
    for ((x, y), (u, v)) in &c.arrows {
        let d = vec2(*u as f32 * pr.width() / (w.x.max - w.x.min) as f32, -(*v as f32) * pr.height() / (w.y.max - w.y.min) as f32);
        arrow(&clip, sp(*x, *y), d, 11.0, theme::alpha(b.axis_text, 150));
    }
    for s in &c.x_null {
        clip.line_segment([sp(s[0].0, s[0].1), sp(s[1].0, s[1].1)], Stroke::new(2.0, crate::colors::ORANGE));
    }
    for s in &c.y_null {
        clip.line_segment([sp(s[0].0, s[0].1), sp(s[1].0, s[1].1)], Stroke::new(2.0, crate::colors::SKY_BLUE));
    }
    if let Some((rx, ry)) = region {
        let r = Rect::from_two_pos(sp(rx[0], ry[0]), sp(rx[1], ry[1]));
        clip.rect_stroke(r, 2.0, Stroke::new(1.5, b.highlight), egui::StrokeKind::Middle);
    }
    for (k, t) in c.trajectories.iter().enumerate() {
        let pts: Vec<egui::Pos2> = t.iter().map(|(x, y)| sp(*x, *y)).collect();
        let col = super::plot::PALETTE[(2 + k) % super::plot::PALETTE.len()];
        if pts.len() >= 2 {
            clip.add(egui::Shape::line(pts.clone(), Stroke::new(2.0, col)));
        }
        if let Some(q) = pts.first() {
            clip.circle_filled(*q, 3.5, col);
        }
    }
    for f in &c.fixed {
        let q = sp(f.x, f.y);
        use bionet_analysis::FixedPointKind as K;
        match f.kind {
            K::Saddle => {
                clip.rect_filled(Rect::from_center_size(q, vec2(9.0, 9.0)), 1.0, b.card_title);
            }
            K::StableNode | K::StableSpiral | K::StableStar | K::StableDegenerateNode => {
                clip.circle_filled(q, 5.0, b.card_title);
            }
            _ => {
                clip.circle_stroke(q, 5.0, Stroke::new(2.0, b.card_title));
            }
        }
    }
    let font = egui::FontId::proportional(11.0 * k);
    p.text(pos2(pr.right(), pr.bottom() + 2.0), egui::Align2::RIGHT_TOP, &w.x.label, font.clone(), b.axis_text);
    p.text(pos2(pr.left(), pr.top() - 2.0), egui::Align2::LEFT_BOTTOM, &w.y.label, font, b.axis_text);
    xf
}

fn paint_trace_det(p: &Painter, rect: Rect, tau: f64, delta: f64, b: &theme::Bench) -> egui::emath::RectTransform {
    p.rect_filled(rect, theme::R_MD, b.plot_bg);
    let k = theme::plot_text(p.ctx());
    let pr = rect.shrink2(vec2(24.0 * k, 18.0 * k));
    let from = Rect::from_min_max(pos2(-4.0, 4.0), pos2(4.0, -2.0));
    let xf = egui::emath::RectTransform::from_to(from, pr);
    let sp = |x: f64, y: f64| xf.transform_pos(pos2(x as f32, y as f32));
    let clip = p.with_clip_rect(pr);
    clip.line_segment([sp(-4.0, 0.0), sp(4.0, 0.0)], Stroke::new(1.0, b.plot_grid));
    clip.line_segment([sp(0.0, -2.0), sp(0.0, 4.0)], Stroke::new(1.0, b.plot_grid));
    let parab: Vec<egui::Pos2> = (0..=80).map(|i| {
        let t = -4.0 + 8.0 * i as f64 / 80.0;
        sp(t, t * t / 4.0)
    }).collect();
    clip.add(egui::Shape::line(parab, Stroke::new(1.5, b.highlight)));
    let font = egui::FontId::proportional(11.0 * k);
    for (x, y, s) in [(-2.6, 3.4, "stable spiral"), (2.6, 3.4, "unstable spiral"), (-3.2, 1.0, "stable node"), (3.2, 1.0, "unstable node"), (0.0, -1.3, "saddle")] {
        clip.text(sp(x, y), egui::Align2::CENTER_CENTER, s, font.clone(), b.axis_text);
    }
    clip.circle_filled(sp(tau, delta), 6.0, crate::colors::ORANGE);
    p.rect_stroke(pr, 0.0, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    p.text(pos2(pr.right(), pr.bottom() + 2.0), egui::Align2::RIGHT_TOP, "\u{03C4} (trace)", font.clone(), b.axis_text);
    p.text(pos2(pr.left(), pr.top() - 2.0), egui::Align2::LEFT_BOTTOM, "\u{0394} (determinant)", font, b.axis_text);
    xf
}

pub fn ui(ui: &mut Ui, st: &mut State, w: &Field2d, _cx: &WidgetCtx) -> Vec<WidgetOut> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    let b = theme::bench(ui.ctx());
    for s in &w.params {
        let mut v = st.params.get(&s.name).copied().unwrap_or(s.value);
        if slider(ui, s, &mut v) {
            st.params.insert(s.name.clone(), v);
        }
    }
    let Some(c) = compute(w, st) else {
        crate::widgets::callout(ui, crate::widgets::Status::Warning, "This field has an equation BioNet cannot read.");
        return out;
    };
    let width = ui.available_width().max(200.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, FIELD_H), Sense::click_and_drag());
    let p = ui.painter_at(rect);
    let plane_rect = if w.plane == Plane::TraceDet { Rect::from_min_max(pos2(rect.center().x + 4.0, rect.top()), rect.max) } else { rect };
    let xf = paint_plane(&p, plane_rect, w, &c, st.region, &b);
    if w.plane == Plane::TraceDet {
        let g = |n: &str| st.params.get(n).copied().unwrap_or(0.0);
        let (a, bb, cc, d) = (g("a"), g("b"), g("c"), g("d"));
        let left = Rect::from_min_max(rect.min, pos2(rect.center().x - 4.0, rect.bottom()));
        let txf = paint_trace_det(&p, left, a + d, a * d - bb * cc, &b);
        if (resp.dragged() || resp.clicked()) && resp.interact_pointer_pos().is_some_and(|q| left.contains(q)) {
            let q = txf.inverse().transform_pos(resp.interact_pointer_pos().unwrap());
            let (tau, delta) = (q.x as f64, q.y as f64);
            let (na, nd) = (tau / 2.0, tau / 2.0);
            st.params.insert("a".into(), na);
            st.params.insert("d".into(), nd);
            if bb.abs() > 1e-9 {
                st.params.insert("c".into(), (na * nd - delta) / bb);
            }
        }
    }
    if resp.clicked() && w.draggable_starts {
        if let Some(q) = resp.interact_pointer_pos().filter(|q| plane_rect.contains(*q)) {
            let m = xf.inverse().transform_pos(q);
            if st.starts.len() >= 8 {
                st.starts.remove(0);
            }
            st.starts.push((m.x as f64, m.y as f64));
        }
    }
    if let (Some((rx, ry)), true) = (st.region, w.region.as_ref().is_some_and(|r| r.draggable)) {
        if resp.dragged() {
            if let Some(q) = resp.interact_pointer_pos().filter(|q| plane_rect.contains(*q)) {
                let m = xf.inverse().transform_pos(q);
                let (cx, cy) = ((rx[0] + rx[1]) / 2.0, (ry[0] + ry[1]) / 2.0);
                let (dx, dy) = (m.x as f64 - cx, m.y as f64 - cy);
                st.region = Some(([rx[0] + dx, rx[1] + dx], [ry[0] + dy, ry[1] + dy]));
            }
        }
    }
    for f in &c.fixed {
        ui.label(theme::muted(format!("Fixed point at ({:.3}, {:.3}): {}", f.x, f.y, f.readout()), &t));
    }
    ui.horizontal_wrapped(|ui| {
        if w.nullclines {
            crate::widgets::chip(ui, None, &format!("{} nullcline", w.x.name), crate::colors::ORANGE, t.bg_sunken);
            crate::widgets::chip(ui, None, &format!("{} nullcline", w.y.name), crate::colors::SKY_BLUE, t.bg_sunken);
        }
        if w.draggable_starts {
            ui.label(theme::muted("Click the plane to start a new trajectory.", &t));
        }
        if !st.starts.is_empty() && crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, None, "Clear", true).clicked() {
            st.starts.clear();
        }
    });
    let sc: BTreeMap<String, f64> = st.params.clone();
    for q in &w.questions {
        let qs = st.questions.entry(q.id.clone()).or_default();
        if let Some(ok) = question_ui(ui, q, qs, &sc) {
            out.push(WidgetOut::Answered { widget: w.id.clone(), correct: ok });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rhs<'a>(dx: &'a Expr, dy: &'a Expr) -> Rhs<'a> {
        Rhs { dx, dy, xn: "x", yn: "y", scope: BTreeMap::new() }
    }

    #[test]
    fn centre_and_spiral() {
        let (dx, dy) = (expr::parse("y").unwrap(), expr::parse("-x").unwrap());
        let f = fixed_points(&rhs(&dx, &dy), (-2.0, 2.0), (-2.0, 2.0));
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].kind, bionet_analysis::FixedPointKind::Center);
        let (dx, dy) = (expr::parse("-0.2*x + y").unwrap(), expr::parse("-x - 0.2*y").unwrap());
        let f = fixed_points(&rhs(&dx, &dy), (-2.0, 2.0), (-2.0, 2.0));
        assert_eq!(f[0].kind, bionet_analysis::FixedPointKind::StableSpiral);
        assert!((f[0].tau + 0.4).abs() < 1e-6 && (f[0].delta - 1.04).abs() < 1e-6);
        assert!(f[0].readout().starts_with("stable spiral"));
    }

    #[test]
    fn fhn_fixed_point_and_nullclines() {
        // FitzHugh-Nagumo as in the book (a = 0.7, b = 0.8, c = 3, I = -0.4): unstable spiral
        let dx = expr::parse("3*(x - x^3/3 + y + I)").unwrap();
        let dy = expr::parse("-(x + 0.8*y - 0.7)/3").unwrap();
        let mut r = rhs(&dx, &dy);
        r.scope.insert("I".into(), -0.4);
        let f = fixed_points(&r, (-2.5, 2.5), (-1.5, 1.5));
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].kind, bionet_analysis::FixedPointKind::UnstableSpiral);
        assert!((f[0].tau - 0.268).abs() < 0.01 && (f[0].delta - 0.857).abs() < 0.01, "{:?}", f[0]);
        let segs = contour(&|x, y| r.f(x, y).map(|v| v.0), (-2.5, 2.5), (-1.5, 1.5), 60);
        assert!(segs.len() > 20);
        for s in segs {
            let (x, y) = s[0];
            assert!((y - (x * x * x / 3.0 - x + 0.4)).abs() < 0.05, "({x}, {y})");
        }
        let traj = trajectory(&r, 1.0, 0.0, 0.01, 50.0, (-2.5, 2.5), (-1.5, 1.5));
        let amp = traj[traj.len() / 2..].iter().map(|p| p.0).fold(f64::MIN, f64::max) - traj[traj.len() / 2..].iter().map(|p| p.0).fold(f64::MAX, f64::min);
        assert!(amp > 2.0, "limit cycle amplitude {amp}");
    }
}
