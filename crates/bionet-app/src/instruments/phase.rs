//! Equation-based instruments: phase plane (nullclines, vector field, fixed points with the Jacobian readout,
//! trajectories with event resets), gating curves and the bifurcation scan. Pure; built on `bionet_analysis`.
use super::data::PopModel;
use super::figure::*;
use bionet_analysis::{classify, eval, eval_cond, hopf_crossings, rk4_step, BifPoint, FixedPoint, FixedPointKind, FnScope, OdeModel, Plane};
use bionet_core::ir::{Effect, Trigger};

/// Phase-plane options (from the `phase` instrument).
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseOpts {
    pub x: String,
    pub y: String,
    pub nullclines: bool,
    pub vector_field: bool,
    pub fixed_points: bool,
    pub x_range: Option<(f64, f64)>,
    pub y_range: Option<(f64, f64)>,
    pub seeds: Vec<[f64; 2]>,
    pub hybrid: bool,
    /// Simulated time of each trajectory (model time units).
    pub t_max: f64,
}

impl PhaseOpts {
    pub fn new(x: &str, y: &str) -> Self {
        PhaseOpts { x: x.into(), y: y.into(), nullclines: true, vector_field: true, fixed_points: true, x_range: None, y_range: None, seeds: Vec::new(), hybrid: true, t_max: 300.0 }
    }
}

/// One trajectory: continuous pieces (split at event resets) and the reset jumps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path2 {
    pub pieces: Vec<Vec<[f64; 2]>>,
    pub jumps: Vec<[[f64; 2]; 2]>,
}

impl Path2 {
    pub fn all_points(&self) -> impl Iterator<Item = &[f64; 2]> {
        self.pieces.iter().flatten()
    }
}

fn integration_dt(ir: &bionet_core::ir::ComponentIr) -> f64 {
    let m = if ir.max_dt_ms.is_finite() && ir.max_dt_ms > 0.0 { ir.max_dt_ms } else { 0.05 };
    m.min(0.05)
}

/// Apply the `when` rules of the component once (after a step), sequentially as codegen does. Returns true if any
/// rule fired with an effect on a state.
pub fn apply_events(pm: &PopModel, m: &OdeModel, t: f64, dt: f64, x: &mut [f64]) -> bool {
    let states = m.states().to_vec();
    let ports: Vec<String> = pm.component.ports.iter().map(|p| p.name.clone()).collect();
    let mut fired = false;
    for rule in &pm.component.events {
        let Trigger::When(cond) = &rule.trigger else { continue };
        let snapshot = x.to_vec();
        let scope = FnScope(|n: &str| lookup(n, &states, &snapshot, m, &ports, t, dt));
        if !eval_cond(cond, &scope).unwrap_or(false) {
            continue;
        }
        for e in &rule.effects {
            let (state, value, add) = match e {
                Effect::Assign { state, value } => (state, value, false),
                Effect::AddTo { state, value } => (state, value, true),
                _ => continue,
            };
            let Some(i) = states.iter().position(|s| s == state) else { continue };
            let cur = x.to_vec();
            let scope = FnScope(|n: &str| lookup(n, &states, &cur, m, &ports, t, dt));
            if let Ok(v) = eval(value, &scope) {
                let nv = if add { x[i] + v } else { v };
                if nv != x[i] {
                    fired = true;
                }
                x[i] = nv;
            }
        }
    }
    fired
}

fn lookup(n: &str, states: &[String], x: &[f64], m: &OdeModel, ports: &[String], t: f64, dt: f64) -> Option<f64> {
    match n {
        "t" => return Some(t),
        "dt" => return Some(dt),
        "idx" => return Some(0.0),
        "pop_size" => return Some(1.0),
        _ => {}
    }
    if let Some(i) = states.iter().position(|s| s == n) {
        return x.get(i).copied();
    }
    if let Some(v) = m.param(n) {
        return Some(v);
    }
    ports.iter().any(|p| p == n).then_some(0.0)
}

/// RK4 trajectory of states (ix, iy) from `x0` (full state vector) over `t_max`, with event resets when `hybrid`.
pub fn trajectory(pm: &PopModel, m: &OdeModel, x0: Vec<f64>, ix: usize, iy: usize, t_max: f64, hybrid: bool) -> Path2 {
    let dt = integration_dt(&pm.component);
    let steps = ((t_max / dt).ceil() as usize).min(40_000);
    let every = (steps / 3000).max(1);
    let mut x = x0;
    let mut out = Path2::default();
    let mut cur = vec![[x[ix], x[iy]]];
    for k in 0..steps {
        let t = k as f64 * dt;
        let Ok(nx) = rk4_step(m, t, &x, dt) else { break };
        if nx.iter().any(|v| !v.is_finite()) || nx[ix].abs() > 1e9 || nx[iy].abs() > 1e9 {
            break;
        }
        x = nx;
        let before = [x[ix], x[iy]];
        let jumped = hybrid && apply_events(pm, m, t + dt, dt, &mut x) && (x[ix] != before[0] || x[iy] != before[1]);
        if jumped {
            cur.push(before);
            out.pieces.push(std::mem::take(&mut cur));
            out.jumps.push([before, [x[ix], x[iy]]]);
            cur.push([x[ix], x[iy]]);
        } else if (k + 1) % every == 0 || k + 1 == steps {
            cur.push([x[ix], x[iy]]);
        }
    }
    if cur.len() > 1 {
        out.pieces.push(cur);
    }
    out
}

/// Newton projection of a point onto the zero set of `g` (component 0 = dx/dt, 1 = dy/dt).
pub fn refine_on_nullcline(plane: &Plane, comp: usize, p: (f64, f64)) -> (f64, f64) {
    let (mut x, mut y) = p;
    for _ in 0..12 {
        let Ok(f) = plane.f(x, y) else { break };
        let g = if comp == 0 { f.0 } else { f.1 };
        let Ok(j) = plane.jacobian(x, y) else { break };
        let (gx, gy) = (j[comp][0], j[comp][1]);
        let n2 = gx * gx + gy * gy;
        if !(n2 > 0.0 && n2.is_finite()) || g == 0.0 {
            break;
        }
        let (nx, ny) = (x - g * gx / n2, y - g * gy / n2);
        if !(nx.is_finite() && ny.is_finite()) {
            break;
        }
        let done = (nx - x).abs() <= 1e-15 * (1.0 + x.abs()) && (ny - y).abs() <= 1e-15 * (1.0 + y.abs());
        x = nx;
        y = ny;
        if done {
            break;
        }
    }
    (x, y)
}

/// Newton from a 12 x 12 seed grid over the box; unlike `Plane::fixed_points` roots outside the box are kept
/// (a degenerate start box must not hide a saddle), deduplicated and sorted by x.
pub fn find_fixed_points(plane: &Plane, xr: (f64, f64), yr: (f64, f64)) -> Vec<FixedPoint> {
    let n = 12;
    let (wx, wy) = ((xr.1 - xr.0).abs(), (yr.1 - yr.0).abs());
    let mut roots: Vec<(f64, f64)> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let x0 = xr.0 + (xr.1 - xr.0) * i as f64 / (n - 1) as f64;
            let y0 = yr.0 + (yr.1 - yr.0) * j as f64 / (n - 1) as f64;
            let Some((x, y)) = plane.newton(x0, y0) else { continue };
            if x.abs() > 1e6 || y.abs() > 1e6 || (x - x0).abs() > 100.0 * wx.max(1.0) || (y - y0).abs() > 100.0 * wy.max(1.0) {
                continue;
            }
            if !roots.iter().any(|&(a, b)| (a - x).abs() <= 1e-7 * (1.0 + wx) && (b - y).abs() <= 1e-7 * (1.0 + wy)) {
                roots.push((x, y));
            }
        }
    }
    roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    roots.into_iter().filter_map(|(x, y)| plane.fixed_point_at(x, y).ok()).collect()
}

fn pad_range((lo, hi): (f64, f64), frac: f64, min_half: f64) -> (f64, f64) {
    let (lo, hi) = if lo.is_finite() && hi.is_finite() { (lo, hi) } else { (-1.0, 1.0) };
    let c = 0.5 * (lo + hi);
    let half = (0.5 * (hi - lo) * (1.0 + 2.0 * frac)).max(min_half);
    (c - half, c + half)
}

/// What the paths near a fixed point do, in plain words (the kind name follows in brackets).
pub fn plain_kind(k: FixedPointKind) -> &'static str {
    match k {
        FixedPointKind::Saddle => "paths come in one way and leave the other",
        FixedPointKind::StableSpiral => "paths spiral into it",
        FixedPointKind::UnstableSpiral => "paths spiral away from it",
        FixedPointKind::Center => "paths circle around it",
        FixedPointKind::NonIsolated => "a whole line of resting points",
        k if k.is_stable() => "paths settle here",
        _ => "paths move away from it",
    }
}

/// "i_e (pA)", or the bare name for a dimensionless ("1") or missing unit.
pub fn unit_label(name: &str, unit: &str) -> String {
    if unit.is_empty() || unit == "1" {
        name.to_string()
    } else {
        format!("{name} ({unit})")
    }
}

/// Computed phase plane, kept for tests and readouts.
#[derive(Clone, Debug, Default)]
pub struct PhaseResult {
    pub figure: Figure,
    pub fixed_points: Vec<FixedPoint>,
    pub trajectories: Vec<Path2>,
    pub x_null: Vec<Vec<(f64, f64)>>,
    pub y_null: Vec<Vec<(f64, f64)>>,
}

pub fn phase_plane(pm: &PopModel, o: &PhaseOpts, title: &str) -> Result<PhaseResult, String> {
    let m = pm.ode();
    let ix = m.state_index(&o.x).ok_or_else(|| format!("{} has no state {}", pm.component.id, o.x))?;
    let iy = m.state_index(&o.y).ok_or_else(|| format!("{} has no state {}", pm.component.id, o.y))?;
    if ix == iy {
        return Err("Choose two different states for the axes.".into());
    }
    let x0 = m.initial_state().map_err(|e| e.to_string())?;
    let mut fig = Figure::new(title, o.x.clone(), o.y.clone());
    let unit = |i: usize| pm.component.states.get(i).map(|s| s.unit_label.clone()).filter(|u| !u.is_empty() && u != "1");
    if let Some(u) = unit(ix) {
        fig.x_label = format!("{} ({u})", o.x);
    }
    if let Some(u) = unit(iy) {
        fig.y_label = format!("{} ({u})", o.y);
    }
    // trajectories: from the initial state, then from every seed
    let mut starts = vec![x0.clone()];
    for s in &o.seeds {
        let mut v = x0.clone();
        v[ix] = s[0];
        v[iy] = s[1];
        starts.push(v);
    }
    let trajs: Vec<Path2> = starts.into_iter().map(|s| trajectory(pm, &m, s, ix, iy, o.t_max, o.hybrid)).collect();
    // view box
    let (mut xr, mut yr) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));
    for p in trajs.iter().flat_map(|t| t.all_points()) {
        xr = (xr.0.min(p[0]), xr.1.max(p[0]));
        yr = (yr.0.min(p[1]), yr.1.max(p[1]));
    }
    let auto = o.x_range.is_none() || o.y_range.is_none();
    let plane = Plane::new(m.clone(), &o.x, &o.y).map_err(|e| e.to_string())?.with_base(x0.clone());
    let mut fps = Vec::new();
    if o.fixed_points || auto {
        let scale = |r: (f64, f64)| (0.5 * r.0.abs().max(r.1.abs())).max(1.0);
        let pre_x = o.x_range.unwrap_or_else(|| pad_range(xr, 0.5, scale(xr)));
        let pre_y = o.y_range.unwrap_or_else(|| pad_range(yr, 0.5, scale(yr)));
        fps = find_fixed_points(&plane, pre_x, pre_y);
        for f in &fps {
            xr = (xr.0.min(f.x), xr.1.max(f.x));
            yr = (yr.0.min(f.y), yr.1.max(f.y));
        }
    }
    let xr = o.x_range.unwrap_or_else(|| pad_range(xr, 0.25, 0.5));
    let yr = o.y_range.unwrap_or_else(|| pad_range(yr, 0.25, 0.5));
    if o.x_range.is_some() || o.y_range.is_some() {
        fps.retain(|f| f.x >= xr.0 && f.x <= xr.1 && f.y >= yr.0 && f.y <= yr.1);
    }
    fig.x_range = Some(xr);
    fig.y_range = Some(yr);
    // vector field
    if o.vector_field {
        if let Ok(field) = plane.vector_field(xr, yr, 21, 15) {
            let mags: Vec<f64> = field.iter().map(|s| ((s.dx / (xr.1 - xr.0)).powi(2) + (s.dy / (yr.1 - yr.0)).powi(2)).sqrt()).collect();
            let max = mags.iter().cloned().filter(|v| v.is_finite()).fold(0.0, f64::max);
            for (s, mg) in field.iter().zip(mags) {
                if !(s.dx.is_finite() && s.dy.is_finite()) || mg == 0.0 {
                    continue;
                }
                let strength = if max > 0.0 { ((1.0 + 9.0 * mg / max).log10()).clamp(0.36, 1.0) as f32 } else { 0.5 };
                fig.arrows.push(Arrow { at: [s.x, s.y], dir: [s.dx, s.dy], strength });
            }
        }
    }
    // nullclines, refined onto the exact zero set
    let (mut xn, mut yn) = (Vec::new(), Vec::new());
    if o.nullclines {
        if let Ok(nc) = plane.nullclines(xr, yr, 121, 121) {
            let refine = |lines: &Vec<Vec<(f64, f64)>>, c: usize| -> Vec<Vec<(f64, f64)>> {
                lines.iter().map(|l| l.iter().map(|p| refine_on_nullcline(&plane, c, *p)).collect()).collect()
            };
            xn = refine(&nc.x_null, 0);
            yn = refine(&nc.y_null, 1);
            for (k, l) in xn.iter().enumerate() {
                let s = LineSeries::new(format!("{} stops changing (d{}/dt = 0)", o.x, o.x), l.iter().map(|p| [p.0, p.1]).collect(), SeriesColor::XNull, LineStyle::Solid).width(1.8);
                fig.lines.push(if k == 0 { s } else { s.quiet() });
            }
            for (k, l) in yn.iter().enumerate() {
                let s = LineSeries::new(format!("{} stops changing (d{}/dt = 0)", o.y, o.y), l.iter().map(|p| [p.0, p.1]).collect(), SeriesColor::YNull, LineStyle::Dashed).width(1.8);
                fig.lines.push(if k == 0 { s } else { s.quiet() });
            }
        }
    }
    // trajectories
    for (k, t) in trajs.iter().enumerate() {
        let label = if k == 0 { "path (trajectory)".to_string() } else { format!("path from click {k}") };
        for (j, piece) in t.pieces.iter().enumerate() {
            let s = LineSeries::new(label.clone(), piece.clone(), SeriesColor::Palette(2 + k), if k < 2 { LineStyle::Solid } else { palette_style(2 + k) }).width(2.0);
            fig.lines.push(if j == 0 { s } else { s.quiet() });
        }
        for jmp in &t.jumps {
            fig.lines.push(LineSeries::new("reset (jump after a spike)", jmp.to_vec(), SeriesColor::Guide, LineStyle::Dotted).width(1.0));
        }
        if let Some(p) = t.pieces.first().and_then(|p| p.first()) {
            fig.markers.push(Marker { at: *p, shape: MarkerShape::Cross, color: SeriesColor::Palette(2 + k), label: String::new() });
        }
    }
    if o.fixed_points {
        for f in &fps {
            let shape = match f.kind {
                FixedPointKind::Saddle => MarkerShape::Square,
                k if k.is_stable() => MarkerShape::Filled,
                _ => MarkerShape::Hollow,
            };
            fig.markers.push(Marker { at: [f.x, f.y], shape, color: SeriesColor::Reference, label: f.kind.to_string() });
            fig.readout.push(format!("fixed point ({:.3}, {:.3}): {} ({})", f.x, f.y, plain_kind(f.kind), f.kind));
            fig.readout.push(format!("    math: trace {:.3}, determinant {:.3}, eigenvalues {}", f.trace, f.det, eig_text(&f.eigenvalues)));
        }
        if fps.is_empty() {
            fig.readout.push("no fixed point in view".into());
        }
    }
    // a key for the marker shapes on screen (review D5)
    for (shape, text) in [
        (MarkerShape::Cross, "cross: where a path starts"),
        (MarkerShape::Filled, "filled dot: stable point (paths settle there)"),
        (MarkerShape::Hollow, "hollow dot: unstable point (paths leave it)"),
        (MarkerShape::Square, "square: saddle point (paths come in one way and leave the other)"),
    ] {
        if fig.markers.iter().any(|m| m.shape == shape) {
            fig.readout.push(text.to_string());
        }
    }
    Ok(PhaseResult { figure: fig, fixed_points: fps, trajectories: trajs, x_null: xn, y_null: yn })
}

pub fn eig_text(e: &[(f64, f64); 2]) -> String {
    let one = |(re, im): (f64, f64)| {
        if im.abs() < 1e-12 {
            format!("{re:.3}")
        } else {
            format!("{re:.3} {} {:.3}i", if im < 0.0 { "-" } else { "+" }, im.abs())
        }
    };
    format!("{}, {}", one(e[0]), one(e[1]))
}

/// Named curves (state, points).
pub type Curves = Vec<(String, Vec<[f64; 2]>)>;

/// Steady states s_inf(x) (or time constants) of every ODE state that is affine in itself, over the x state.
pub fn gating(pm: &PopModel, x: Option<&str>, x_range: Option<(f64, f64)>, tau: bool, title: &str) -> Result<(Figure, Curves), String> {
    let m = pm.ode();
    let states = pm.ode_states();
    let xs = x.map(|s| s.to_string()).or_else(|| states.first().cloned()).ok_or("this component has no differential equation to plot")?;
    let ix = m.state_index(&xs).ok_or_else(|| format!("no state {xs}"))?;
    let unit = pm.component.states.get(ix).map(|s| s.unit_label.clone()).unwrap_or_default();
    let xr = x_range.unwrap_or(if unit == "mV" { (-100.0, 50.0) } else { (-3.0, 3.0) });
    let base = m.initial_state().map_err(|e| e.to_string())?;
    let n = 301;
    let mut curves = Vec::new();
    for s in states.iter().filter(|s| **s != xs) {
        let Some(is) = m.state_index(s) else { continue };
        let mut pts = Vec::with_capacity(n);
        let mut affine = true;
        for k in 0..n {
            let xv = xr.0 + (xr.1 - xr.0) * k as f64 / (n - 1) as f64;
            let at = |sv: f64| -> Option<f64> {
                let mut p = base.clone();
                p[ix] = xv;
                p[is] = sv;
                m.rhs(0.0, &p).ok().map(|r| r[is])
            };
            let (Some(f0), Some(f1), Some(fh)) = (at(0.0), at(1.0), at(0.5)) else { continue };
            if (fh - 0.5 * (f0 + f1)).abs() > 1e-9 * (1.0 + f0.abs() + f1.abs()) {
                affine = false;
                break;
            }
            let d = f0 - f1;
            if d.abs() < 1e-300 {
                continue;
            }
            let y = if tau { 1.0 / d } else { f0 / d };
            if y.is_finite() {
                pts.push([xv, y]);
            }
        }
        if affine && !pts.is_empty() {
            curves.push((s.clone(), pts));
        }
    }
    if curves.is_empty() {
        return Err("No gating curves: this component has no gate-like variable that relaxes towards a steady value.".into());
    }
    let xl = if unit.is_empty() || unit == "1" { xs.clone() } else { format!("{xs} ({unit})") };
    let mut fig = Figure::new(title, xl, if tau { "time constant (ms)" } else { "fraction open (0 to 1)" });
    for (k, (s, pts)) in curves.iter().enumerate() {
        fig.lines.push(LineSeries::palette(if tau { format!("{s}: time to settle (tau)") } else { format!("{s} open (steady)") }, pts.clone(), k).width(2.0));
    }
    let rest = base[ix];
    if rest >= xr.0 && rest <= xr.1 {
        fig.ref_lines.push(RefLine { vertical: true, at: rest, label: "start".into() });
        for (s, pts) in &curves {
            if let Some(p) = pts.iter().min_by(|a, b| (a[0] - rest).abs().total_cmp(&(b[0] - rest).abs())) {
                let usfx = if unit.is_empty() || unit == "1" { String::new() } else { format!(" {unit}") };
                let at = super::compute::trim_num(p[0]);
                fig.readout.push(if tau { format!("{s}: settles in {} ms at {xs} = {at}{usfx}", super::compute::sig3(p[1])) } else { format!("{s}: {:.2} open at {xs} = {at}{usfx}", p[1]) });
            }
        }
    }
    if !tau {
        fig.y_range = Some((-0.02, 1.02));
    }
    Ok((fig, curves))
}

/// Value of one steady state at x (for tests and readouts).
pub fn steady_state_at(pm: &PopModel, x: &str, s: &str, xv: f64) -> Option<f64> {
    let m = pm.ode();
    let (ix, is) = (m.state_index(x)?, m.state_index(s)?);
    let mut p = m.initial_state().ok()?;
    p[ix] = xv;
    let f = |sv: f64| {
        let mut q = p.clone();
        q[is] = sv;
        m.rhs(0.0, &q).ok().map(|r| r[is])
    };
    let (f0, f1) = (f(0.0)?, f(1.0)?);
    Some(f0 / (f0 - f1))
}

/// Result of the IR bifurcation scan.
#[derive(Clone, Debug, Default)]
pub struct BifResult {
    pub figure: Figure,
    pub hopf: Vec<f64>,
}

/// The scanned parameter: `param` if given, else `I`, `i_e`, then the first live parameter.
pub fn default_bif_param(pm: &PopModel) -> Option<String> {
    let ps = &pm.component.params;
    ["I", "i_e"].iter().find(|n| ps.iter().any(|p| p.name == **n)).map(|s| s.to_string()).or_else(|| ps.iter().find(|p| p.live).map(|p| p.name.clone()))
}

pub fn bifurcation_scan(pm: &PopModel, param: &str, values: &[f64], x: &str, y: &str, title: &str) -> Result<BifResult, String> {
    let m = pm.ode();
    // plane range from a phase plane at the current parameter value
    let base = phase_plane(pm, &PhaseOpts { nullclines: false, vector_field: false, ..PhaseOpts::new(x, y) }, "")?;
    let (xr, yr) = (base.figure.x_range.unwrap_or((-3.0, 3.0)), base.figure.y_range.unwrap_or((-3.0, 3.0)));
    let (xr, yr) = (pad_range(xr, 0.5, 1.0), pad_range(yr, 0.5, 1.0));
    // own Newton scan (keeps roots outside the start box, unlike `scan_fixed_points`)
    let mut scan = Vec::with_capacity(values.len());
    for &v in values {
        let mut mm = m.clone();
        mm.set_param(param, v).map_err(|e| e.to_string())?;
        let base = mm.initial_state().map_err(|e| e.to_string())?;
        let plane = Plane::new(mm, x, y).map_err(|e| e.to_string())?.with_base(base);
        scan.push(BifPoint { value: v, fixed_points: find_fixed_points(&plane, xr, yr), amplitude: None });
    }
    let hopf = hopf_crossings(&scan);
    let punit = pm.component.params.iter().find(|q| q.name == param).map(|q| q.unit_label.clone()).unwrap_or_default();
    let sunit = pm.component.states.iter().find(|s| s.name == x).map(|s| s.unit_label.clone()).unwrap_or_default();
    let mut fig = Figure::new(title, unit_label(param, &punit), unit_label(x, &sunit));
    // attractor envelope by simulation from the initial state
    let ix = m.state_index(x).ok_or("no x state")?;
    let dt = integration_dt(&pm.component).max(0.02);
    let (n0, n1) = ((100.0 / dt) as usize, (50.0 / dt) as usize);
    let (mut bx, mut lo, mut hi) = (Vec::new(), Vec::new(), Vec::new());
    for &v in values {
        let mut mm = m.clone();
        if mm.set_param(param, v).is_err() {
            continue;
        }
        let Ok(mut s) = mm.initial_state() else { continue };
        let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut ok = true;
        for k in 0..n0 + n1 {
            match rk4_step(&mm, k as f64 * dt, &s, dt) {
                Ok(nx) if nx.iter().all(|q| q.is_finite()) => s = nx,
                _ => {
                    ok = false;
                    break;
                }
            }
            if k >= n0 {
                a = a.min(s[ix]);
                b = b.max(s[ix]);
            }
        }
        if ok {
            bx.push(v);
            lo.push(a);
            hi.push(b);
        }
    }
    if !bx.is_empty() {
        fig.bands.push(Band { x: bx.clone(), lo: lo.clone(), hi: hi.clone(), color: SeriesColor::Palette(2) });
        fig.lines.push(LineSeries::new("swing range (highest and lowest value)", bx.iter().zip(&hi).map(|(a, b)| [*a, *b]).collect(), SeriesColor::Palette(2), LineStyle::Solid).width(1.2));
        fig.lines.push(LineSeries::new("min", bx.iter().zip(&lo).map(|(a, b)| [*a, *b]).collect(), SeriesColor::Palette(2), LineStyle::Solid).width(1.2).quiet());
    }
    // fixed-point branches: k-th fixed point (sorted by x) while the count stays the same
    let mut branches: Vec<Vec<(f64, f64, bool)>> = Vec::new();
    let mut prev = usize::MAX;
    let mut open: Vec<usize> = Vec::new();
    for p in &scan {
        let n = p.fixed_points.len();
        if n != prev {
            open = (0..n).map(|_| {
                branches.push(Vec::new());
                branches.len() - 1
            }).collect();
            prev = n;
        }
        for (k, f) in p.fixed_points.iter().enumerate() {
            branches[open[k]].push((p.value, f.x, classify(&f.jacobian).is_stable()));
        }
    }
    let (mut stable_shown, mut unstable_shown) = (false, false);
    for b in &branches {
        let mut i = 0;
        while i < b.len() {
            let st = b[i].2;
            let mut j = i;
            while j + 1 < b.len() && b[j + 1].2 == st {
                j += 1;
            }
            // include the neighbour so the runs touch
            let end = (j + 1).min(b.len() - 1);
            let pts: Vec<[f64; 2]> = b[i..=end].iter().map(|q| [q.0, q.1]).collect();
            let (label, style, shown) = if st { ("stable point (it rests here)", LineStyle::Solid, &mut stable_shown) } else { ("unstable point", LineStyle::Dashed, &mut unstable_shown) };
            let s = LineSeries::new(label, pts, SeriesColor::Reference, style).width(2.2);
            fig.lines.push(if *shown { s.quiet() } else { s });
            *shown = true;
            i = j + 1;
        }
    }
    let usfx = if punit.is_empty() || punit == "1" { String::new() } else { format!(" {punit}") };
    for h in &hopf {
        let hv = super::compute::trim_num(*h);
        fig.ref_lines.push(RefLine { vertical: true, at: *h, label: format!("Hopf \u{2248} {hv}") });
        fig.readout.push(format!("Hopf point (where rest and rhythm switch) at {param} \u{2248} {hv}{usfx}"));
    }
    if hopf.is_empty() {
        fig.readout.push("no Hopf point (no switch between rest and rhythm) in this range".into());
    }
    Ok(BifResult { figure: fig, hopf })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fhn(i: f64) -> PopModel {
        let c = crate::library::load_catalog().0;
        PopModel::new(c.get("book.fhn").unwrap().clone()).with("I", i)
    }

    #[test]
    fn fhn_cycle_and_nullclines() {
        let i = -0.4;
        let r = phase_plane(&fhn(i), &PhaseOpts::new("x1", "x2"), "FHN").unwrap();
        // the cycle: after the transient, x1 swings over more than 2 units
        let pts: Vec<[f64; 2]> = r.trajectories[0].all_points().copied().collect();
        let tail = &pts[pts.len() / 2..];
        let (lo, hi) = tail.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        assert!(hi - lo > 2.0, "amplitude {}", hi - lo);
        // nullclines exact at their sample points
        let (xr, yr) = (r.figure.x_range.unwrap(), r.figure.y_range.unwrap());
        let mut n = 0;
        for l in &r.x_null {
            for &(x1, x2) in l {
                if x1 > xr.0 && x1 < xr.1 && x2 > yr.0 && x2 < yr.1 {
                    let want = x1 * x1 * x1 / 3.0 - x1 - i;
                    assert!((x2 - want).abs() < 1e-9, "x-nullcline at x1 = {x1}: {x2} vs {want}");
                    n += 1;
                }
            }
        }
        assert!(n > 50, "only {n} x-nullcline points");
        let mut m = 0;
        for l in &r.y_null {
            for &(x1, x2) in l {
                assert!((x2 - (0.7 - x1) / 0.8).abs() < 1e-9);
                m += 1;
            }
        }
        assert!(m > 10);
        assert_eq!(r.fixed_points.len(), 1);
        assert!(r.figure.readout.iter().any(|l| l == "fixed point (0.907, -0.258): paths spiral away from it (unstable spiral)"), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l.contains("trace 0.268, determinant 0.857")), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l == "cross: where a path starts"), "{:?}", r.figure.readout);
        assert!(r.figure.readout.iter().any(|l| l == "hollow dot: unstable point (paths leave it)"), "{:?}", r.figure.readout);
        assert!(r.figure.lines.iter().any(|l| l.label == "x1 stops changing (dx1/dt = 0)"));
        let r0 = phase_plane(&fhn(0.0), &PhaseOpts::new("x1", "x2"), "FHN").unwrap();
        assert!(r0.figure.readout.iter().any(|l| l == "fixed point (1.199, -0.624): paths spiral into it (stable spiral)"), "{:?}", r0.figure.readout);
        assert!(!r.figure.arrows.is_empty());
    }

    #[test]
    fn vanderpol_origin() {
        let c = crate::library::load_catalog().0;
        let pm = PopModel::new(c.get("book.vanderpol").unwrap().clone());
        let st = pm.ode_states();
        let r = phase_plane(&pm, &PhaseOpts::new(&st[0], &st[1]), "vdP").unwrap();
        let f = r.fixed_points.iter().find(|f| f.x.abs() < 1e-9 && f.y.abs() < 1e-9).expect("origin");
        assert_eq!(f.kind, FixedPointKind::UnstableNode);
        assert!((f.eigenvalues[0].0 - 2.618).abs() < 5e-4 && (f.eigenvalues[1].0 - 0.382).abs() < 5e-4, "{:?}", f.eigenvalues);
    }

    #[test]
    fn fhn_hopf_scan() {
        let values: Vec<f64> = (0..41).map(|k| -1.6 + 1.8 * k as f64 / 40.0).collect();
        let r = bifurcation_scan(&fhn(0.0), "I", &values, "x1", "x2", "Hopf").unwrap();
        assert!(r.hopf.iter().any(|h| (h + 0.3465).abs() < 0.01), "{:?}", r.hopf);
        assert!(!r.figure.bands.is_empty());
        assert!(r.figure.readout.iter().any(|l| l.starts_with("Hopf point (where rest and rhythm switch) at I \u{2248} -0.3")), "{:?}", r.figure.readout);
        // inside the oscillating range the attractor is wide, at I = 0 it is a point
        let b = &r.figure.bands[0];
        let at = |v: f64| b.x.iter().position(|x| (x - v).abs() < 0.03).map(|i| b.hi[i] - b.lo[i]).unwrap();
        assert!(at(-0.8) > 2.0 && at(0.2) < 0.1, "{} {}", at(-0.8), at(0.2));
    }

    #[test]
    fn izhikevich_hybrid() {
        let c = crate::library::load_catalog().0;
        let pm = PopModel::new(c.get("book.izhikevich2007").unwrap().clone()).with("i_e", 70.0);
        let mut o = PhaseOpts::new("v", "u");
        o.t_max = 400.0;
        let r = phase_plane(&pm, &o, "izh").unwrap();
        assert!(!r.trajectories[0].jumps.is_empty(), "no reset");
        let j = r.trajectories[0].jumps[0];
        assert!(j[0][0] >= 35.0 && (j[1][0] + 50.0).abs() < 1e-9, "{j:?}");
        assert!(r.fixed_points.is_empty(), "{:?}", r.fixed_points);
        assert!(r.figure.lines.iter().any(|l| l.label == "reset (jump after a spike)" && l.legend), "the reset jump has a legend chip");
        let r0 = phase_plane(&PopModel::new(c.get("book.izhikevich2007").unwrap().clone()), &o, "izh").unwrap();
        let kinds: Vec<FixedPointKind> = r0.fixed_points.iter().map(|f| f.kind).collect();
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert!(kinds.contains(&FixedPointKind::Saddle) && kinds.iter().any(|k| k.is_stable()), "{kinds:?}");
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn hh_gating_at_rest() {
        let c = crate::library::load_catalog().0;
        let pm = PopModel::new(c.get("bionet.hh").unwrap().clone());
        for (s, want) in [("m", 0.0529), ("h", 0.596), ("n", 0.318)] {
            let v = steady_state_at(&pm, "v", s, -65.0).unwrap();
            assert!((v - want).abs() < 0.001, "{s}: {v}");
        }
        let (fig, curves) = gating(&pm, None, None, false, "g").unwrap();
        assert_eq!(curves.len(), 3);
        assert!(fig.readout.iter().any(|l| l == "m: 0.05 open at v = -65 mV"), "{:?}", fig.readout);
        assert_eq!(fig.y_label, "fraction open (0 to 1)");
        assert!(fig.lines.iter().any(|l| l.label == "h open (steady)"));
        assert!(gating(&pm, None, None, true, "g").is_ok());
    }

    #[test]
    fn plain_fixed_point_words() {
        assert_eq!(plain_kind(FixedPointKind::Saddle), "paths come in one way and leave the other");
        assert_eq!(plain_kind(FixedPointKind::StableNode), "paths settle here");
        assert_eq!(plain_kind(FixedPointKind::UnstableNode), "paths move away from it");
        assert_eq!(plain_kind(FixedPointKind::StableSpiral), "paths spiral into it");
        assert_eq!(unit_label("I", ""), "I");
        assert_eq!(unit_label("i_e", "pA"), "i_e (pA)");
    }
}
