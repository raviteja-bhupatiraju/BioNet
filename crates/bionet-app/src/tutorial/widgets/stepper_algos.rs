//! Scripted algorithms for the `stepper` widget kind (plan tutorial.md §9.5 item 3,
//! l-tutorial-core.md §5.3). Pure functions: `frames` turns the widget's `data` into every frame
//! the learner can step through (frame 0 = the starting state). No egui here.
//!
//! Display conventions: node, row and compartment numbers shown to the learner are 1-based (the
//! book's convention, e.g. Hines numbering "root N", Thomas "x3"); index arrays in `data`
//! (`hines_eliminate.parent`) are 0-based with −1 for the root.
#![allow(clippy::needless_range_loop, clippy::manual_range_contains, clippy::manual_is_multiple_of)]

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::tutorial::expr::{eval_str, parse};

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub highlight_row: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixView {
    pub label: String,
    pub cells: Vec<Vec<f64>>,
    pub rhs: Option<Vec<f64>>,
    pub highlight: Vec<(usize, usize)>,
    pub row_labels: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SeriesStyle {
    Line,
    Dashed,
    Points,
    Bars,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlotSeries {
    pub label: String,
    pub points: Vec<(f64, f64)>,
    pub style: SeriesStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FramePlot {
    pub x_label: String,
    pub y_label: String,
    pub series: Vec<PlotSeries>,
    pub y_range: Option<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub caption: String,
    pub table: Option<Table>,
    pub matrices: Vec<MatrixView>,
    pub plot: Option<FramePlot>,
    /// The frame's key number, used to grade predictions/tests.
    pub value: Option<f64>,
}

pub const ALGORITHMS: [&str; 14] = [
    "euler_geometry",
    "izh_step_through",
    "stencil",
    "matrix_fd",
    "stability_modes",
    "ghost_point",
    "thomas",
    "hines_numbering",
    "hines_eliminate",
    "leapfrog",
    "interp_crossing",
    "trace_vs_list",
    "coin_poisson",
    "outer_product_memory",
];

/// Largest step count any algorithm accepts (matches the schema's `max_steps` maximum).
const HARD_CAP: usize = 10_000;
/// Rows kept in rolling tables (the newest rows; the last one is highlighted).
const TABLE_WINDOW: usize = 8;

/// All frames of the algorithm (frame 0 = the starting state). `max_steps` caps the number of
/// steps (default per algorithm: data "n" where present, else the natural length). Err(text) on
/// missing/bad data keys or unknown algorithm.
pub fn frames(
    algorithm: &str,
    data: &Map<String, Value>,
    max_steps: Option<u32>,
) -> Result<Vec<Frame>, String> {
    let mut v = match algorithm {
        "euler_geometry" => euler_geometry(data)?,
        "izh_step_through" => izh_step_through(data)?,
        "stencil" => stencil(data)?,
        "matrix_fd" => matrix_fd(data)?,
        "stability_modes" => stability_modes(data)?,
        "ghost_point" => ghost_point(data)?,
        "thomas" => thomas(data)?,
        "hines_numbering" => hines_numbering(data)?,
        "hines_eliminate" => hines_eliminate(data)?,
        "leapfrog" => leapfrog(data)?,
        "interp_crossing" => interp_crossing(data)?,
        "trace_vs_list" => trace_vs_list(data)?,
        "coin_poisson" => coin_poisson(data)?,
        "outer_product_memory" => outer_product_memory(data)?,
        other => return Err(format!("unknown stepper algorithm '{other}'")),
    };
    if let Some(m) = max_steps {
        v.truncate(m as usize + 1);
    }
    if v.is_empty() {
        return Err(format!("{algorithm}: no frames"));
    }
    Ok(v)
}

// ---------------------------------------------------------------- data helpers

fn get<'a>(d: &'a Map<String, Value>, k: &str) -> Result<&'a Value, String> {
    d.get(k).ok_or_else(|| format!("missing data key '{k}'"))
}

fn as_num(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

fn num(d: &Map<String, Value>, k: &str) -> Result<f64, String> {
    as_num(get(d, k)?).ok_or_else(|| format!("data key '{k}' must be a finite number"))
}

/// A non-negative whole number (integer or float with no fraction), at most `HARD_CAP`.
fn count(d: &Map<String, Value>, k: &str) -> Result<usize, String> {
    let x = num(d, k)?;
    if x < 0.0 || x.fract() != 0.0 || x > HARD_CAP as f64 {
        return Err(format!(
            "data key '{k}' must be a whole number from 0 to {HARD_CAP}"
        ));
    }
    Ok(x as usize)
}

fn nums(d: &Map<String, Value>, k: &str) -> Result<Vec<f64>, String> {
    let arr = get(d, k)?
        .as_array()
        .ok_or_else(|| format!("data key '{k}' must be an array of numbers"))?;
    arr.iter()
        .map(|v| as_num(v).ok_or_else(|| format!("data key '{k}' must hold finite numbers only")))
        .collect()
}

fn positive(x: f64, k: &str) -> Result<f64, String> {
    if x > 0.0 {
        Ok(x)
    } else {
        Err(format!("data key '{k}' must be positive"))
    }
}

/// Compact number for captions and tables: about 4 significant digits, trailing zeros trimmed.
fn fmt(x: f64) -> String {
    if !x.is_finite() {
        return format!("{x}");
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if a >= 1e6 || a < 1e-4 {
        return format!("{x:.3e}");
    }
    let decimals = (3 - a.log10().floor() as i32).clamp(0, 6) as usize;
    let mut s = format!("{x:.decimals$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

fn frame(caption: impl Into<String>) -> Frame {
    Frame {
        caption: caption.into(),
        table: None,
        matrices: Vec::new(),
        plot: None,
        value: None,
    }
}

fn strings<I: IntoIterator<Item = S>, S: Into<String>>(it: I) -> Vec<String> {
    it.into_iter().map(Into::into).collect()
}

/// Table of the last `TABLE_WINDOW` rows, newest highlighted.
fn window_table(header: Vec<String>, all: &[Vec<String>]) -> Table {
    let start = all.len().saturating_sub(TABLE_WINDOW);
    let rows: Vec<Vec<String>> = all[start..].to_vec();
    let hl = if rows.is_empty() {
        None
    } else {
        Some(rows.len() - 1)
    };
    Table {
        header,
        rows,
        highlight_row: hl,
    }
}

fn series(label: &str, points: Vec<(f64, f64)>, style: SeriesStyle) -> PlotSeries {
    PlotSeries {
        label: label.into(),
        points,
        style,
    }
}

fn plot(x: &str, y: &str, series: Vec<PlotSeries>) -> FramePlot {
    FramePlot {
        x_label: x.into(),
        y_label: y.into(),
        series,
        y_range: None,
    }
}

/// Give every frame's plot the same y range (min/max over all frames, padded).
fn fix_y_range(frames: &mut [Frame]) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for f in frames.iter() {
        if let Some(p) = &f.plot {
            for s in &p.series {
                for &(_, y) in &s.points {
                    if y.is_finite() {
                        lo = lo.min(y);
                        hi = hi.max(y);
                    }
                }
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return;
    }
    if hi - lo < 1e-12 {
        lo -= 1.0;
        hi += 1.0;
    }
    let pad = 0.05 * (hi - lo);
    for f in frames.iter_mut() {
        if let Some(p) = &mut f.plot {
            p.y_range = Some((lo - pad, hi + pad));
        }
    }
}

fn row_labels(n: usize) -> Vec<String> {
    (1..=n).map(|i| i.to_string()).collect()
}

fn max_abs(u: &[f64]) -> f64 {
    u.iter().fold(0.0_f64, |m, x| m.max(x.abs()))
}

// ---------------------------------------------------------------- euler_geometry

fn euler_geometry(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let rhs = get(d, "rhs")?
        .as_str()
        .ok_or("data key 'rhs' must be a string")?
        .to_string();
    parse(&rhs).map_err(|e| format!("rhs: {e}"))?;
    let y0 = num(d, "y0")?;
    let t0 = num(d, "t0")?;
    let dt = positive(num(d, "dt")?, "dt")?;
    let n = count(d, "n")?;
    let f = |t: f64, y: f64| -> Result<f64, String> {
        let mut s = BTreeMap::new();
        s.insert("t".to_string(), t);
        s.insert("y".to_string(), y);
        let v = eval_str(&rhs, &s).map_err(|e| format!("rhs: {e}"))?;
        if v.is_finite() {
            Ok(v)
        } else {
            Err(format!("rhs is not finite at t = {t}, y = {y}"))
        }
    };
    // Euler points and the slope at each point.
    let mut ts = vec![t0];
    let mut ys = vec![y0];
    let mut slopes = vec![f(t0, y0)?];
    for k in 1..=n {
        let y = ys[k - 1] + dt * slopes[k - 1];
        if !y.is_finite() {
            return Err("The Euler steps blew up (diverged). Use a smaller time step.".into());
        }
        let t = t0 + k as f64 * dt;
        ts.push(t);
        ys.push(y);
        slopes.push(f(t, y)?);
    }
    // Reference curve: RK4 with 20 substeps per dt (stops quietly if the rhs fails).
    let mut reference = vec![(t0, y0)];
    let m = 20;
    let h = dt / m as f64;
    let (mut t, mut y) = (t0, y0);
    'outer: for _ in 0..n * m {
        let step = (|| -> Result<f64, String> {
            let k1 = f(t, y)?;
            let k2 = f(t + h / 2.0, y + h / 2.0 * k1)?;
            let k3 = f(t + h / 2.0, y + h / 2.0 * k2)?;
            let k4 = f(t + h, y + h * k3)?;
            Ok(y + h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4))
        })();
        match step {
            Ok(v) if v.is_finite() => {
                y = v;
                t += h;
                reference.push((t, y));
            }
            _ => break 'outer,
        }
    }
    let header = strings(["step", "t", "y", "slope f(t, y)"]);
    let mut rows = Vec::new();
    let mut out = Vec::new();
    for k in 0..=n {
        rows.push(vec![k.to_string(), fmt(ts[k]), fmt(ys[k]), fmt(slopes[k])]);
        let mut s = vec![series(
            "exact (fine steps)",
            reference.clone(),
            SeriesStyle::Line,
        )];
        if k > 0 {
            s.push(series(
                "this step",
                vec![(ts[k - 1], ys[k - 1]), (ts[k], ys[k])],
                SeriesStyle::Dashed,
            ));
        }
        s.push(series(
            "Euler points",
            (0..=k).map(|j| (ts[j], ys[j])).collect(),
            SeriesStyle::Points,
        ));
        let caption = if k == 0 {
            format!(
                "Start at t = {}, y = {}. The slope there is {}.",
                fmt(ts[0]),
                fmt(ys[0]),
                fmt(slopes[0])
            )
        } else {
            format!(
                "Step {k}: follow the slope {} for Δt = {}. Now y = {}.",
                fmt(slopes[k - 1]),
                fmt(dt),
                fmt(ys[k])
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(Table {
            header: header.clone(),
            rows: rows.clone(),
            highlight_row: Some(k),
        });
        fr.plot = Some(plot("t", "y", s));
        fr.value = Some(ys[k]);
        out.push(fr);
    }
    Ok(out)
}

// ---------------------------------------------------------------- izh_step_through

fn izh_step_through(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let p = get(d, "params")?
        .as_object()
        .ok_or("data key 'params' must be an object")?;
    let pn = |k: &str| num(p, k).map_err(|e| format!("params: {e}"));
    let (a, b, c, dd, k) = (pn("a")?, pn("b")?, pn("c")?, pn("d")?, pn("k")?);
    let (v_r, v_t, v_peak) = (pn("v_r")?, pn("v_t")?, pn("v_peak")?);
    let c_m = positive(pn("c_m")?, "params.c_m")?;
    let mut v = num(d, "v0")?;
    let mut u = num(d, "u0")?;
    let i_inj = num(d, "i_inj")?;
    let dt = positive(num(d, "dt")?, "dt")?;
    let n = count(d, "n")?;
    let header = strings(["step", "t (ms)", "V (mV)", "U", "dV", "dU"]);
    let mut rows = vec![vec![
        "0".into(),
        "0".into(),
        fmt(v),
        fmt(u),
        String::new(),
        String::new(),
    ]];
    let mut trace = vec![(0.0, v)];
    let mut f0 = frame(format!(
        "Start at V = {} mV and U = {}. Press Next step.",
        fmt(v),
        fmt(u)
    ));
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(plot(
        "t (ms)",
        "V (mV)",
        vec![series("V", trace.clone(), SeriesStyle::Line)],
    ));
    f0.value = Some(v);
    let mut out = vec![f0];
    // Book Fig 2.13 order: V first (forward Euler), then U using the new V, then the spike check.
    for step in 1..=n {
        let t = step as f64 * dt;
        let dv = dt * (k * (v - v_r) * (v - v_t) - u + i_inj) / c_m;
        let v_new = v + dv;
        let du = dt * a * (b * (v_new - v_r) - u);
        v = v_new;
        u += du;
        if !v.is_finite() || !u.is_finite() {
            return Err("The Izhikevich steps blew up (diverged). Use a smaller time step.".into());
        }
        let caption = if v >= v_peak {
            trace.push((t, v_peak));
            v = c;
            u += dd;
            format!(
                "Step {step}: V passed {} mV, a spike. Reset V to {} and add {} to U.",
                fmt(v_peak),
                fmt(c),
                fmt(dd)
            )
        } else {
            trace.push((t, v));
            format!(
                "Step {step}: V changes by {}, then U by {}.",
                fmt(dv),
                fmt(du)
            )
        };
        rows.push(vec![
            step.to_string(),
            fmt(t),
            fmt(v),
            fmt(u),
            fmt(dv),
            fmt(du),
        ]);
        let mut fr = frame(caption);
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(plot(
            "t (ms)",
            "V (mV)",
            vec![series("V", trace.clone(), SeriesStyle::Line)],
        ));
        fr.value = Some(v);
        out.push(fr);
    }
    Ok(out)
}

// ---------------------------------------------------------------- stencil

fn stencil(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let nx = count(d, "nx")?;
    let eta = num(d, "eta")?;
    let mut u = nums(d, "u0")?;
    let n = count(d, "n")?;
    if nx < 3 {
        return Err("stencil: nx must be at least 3".into());
    }
    if u.len() != nx {
        return Err(format!("stencil: u0 has {} values, nx is {nx}", u.len()));
    }
    let mut header = vec!["step".to_string()];
    header.extend((0..nx).map(|i| format!("u{i}")));
    let row = |k: usize, u: &[f64]| -> Vec<String> {
        let mut r = vec![k.to_string()];
        r.extend(u.iter().map(|x| fmt(*x)));
        r
    };
    let mk_plot = |u: &[f64]| {
        let pts: Vec<(f64, f64)> = u.iter().enumerate().map(|(i, y)| (i as f64, *y)).collect();
        plot(
            "node i",
            "u",
            vec![
                series("u", pts.clone(), SeriesStyle::Line),
                series("nodes", pts, SeriesStyle::Points),
            ],
        )
    };
    let mut rows = vec![row(0, &u)];
    let mut f0 = frame("The starting values. The two ends stay fixed.");
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(mk_plot(&u));
    f0.value = Some(max_abs(&u));
    let mut out = vec![f0];
    for k in 1..=n {
        let old = u.clone();
        for i in 1..nx - 1 {
            u[i] = old[i] + eta * (old[i - 1] - 2.0 * old[i] + old[i + 1]);
        }
        if u.iter().any(|x| !x.is_finite()) {
            return Err("stencil: values diverged".into());
        }
        rows.push(row(k, &u));
        let mut fr = frame(format!(
            "Step {k}: each inside node adds η × (left − 2 × itself + right)."
        ));
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&u));
        fr.value = Some(max_abs(&u));
        out.push(fr);
    }
    fix_y_range(&mut out);
    Ok(out)
}

// ---------------------------------------------------------------- matrix_fd

fn laplacian(nx: usize) -> Vec<Vec<f64>> {
    let mut k = vec![vec![0.0; nx]; nx];
    for i in 0..nx {
        k[i][i] = 2.0;
        if i > 0 {
            k[i][i - 1] = -1.0;
        }
        if i + 1 < nx {
            k[i][i + 1] = -1.0;
        }
    }
    k
}

fn diag_cells(n: usize) -> Vec<(usize, usize)> {
    (0..n).map(|i| (i, i)).collect()
}

fn matrix_fd(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let nx = count(d, "nx")?;
    let eta = num(d, "eta")?;
    let theta = num(d, "theta")?;
    if !(1..=60).contains(&nx) {
        return Err("matrix_fd: nx must be from 1 to 60".into());
    }
    if !(0.0..=1.0).contains(&theta) {
        return Err("matrix_fd: theta must be from 0 to 1".into());
    }
    if eta < 0.0 {
        return Err("matrix_fd: eta must not be negative".into());
    }
    let k = laplacian(nx);
    let scaled = |s: f64| -> Vec<Vec<f64>> {
        (0..nx)
            .map(|i| {
                (0..nx)
                    .map(|j| {
                        let id = if i == j { 1.0 } else { 0.0 };
                        id + s * k[i][j]
                    })
                    .collect()
            })
            .collect()
    };
    let a = scaled(theta * eta);
    let b = scaled(-(1.0 - theta) * eta);
    // A and B share K's eigenvectors, so A⁻¹B has eigenvalues g_k exactly.
    let g: Vec<(f64, f64)> = (1..=nx)
        .map(|m| {
            let lam = 2.0 - 2.0 * (m as f64 * std::f64::consts::PI / (nx as f64 + 1.0)).cos();
            (
                lam,
                (1.0 - (1.0 - theta) * eta * lam) / (1.0 + theta * eta * lam),
            )
        })
        .collect();
    let rho = g.iter().fold(0.0_f64, |m, &(_, x)| m.max(x.abs()));
    let g_hi = g[nx - 1].1;
    let mv = |label: &str, cells: Vec<Vec<f64>>| MatrixView {
        label: label.into(),
        cells,
        rhs: None,
        highlight: diag_cells(nx),
        row_labels: row_labels(nx),
    };
    let mut f0 = frame("K is the second difference: 2 on the diagonal, −1 beside it.");
    f0.matrices = vec![mv("K", k.clone())];
    let mut f1 = frame("The left side A = I + θηK. Each step solves with A.");
    f1.matrices = vec![mv("K", k.clone()), mv("A = I + θηK", a.clone())];
    let mut f2 = frame("The right side B = I − (1 − θ)ηK multiplies the old values.");
    f2.matrices = vec![
        mv("A = I + θηK", a.clone()),
        mv("B = I − (1 − θ)ηK", b.clone()),
    ];
    let verdict = if rho <= 1.0 + 1e-12 {
        "Every mode shrinks: stable."
    } else {
        "It grows: unstable."
    };
    let mut f3 = frame(format!(
        "The wiggliest mode is multiplied by {} each step. {verdict}",
        fmt(g_hi)
    ));
    f3.matrices = vec![mv("A = I + θηK", a), mv("B = I − (1 − θ)ηK", b)];
    f3.table = Some(Table {
        header: strings(["mode k", "λk", "factor g"]),
        rows: g
            .iter()
            .enumerate()
            .map(|(i, &(l, x))| vec![(i + 1).to_string(), fmt(l), fmt(x)])
            .collect(),
        highlight_row: Some(nx - 1),
    });
    f3.plot = Some(plot(
        "mode k",
        "factor per step",
        vec![series(
            "g",
            g.iter()
                .enumerate()
                .map(|(i, &(_, x))| ((i + 1) as f64, x))
                .collect(),
            SeriesStyle::Bars,
        )],
    ));
    let mut out = vec![f0, f1, f2, f3];
    for f in &mut out {
        f.value = Some(rho);
    }
    Ok(out)
}

// ---------------------------------------------------------------- stability_modes

/// Forward Euler stencil on a ring of `nx` nodes (periodic ends), starting from the zig-zag
/// u_i = (−1)^i. For even nx that is an exact mode: each step multiplies it by 1 − 4η.
fn stability_modes(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let nx = count(d, "nx")?;
    let eta = num(d, "eta")?;
    let n = count(d, "n")?;
    if nx < 2 {
        return Err("stability_modes: nx must be at least 2".into());
    }
    let factor = 1.0 - 4.0 * eta;
    let mut u: Vec<f64> = (0..nx)
        .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
        .collect();
    let mk_plot = |u: &[f64]| {
        let pts: Vec<(f64, f64)> = u.iter().enumerate().map(|(i, y)| (i as f64, *y)).collect();
        plot(
            "node i",
            "u",
            vec![
                series("u", pts.clone(), SeriesStyle::Line),
                series("nodes", pts, SeriesStyle::Points),
            ],
        )
    };
    let header = strings(["step", "amplitude", "factor 1 − 4η"]);
    let mut rows = vec![vec!["0".into(), fmt(max_abs(&u)), fmt(factor)]];
    let mut f0 = frame("The zig-zag mode: each node has the opposite sign of its neighbours.");
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(mk_plot(&u));
    f0.value = Some(max_abs(&u));
    let mut out = vec![f0];
    for k in 1..=n {
        let old = u.clone();
        for i in 0..nx {
            let l = old[(i + nx - 1) % nx];
            let r = old[(i + 1) % nx];
            u[i] = old[i] + eta * (l - 2.0 * old[i] + r);
        }
        if u.iter().any(|x| !x.is_finite()) {
            return Err("stability_modes: values overflowed; use fewer steps".into());
        }
        let amp = max_abs(&u);
        rows.push(vec![k.to_string(), fmt(amp), fmt(factor)]);
        let caption = if eta > 0.5 {
            format!(
                "Step {k}: multiplied by {}. Growing: η above 0.5 is unstable.",
                fmt(factor)
            )
        } else {
            format!(
                "Step {k}: multiplied by {}. The zig-zag shrinks.",
                fmt(factor)
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&u));
        fr.value = Some(amp);
        out.push(fr);
    }
    fix_y_range(&mut out);
    Ok(out)
}

// ---------------------------------------------------------------- ghost_point

/// Both ends sealed with ghost nodes (u_{−1} = u_1, u_nx = u_{nx−2}). The conserved total is the
/// trapezoid sum (end nodes count half), the discrete integral of u.
fn ghost_point(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let nx = count(d, "nx")?;
    let eta = num(d, "eta")?;
    let n = count(d, "n")?;
    if nx < 3 {
        return Err("ghost_point: nx must be at least 3".into());
    }
    let mut m = vec![vec![0.0; nx]; nx];
    for i in 0..nx {
        m[i][i] = 1.0 - 2.0 * eta;
        if i == 0 {
            m[0][1] = 2.0 * eta;
        } else if i == nx - 1 {
            m[i][i - 1] = 2.0 * eta;
        } else {
            m[i][i - 1] = eta;
            m[i][i + 1] = eta;
        }
    }
    let total = |u: &[f64]| -> f64 { u.iter().sum::<f64>() - 0.5 * (u[0] + u[nx - 1]) };
    let mut u = vec![0.0; nx];
    u[0] = 1.0;
    let matrices = if nx <= 12 {
        vec![MatrixView {
            label: "Update matrix: new u = M · old u".into(),
            cells: m.clone(),
            rhs: None,
            highlight: vec![(0, 0), (0, 1)],
            row_labels: row_labels(nx),
        }]
    } else {
        Vec::new()
    };
    let mut header = vec!["step".to_string()];
    header.extend((0..nx).map(|i| format!("u{i}")));
    header.push("total".into());
    let row = |k: usize, u: &[f64]| -> Vec<String> {
        let mut r = vec![k.to_string()];
        r.extend(u.iter().map(|x| fmt(*x)));
        r.push(fmt(total(u)));
        r
    };
    let mk_plot = |u: &[f64]| {
        let pts: Vec<(f64, f64)> = u.iter().enumerate().map(|(i, y)| (i as f64, *y)).collect();
        plot(
            "node i",
            "u",
            vec![
                series("u", pts.clone(), SeriesStyle::Line),
                series("nodes", pts, SeriesStyle::Points),
            ],
        )
    };
    let mut rows = vec![row(0, &u)];
    let mut f0 = frame("The ghost node copies u1, so row 1 of M holds 2η.");
    f0.matrices = matrices.clone();
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(mk_plot(&u));
    f0.value = Some(total(&u));
    let mut out = vec![f0];
    for k in 1..=n {
        let old = u.clone();
        for i in 0..nx {
            u[i] = (0..nx).map(|j| m[i][j] * old[j]).sum();
        }
        if u.iter().any(|x| !x.is_finite()) {
            return Err("ghost_point: values diverged".into());
        }
        rows.push(row(k, &u));
        let mut fr = frame(format!(
            "Step {k}: heat spreads from the sealed end. The total stays {}.",
            fmt(total(&u))
        ));
        fr.matrices = matrices.clone();
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&u));
        fr.value = Some(total(&u));
        out.push(fr);
    }
    fix_y_range(&mut out);
    Ok(out)
}

// ---------------------------------------------------------------- thomas

fn thomas(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let a = nums(d, "a")?;
    let b = nums(d, "b")?;
    let c = nums(d, "c")?;
    let r = nums(d, "r")?;
    let n = b.len();
    if n == 0 || n > 60 {
        return Err("thomas: b must have 1 to 60 entries".into());
    }
    if a.len() + 1 != n || c.len() + 1 != n || r.len() != n {
        return Err(format!(
            "thomas: need a and c with {} entries and r with {n}",
            n - 1
        ));
    }
    let dense = |i: usize, j: usize| -> f64 {
        if i == j {
            b[i]
        } else if j + 1 == i {
            a[j]
        } else if i + 1 == j {
            c[i]
        } else {
            0.0
        }
    };
    let mut cp = vec![f64::NAN; n];
    let mut rp = vec![f64::NAN; n];
    let mut x = vec![f64::NAN; n];
    let header = strings(["row", "a", "b", "c", "r", "c'", "r'", "x"]);
    let opt = |v: f64| if v.is_nan() { String::new() } else { fmt(v) };
    let table = |cp: &[f64], rp: &[f64], x: &[f64], hl: Option<usize>| -> Table {
        let rows = (0..n)
            .map(|i| {
                vec![
                    (i + 1).to_string(),
                    if i > 0 { fmt(a[i - 1]) } else { String::new() },
                    fmt(b[i]),
                    if i + 1 < n { fmt(c[i]) } else { String::new() },
                    fmt(r[i]),
                    opt(cp[i]),
                    opt(rp[i]),
                    opt(x[i]),
                ]
            })
            .collect();
        Table {
            header: header.clone(),
            rows,
            highlight_row: hl,
        }
    };
    // Matrix with rows 0..done normalised (1 on the diagonal, c' above, r' on the right).
    let matrix =
        |done: Option<usize>, cp: &[f64], rp: &[f64], hl: Vec<(usize, usize)>| -> MatrixView {
            let mut cells = vec![vec![0.0; n]; n];
            let mut rhs = vec![0.0; n];
            for i in 0..n {
                if done.is_some_and(|dn| i <= dn) {
                    cells[i][i] = 1.0;
                    if i + 1 < n {
                        cells[i][i + 1] = cp[i];
                    }
                    rhs[i] = rp[i];
                } else {
                    for j in 0..n {
                        cells[i][j] = dense(i, j);
                    }
                    rhs[i] = r[i];
                }
            }
            MatrixView {
                label: "System (matrix | right side)".into(),
                cells,
                rhs: Some(rhs),
                highlight: hl,
                row_labels: row_labels(n),
            }
        };
    let mut f0 = frame("The system: three diagonals and a right-hand side r.");
    f0.matrices = vec![matrix(None, &cp, &rp, Vec::new())];
    f0.table = Some(table(&cp, &rp, &x, None));
    let mut out = vec![f0];
    for i in 0..n {
        let piv = if i == 0 {
            b[0]
        } else {
            b[i] - a[i - 1] * cp[i - 1]
        };
        if piv.abs() < 1e-300 || !piv.is_finite() {
            return Err(format!("thomas: zero pivot in row {}", i + 1));
        }
        if i + 1 < n {
            cp[i] = c[i] / piv;
        }
        rp[i] = if i == 0 {
            r[0] / piv
        } else {
            (r[i] - a[i - 1] * rp[i - 1]) / piv
        };
        let caption = if i == 0 {
            format!("Row 1: divide by b1 = {}. Now the diagonal is 1.", fmt(piv))
        } else {
            format!(
                "Row {}: subtract a × row {}, then divide by the pivot {}.",
                i + 1,
                i,
                fmt(piv)
            )
        };
        let mut fr = frame(caption);
        let mut hl = vec![(i, i)];
        if i + 1 < n {
            hl.push((i, i + 1));
        }
        fr.matrices = vec![matrix(Some(i), &cp, &rp, hl)];
        fr.table = Some(table(&cp, &rp, &x, Some(i)));
        out.push(fr);
    }
    for i in (0..n).rev() {
        x[i] = if i + 1 == n {
            rp[i]
        } else {
            rp[i] - cp[i] * x[i + 1]
        };
        let caption = if i + 1 == n {
            format!(
                "The last row gives x{} = r'{} = {} directly.",
                i + 1,
                i + 1,
                fmt(x[i])
            )
        } else {
            format!(
                "x{} = r'{} − c'{} × x{} = {}.",
                i + 1,
                i + 1,
                i + 1,
                i + 2,
                fmt(x[i])
            )
        };
        let mut fr = frame(caption);
        fr.matrices = vec![matrix(Some(n - 1), &cp, &rp, vec![(i, i)])];
        fr.table = Some(table(&cp, &rp, &x, Some(i)));
        fr.value = Some(x[i]);
        out.push(fr);
    }
    let mut last = frame(format!("Solved in two sweeps. x1 = {}.", fmt(x[0])));
    last.table = Some(Table {
        header: strings(["row", "x"]),
        rows: (0..n)
            .map(|i| vec![(i + 1).to_string(), fmt(x[i])])
            .collect(),
        highlight_row: None,
    });
    last.value = Some(x[0]);
    out.push(last);
    Ok(out)
}

// ---------------------------------------------------------------- hines_numbering

fn label_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(_) => {
            let x = as_num(v)?;
            if x.fract() == 0.0 && x.abs() < 1e15 {
                Some(format!("{}", x as i64))
            } else {
                Some(fmt(x))
            }
        }
        _ => None,
    }
}

/// A node reference: a label match first; otherwise a number is taken as a 0-based index.
fn resolve(v: &Value, labels: &[String], what: &str) -> Result<usize, String> {
    let s =
        label_of(v).ok_or_else(|| format!("hines_numbering: {what} must be a label or index"))?;
    if let Some(i) = labels.iter().position(|l| *l == s) {
        return Ok(i);
    }
    if let Some(x) = as_num(v) {
        if x >= 0.0 && x.fract() == 0.0 && (x as usize) < labels.len() {
            return Ok(x as usize);
        }
    }
    Err(format!("hines_numbering: unknown node {s} in {what}"))
}

fn hines_numbering(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let nodes = get(d, "nodes")?
        .as_array()
        .ok_or("data key 'nodes' must be an array")?;
    let labels: Vec<String> = nodes
        .iter()
        .map(|v| {
            label_of(v).ok_or_else(|| {
                "hines_numbering: node labels must be strings or numbers".to_string()
            })
        })
        .collect::<Result<_, _>>()?;
    let n = labels.len();
    if n == 0 || n > 200 {
        return Err("hines_numbering: need 1 to 200 nodes".into());
    }
    let edges = get(d, "edges")?
        .as_array()
        .ok_or("data key 'edges' must be an array")?;
    let mut adj = vec![Vec::new(); n];
    for e in edges {
        let pair = e
            .as_array()
            .filter(|p| p.len() == 2)
            .ok_or("hines_numbering: each edge must be [a, b]")?;
        let x = resolve(&pair[0], &labels, "edges")?;
        let y = resolve(&pair[1], &labels, "edges")?;
        if x == y {
            return Err("hines_numbering: an edge joins a node to itself".into());
        }
        adj[x].push(y);
        adj[y].push(x);
    }
    if edges.len() + 1 != n {
        return Err(format!(
            "hines_numbering: a tree of {n} nodes needs {} edges",
            n - 1
        ));
    }
    let root = resolve(get(d, "root")?, &labels, "root")?;
    for l in &mut adj {
        l.sort_unstable();
    }
    // Parents by depth-first search from the root, then post-order (children before parents).
    let mut parent = vec![usize::MAX; n];
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    // Iterative post-order: (node, next child index).
    let mut stack = vec![(root, 0usize)];
    seen[root] = true;
    while let Some(top) = stack.last_mut() {
        let v = top.0;
        if top.1 < adj[v].len() {
            let w = adj[v][top.1];
            top.1 += 1;
            if !seen[w] {
                seen[w] = true;
                parent[w] = v;
                stack.push((w, 0));
            }
        } else {
            order.push(v);
            stack.pop();
        }
    }
    if order.len() != n {
        return Err("hines_numbering: the edges do not connect every node".into());
    }
    let mut number = vec![0usize; n];
    let header = strings(["compartment", "parent", "Hines number"]);
    let table = |number: &[usize], hl: Option<usize>| Table {
        header: header.clone(),
        rows: (0..n)
            .map(|i| {
                vec![
                    labels[i].clone(),
                    if parent[i] == usize::MAX {
                        "(root)".into()
                    } else {
                        labels[parent[i]].clone()
                    },
                    if number[i] == 0 {
                        String::new()
                    } else {
                        number[i].to_string()
                    },
                ]
            })
            .collect(),
        highlight_row: hl,
    };
    let mut f0 = frame("Number from the leaves up. The root gets the highest number.");
    f0.table = Some(table(&number, None));
    let mut out = vec![f0];
    for (step, &v) in order.iter().enumerate() {
        number[v] = step + 1;
        let caption = if v == root {
            format!("Last, the root {} gets number {}.", labels[v], n)
        } else if adj[v].iter().all(|&w| w == parent[v]) {
            format!(
                "{} is a leaf with no children left: it gets {}.",
                labels[v],
                step + 1
            )
        } else {
            format!(
                "All children of {} are numbered, so it gets {}.",
                labels[v],
                step + 1
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(table(&number, Some(v)));
        fr.value = Some((step + 1) as f64);
        out.push(fr);
    }
    // Adjacency matrix in the new numbering: one entry right of the diagonal per row.
    let mut cells = vec![vec![0.0; n]; n];
    let mut hl = Vec::new();
    for v in 0..n {
        if parent[v] != usize::MAX {
            let (i, j) = (number[v] - 1, number[parent[v]] - 1);
            cells[i][j] = 1.0;
            cells[j][i] = 1.0;
            hl.push((i, j));
        }
    }
    let mut by_number = vec![String::new(); n];
    for v in 0..n {
        by_number[number[v] - 1] = format!("{} {}", number[v], labels[v]);
    }
    let mut last = frame("Each row has one entry right of the diagonal: its parent.");
    last.table = Some(table(&number, None));
    last.matrices = vec![MatrixView {
        label: "Adjacency in Hines order".into(),
        cells,
        rhs: None,
        highlight: hl,
        row_labels: by_number,
    }];
    last.value = Some(n as f64);
    out.push(last);
    Ok(out)
}

// ---------------------------------------------------------------- hines_eliminate

fn hines_eliminate(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let parent_f = nums(d, "parent")?;
    let mut diag = nums(d, "diag")?;
    let off = nums(d, "off")?;
    let mut rhs = nums(d, "rhs")?;
    let n = parent_f.len();
    if n == 0 || n > 60 {
        return Err("hines_eliminate: parent must have 1 to 60 entries".into());
    }
    if diag.len() != n || off.len() != n || rhs.len() != n {
        return Err(format!(
            "hines_eliminate: diag, off and rhs need {n} entries each"
        ));
    }
    let mut parent = vec![usize::MAX; n];
    for (i, &p) in parent_f.iter().enumerate() {
        if i + 1 == n {
            if p != -1.0 {
                return Err("hines_eliminate: the last node must be the root (parent −1)".into());
            }
        } else if p.fract() != 0.0 || p <= i as f64 || p >= n as f64 {
            return Err(format!(
                "hines_eliminate: parent[{i}] must be a node number above {i}"
            ));
        } else {
            parent[i] = p as usize;
        }
    }
    let orig_diag = diag.clone();
    let orig_rhs = rhs.clone();
    // Current matrix: lower entries (i, parent) vanish as rows are eliminated.
    let matrix =
        |diag: &[f64], rhs: &[f64], eliminated: usize, hl: Vec<(usize, usize)>| -> MatrixView {
            let mut cells = vec![vec![0.0; n]; n];
            for i in 0..n {
                cells[i][i] = diag[i];
                if parent[i] != usize::MAX {
                    let p = parent[i];
                    cells[i][p] = off[i];
                    if i >= eliminated {
                        cells[p][i] = off[i];
                    }
                }
            }
            MatrixView {
                label: "Hines matrix | right side".into(),
                cells,
                rhs: Some(rhs.to_vec()),
                highlight: hl,
                row_labels: row_labels(n),
            }
        };
    let mut x = vec![f64::NAN; n];
    let header = strings(["node", "parent", "diag", "rhs", "x"]);
    let table = |diag: &[f64], rhs: &[f64], x: &[f64], hl: Option<usize>| Table {
        header: header.clone(),
        rows: (0..n)
            .map(|i| {
                vec![
                    (i + 1).to_string(),
                    if parent[i] == usize::MAX {
                        "root".into()
                    } else {
                        (parent[i] + 1).to_string()
                    },
                    fmt(diag[i]),
                    fmt(rhs[i]),
                    if x[i].is_nan() {
                        String::new()
                    } else {
                        fmt(x[i])
                    },
                ]
            })
            .collect(),
        highlight_row: hl,
    };
    let mut f0 = frame("A Hines matrix: each row has at most one entry right of the diagonal.");
    f0.matrices = vec![matrix(&orig_diag, &orig_rhs, 0, Vec::new())];
    f0.table = Some(table(&orig_diag, &orig_rhs, &x, None));
    let mut out = vec![f0];
    for i in 0..n.saturating_sub(1) {
        let p = parent[i];
        if diag[i].abs() < 1e-300 {
            return Err(format!("hines_eliminate: zero pivot at node {}", i + 1));
        }
        let f = off[i] / diag[i];
        diag[p] -= f * off[i];
        rhs[p] -= f * rhs[i];
        let mut fr = frame(format!(
            "Eliminate node {} into its parent {}: diag{} becomes {}.",
            i + 1,
            p + 1,
            p + 1,
            fmt(diag[p])
        ));
        fr.matrices = vec![matrix(&diag, &rhs, i + 1, vec![(p, p), (i, p)])];
        fr.table = Some(table(&diag, &rhs, &x, Some(p)));
        fr.value = Some(diag[p]);
        out.push(fr);
    }
    for i in (0..n).rev() {
        if diag[i].abs() < 1e-300 {
            return Err(format!("hines_eliminate: zero pivot at node {}", i + 1));
        }
        let caption = if parent[i] == usize::MAX {
            x[i] = rhs[i] / diag[i];
            format!("The root first: x{} = rhs / diag = {}.", i + 1, fmt(x[i]))
        } else {
            let p = parent[i];
            x[i] = (rhs[i] - off[i] * x[p]) / diag[i];
            format!(
                "x{} uses its parent's value x{}: x{} = {}.",
                i + 1,
                p + 1,
                i + 1,
                fmt(x[i])
            )
        };
        let mut fr = frame(caption);
        let hl = if parent[i] == usize::MAX {
            vec![(i, i)]
        } else {
            vec![(i, i), (i, parent[i])]
        };
        fr.matrices = vec![matrix(&diag, &rhs, n, hl)];
        fr.table = Some(table(&diag, &rhs, &x, Some(i)));
        fr.value = Some(x[i]);
        out.push(fr);
    }
    let mut last = frame(format!("Solved, root to leaves. x1 = {}.", fmt(x[0])));
    last.table = Some(table(&diag, &rhs, &x, None));
    last.value = Some(x[0]);
    out.push(last);
    Ok(out)
}

// ---------------------------------------------------------------- leapfrog

// Passive membrane plus one HH potassium-like gate n (modern HH units: mV, ms, µA/cm², mS/cm²,
// rest near −65 mV). Exponential Euler for both, as in the book's §4.3.5 scheme.
const LF_C_M: f64 = 1.0; // µF/cm²
const LF_G_L: f64 = 0.3; // mS/cm²
const LF_E_L: f64 = -54.387; // mV
const LF_G_K: f64 = 36.0; // mS/cm²
const LF_E_K: f64 = -77.0; // mV
const LF_I: f64 = 10.0; // µA/cm², constant injected current

fn lf_rates(v: f64) -> (f64, f64) {
    let x = v + 55.0;
    let alpha = if x.abs() < 1e-7 {
        0.1
    } else {
        0.01 * x / (1.0 - (-x / 10.0).exp())
    };
    let beta = 0.125 * (-(v + 65.0) / 80.0).exp();
    (alpha, beta)
}

/// Each step updates one quantity: odd frames move the gate n to the next half step using V at
/// the whole step; even frames move V to the next whole step using the new n. `value` is the
/// quantity just updated (frame 0: V).
fn leapfrog(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let dt = positive(num(d, "dt")?, "dt")?;
    let n = count(d, "n")?;
    let mut v = num(d, "v0")?;
    let mut g = num(d, "gate0")?;
    if !(0.0..=1.0).contains(&g) {
        return Err("leapfrog: gate0 must be from 0 to 1".into());
    }
    if 2 * n > HARD_CAP {
        return Err("leapfrog: n is too large".into());
    }
    let header = strings(["t (ms)", "V (mV)", "gate n"]);
    let mut rows = vec![vec!["0".into(), fmt(v), fmt(g)]];
    let mut vs = vec![(0.0, v)];
    let mut gs = vec![(0.0, 100.0 * g)];
    let mk_plot = |vs: &[(f64, f64)], gs: &[(f64, f64)]| {
        plot(
            "t (ms)",
            "V (mV) and n × 100",
            vec![
                series("V", vs.to_vec(), SeriesStyle::Line),
                series("gate n × 100", gs.to_vec(), SeriesStyle::Points),
            ],
        )
    };
    let mut f0 = frame("V lives on whole steps, the gate on half steps.");
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(mk_plot(&vs, &gs));
    f0.value = Some(v);
    let mut out = vec![f0];
    for k in 1..=n {
        // Gate: to t = (k − ½)dt using V at (k − 1)dt (first update is a half step from t = 0).
        let t_v = (k - 1) as f64 * dt;
        let t_g = (k as f64 - 0.5) * dt;
        let h = if k == 1 { 0.5 * dt } else { dt };
        let (al, be) = lf_rates(v);
        let n_inf = al / (al + be);
        let tau = 1.0 / (al + be);
        g = n_inf + (g - n_inf) * (-h / tau).exp();
        gs.push((t_g, 100.0 * g));
        rows.push(vec![fmt(t_g), String::new(), fmt(g)]);
        let caption = if k == 1 {
            format!(
                "Half step first: n moves to t = {} using V at t = 0.",
                fmt(t_g)
            )
        } else {
            format!(
                "Gate step: n moves to t = {} using V at t = {}.",
                fmt(t_g),
                fmt(t_v)
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&vs, &gs));
        fr.value = Some(g);
        out.push(fr);
        // Voltage: to t = k dt using n at (k − ½)dt.
        let t_new = k as f64 * dt;
        let gk = LF_G_K * g.powi(4);
        let gt = LF_G_L + gk;
        let v_inf = (LF_G_L * LF_E_L + gk * LF_E_K + LF_I) / gt;
        v = v_inf + (v - v_inf) * (-dt * gt / LF_C_M).exp();
        if !v.is_finite() || !g.is_finite() {
            return Err("leapfrog: values diverged".into());
        }
        vs.push((t_new, v));
        rows.push(vec![fmt(t_new), fmt(v), String::new()]);
        let mut fr = frame(format!(
            "Voltage step: V moves to t = {} using n at t = {}.",
            fmt(t_new),
            fmt(t_g)
        ));
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&vs, &gs));
        fr.value = Some(v);
        out.push(fr);
    }
    Ok(out)
}

// ---------------------------------------------------------------- interp_crossing

fn interp_crossing(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let t = nums(d, "t")?;
    let v = nums(d, "v")?;
    let level = num(d, "level")?;
    if t.len() != v.len() || t.len() < 2 {
        return Err("interp_crossing: t and v need the same length, at least 2".into());
    }
    if t.len() > HARD_CAP {
        return Err("interp_crossing: too many samples".into());
    }
    if t.windows(2).any(|w| w[1] <= w[0]) {
        return Err("interp_crossing: t must increase".into());
    }
    let m = t.len();
    let samples: Vec<(f64, f64)> = t.iter().copied().zip(v.iter().copied()).collect();
    let level_line = vec![(t[0], level), (t[m - 1], level)];
    let header = strings(["k", "t", "v", "at or above level?"]);
    let table = |hl: Option<usize>| Table {
        header: header.clone(),
        rows: (0..m)
            .map(|k| {
                vec![
                    k.to_string(),
                    fmt(t[k]),
                    fmt(v[k]),
                    if v[k] >= level {
                        "yes".into()
                    } else {
                        "no".into()
                    },
                ]
            })
            .collect(),
        highlight_row: hl,
    };
    let base = |extra: Vec<PlotSeries>| {
        let mut s = vec![
            series("v", samples.clone(), SeriesStyle::Line),
            series("samples", samples.clone(), SeriesStyle::Points),
            series("level", level_line.clone(), SeriesStyle::Dashed),
        ];
        s.extend(extra);
        plot("t", "v", s)
    };
    let mut f0 = frame(format!(
        "Find where v first rises through the level {}.",
        fmt(level)
    ));
    f0.table = Some(table(None));
    f0.plot = Some(base(Vec::new()));
    let mut out = vec![f0];
    let mut found = None;
    let mut been_below = false;
    for k in 0..m {
        let above = v[k] >= level;
        let caption = if !above {
            format!("Sample {k}: v = {} is below the level.", fmt(v[k]))
        } else if been_below {
            format!(
                "Sample {k}: v = {} is at or above the level. Found it.",
                fmt(v[k])
            )
        } else {
            format!(
                "Sample {k}: v = {} starts above, so it is no upward crossing.",
                fmt(v[k])
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(table(Some(k)));
        fr.plot = Some(base(vec![series(
            "current",
            vec![samples[k]],
            SeriesStyle::Points,
        )]));
        out.push(fr);
        if above && been_below {
            found = Some(k - 1);
            break;
        }
        if !above {
            been_below = true;
        }
    }
    let Some(k) = found else {
        let mut fr = frame("No upward crossing: v never rises through the level.");
        fr.table = Some(table(None));
        fr.plot = Some(base(Vec::new()));
        out.push(fr);
        return Ok(out);
    };
    let bracket = vec![samples[k], samples[k + 1]];
    let mut fb = frame(format!(
        "The crossing lies between t{k} = {} and t{} = {}.",
        fmt(t[k]),
        k + 1,
        fmt(t[k + 1])
    ));
    fb.table = Some(table(Some(k + 1)));
    fb.plot = Some(base(vec![series(
        "bracket",
        bracket.clone(),
        SeriesStyle::Points,
    )]));
    out.push(fb);
    let ts = t[k] + (level - v[k]) * (t[k + 1] - t[k]) / (v[k + 1] - v[k]);
    let mut fi = frame(format!(
        "Draw a straight line between them: t* = tk + Δt × (level − vk)/(vk+1 − vk) = {}.",
        fmt(ts)
    ));
    fi.table = Some(table(Some(k + 1)));
    fi.plot = Some(base(vec![
        series("interpolation", bracket, SeriesStyle::Line),
        series("crossing t*", vec![(ts, level)], SeriesStyle::Points),
    ]));
    fi.value = Some(ts);
    out.push(fi);
    Ok(out)
}

// ---------------------------------------------------------------- trace_vs_list

/// Spike times are rounded to the nearest time step for both methods, so the two series agree.
fn trace_vs_list(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let spikes = nums(d, "spikes")?;
    let tau = positive(num(d, "tau")?, "tau")?;
    let dt = positive(num(d, "dt")?, "dt")?;
    let t_end = positive(num(d, "t_end")?, "t_end")?;
    let steps_f = (t_end / dt).round();
    if steps_f > HARD_CAP as f64 {
        return Err("trace_vs_list: t_end / dt is too large".into());
    }
    let steps = steps_f as usize;
    let mut spike_steps: Vec<usize> = spikes
        .iter()
        .filter(|&&s| s >= 0.0)
        .map(|&s| (s / dt).round() as usize)
        .filter(|&k| k <= steps)
        .collect();
    spike_steps.sort_unstable();
    let decay = (-dt / tau).exp();
    let mut trace = 0.0;
    let mut list_series = Vec::new();
    let mut trace_series = Vec::new();
    let mut out = Vec::new();
    for k in 0..=steps {
        let t = k as f64 * dt;
        if k > 0 {
            trace *= decay;
        }
        let arriving = spike_steps.iter().filter(|&&s| s == k).count();
        trace += arriving as f64;
        let remembered: Vec<usize> = spike_steps.iter().copied().filter(|&s| s <= k).collect();
        let list: f64 = remembered
            .iter()
            .map(|&s| (-((k - s) as f64) * dt / tau).exp())
            .sum();
        list_series.push((t, list));
        trace_series.push((t, trace));
        let caption = if arriving > 0 {
            format!(
                "t = {} ms: a spike. The list grows to {}; the trace adds 1.",
                fmt(t),
                remembered.len()
            )
        } else if k == 0 {
            "t = 0: no spikes yet. Both methods give 0.".to_string()
        } else {
            format!(
                "t = {} ms: the trace decays by exp(−Δt/τ) = {}.",
                fmt(t),
                fmt(decay)
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(Table {
            header: strings(["method", "G", "memory used"]),
            rows: vec![
                vec![
                    "list sum".into(),
                    fmt(list),
                    format!("{} spike times", remembered.len()),
                ],
                vec!["running trace".into(), fmt(trace), "1 number".into()],
            ],
            highlight_row: None,
        });
        fr.plot = Some(plot(
            "t (ms)",
            "G",
            vec![
                series("list sum", list_series.clone(), SeriesStyle::Line),
                series("running trace", trace_series.clone(), SeriesStyle::Dashed),
            ],
        ));
        fr.value = Some(trace);
        out.push(fr);
    }
    fix_y_range(&mut out);
    Ok(out)
}

// ---------------------------------------------------------------- coin_poisson

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn coin_poisson(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let rate = num(d, "rate_hz")?;
    let dt_ms = positive(num(d, "dt_ms")?, "dt_ms")?;
    let n_bins = count(d, "n_bins")?;
    let seed = num(d, "seed")?;
    if rate < 0.0 {
        return Err("coin_poisson: rate_hz must not be negative".into());
    }
    if seed < 0.0 || seed.fract() != 0.0 {
        return Err("coin_poisson: seed must be a whole number".into());
    }
    let p = rate * dt_ms / 1000.0;
    if p > 1.0 {
        return Err("coin_poisson: rate_hz × dt_ms / 1000 is above 1".into());
    }
    let mut rng = SplitMix64(seed as u64);
    let header = strings(["bin", "random number", "spike?"]);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut bars: Vec<(f64, f64)> = Vec::new();
    let mut spikes = 0usize;
    let mk_plot = |bars: &[(f64, f64)]| {
        let mut fp = plot(
            "bin",
            "spike",
            vec![series("spike", bars.to_vec(), SeriesStyle::Bars)],
        );
        fp.y_range = Some((0.0, 1.1));
        fp
    };
    let mut f0 = frame(format!(
        "Each bin flips a coin: spike with chance p = {}.",
        fmt(p)
    ));
    f0.table = Some(window_table(header.clone(), &rows));
    f0.plot = Some(mk_plot(&bars));
    f0.value = Some(0.0);
    let mut out = vec![f0];
    for k in 1..=n_bins {
        let u = rng.unit();
        let spike = u < p;
        if spike {
            spikes += 1;
        }
        bars.push((k as f64, if spike { 1.0 } else { 0.0 }));
        rows.push(vec![
            k.to_string(),
            fmt(u),
            if spike { "spike".into() } else { "-".into() },
        ]);
        let observed = spikes as f64 / (k as f64 * dt_ms / 1000.0);
        let caption = if spike {
            format!(
                "Bin {k}: {} < {}, a spike. {spikes} so far, {} Hz.",
                fmt(u),
                fmt(p),
                fmt(observed)
            )
        } else {
            format!(
                "Bin {k}: {} ≥ {}, no spike. {spikes} so far, {} Hz.",
                fmt(u),
                fmt(p),
                fmt(observed)
            )
        };
        let mut fr = frame(caption);
        fr.table = Some(window_table(header.clone(), &rows));
        fr.plot = Some(mk_plot(&bars));
        fr.value = Some(spikes as f64);
        out.push(fr);
    }
    Ok(out)
}

// ---------------------------------------------------------------- outer_product_memory

/// Default: auto-associative memory W = Σ p pᵀ with a zero diagonal; the cue is pattern 1 with
/// one bit flipped (`flip`, 0-based, default 0); recall is one update x ← sign(W x) where a zero
/// keeps the cue's bit. With `"mode": "pairs"` (or `"pairs": true`) the patterns are read as
/// pairs (a1, b1, a2, b2, …), W = Σ b aᵀ, and the cue a1 (one bit flipped) recalls b1.
fn outer_product_memory(d: &Map<String, Value>) -> Result<Vec<Frame>, String> {
    let pats_v = get(d, "patterns")?
        .as_array()
        .ok_or("data key 'patterns' must be an array of arrays")?;
    let mut pats: Vec<Vec<f64>> = Vec::new();
    for p in pats_v {
        let arr = p
            .as_array()
            .ok_or("outer_product_memory: each pattern must be an array")?;
        let row: Vec<f64> = arr
            .iter()
            .map(|v| match as_num(v) {
                Some(x) if x == 1.0 || x == -1.0 => Ok(x),
                _ => Err("outer_product_memory: pattern entries must be 1 or −1".to_string()),
            })
            .collect::<Result<_, _>>()?;
        pats.push(row);
    }
    if pats.is_empty() {
        return Err("outer_product_memory: need at least one pattern".into());
    }
    let len = pats[0].len();
    if len < 2 || len > 64 || pats.iter().any(|p| p.len() != len) {
        return Err("outer_product_memory: patterns need equal lengths from 2 to 64".into());
    }
    let pairs = d.get("mode").and_then(Value::as_str) == Some("pairs")
        || d.get("pairs") == Some(&Value::Bool(true));
    if pairs && pats.len() % 2 != 0 {
        return Err("outer_product_memory: pairs mode needs an even number of patterns".into());
    }
    let flip = match d.get("flip") {
        Some(_) => count(d, "flip")?,
        None => 0,
    };
    if flip >= len {
        return Err("outer_product_memory: flip must index a bit of the pattern".into());
    }
    let row_view = |label: &str, v: &[f64], hl: Vec<(usize, usize)>| MatrixView {
        label: label.into(),
        cells: vec![v.to_vec()],
        rhs: None,
        highlight: hl,
        row_labels: vec![String::new()],
    };
    let w_view = |w: &[Vec<f64>]| MatrixView {
        label: "W".into(),
        cells: w.to_vec(),
        rhs: None,
        highlight: Vec::new(),
        row_labels: row_labels(len),
    };
    let mut w = vec![vec![0.0; len]; len];
    let mut f0 = frame("The memory starts empty: every weight is 0.");
    f0.matrices = vec![w_view(&w)];
    let mut out = vec![f0];
    let (cue_src, target) = if pairs {
        for j in 0..pats.len() / 2 {
            let (a, b) = (&pats[2 * j], &pats[2 * j + 1]);
            for i in 0..len {
                for k in 0..len {
                    w[i][k] += b[i] * a[k];
                }
            }
            let mut fr = frame(format!(
                "Store pair {}: add the outer product of b and a to W.",
                j + 1
            ));
            fr.matrices = vec![
                row_view(&format!("a{}", j + 1), a, Vec::new()),
                row_view(&format!("b{}", j + 1), b, Vec::new()),
                w_view(&w),
            ];
            out.push(fr);
        }
        (pats[0].clone(), pats[1].clone())
    } else {
        for (j, p) in pats.iter().enumerate() {
            for i in 0..len {
                for k in 0..len {
                    if i != k {
                        w[i][k] += p[i] * p[k];
                    }
                }
            }
            let mut fr = frame(format!(
                "Store pattern {}: add its outer product to W, diagonal kept at 0.",
                j + 1
            ));
            fr.matrices = vec![row_view(&format!("p{}", j + 1), p, Vec::new()), w_view(&w)];
            out.push(fr);
        }
        (pats[0].clone(), pats[0].clone())
    };
    let mut cue = cue_src.clone();
    cue[flip] = -cue[flip];
    let bits_table = |cue: &[f64], recalled: Option<&[f64]>| Table {
        header: strings(["bit", "target", "cue", "recalled"]),
        rows: (0..len)
            .map(|i| {
                vec![
                    (i + 1).to_string(),
                    fmt(target[i]),
                    fmt(cue[i]),
                    recalled.map(|r| fmt(r[i])).unwrap_or_default(),
                ]
            })
            .collect(),
        highlight_row: Some(flip),
    };
    let correct = |x: &[f64]| x.iter().zip(&target).filter(|(a, b)| a == b).count();
    let cue_name = if pairs { "a1" } else { "pattern 1" };
    let mut fc = frame(format!(
        "The cue is {cue_name} with bit {} flipped.",
        flip + 1
    ));
    fc.matrices = vec![row_view("cue", &cue, vec![(0, flip)]), w_view(&w)];
    fc.table = Some(bits_table(&cue, None));
    fc.value = Some(if pairs {
        correct(&cue) as f64
    } else {
        (len - 1) as f64
    });
    out.push(fc);
    let h: Vec<f64> = (0..len)
        .map(|i| (0..len).map(|k| w[i][k] * cue[k]).sum())
        .collect();
    let recalled: Vec<f64> = (0..len)
        .map(|i| {
            if h[i] > 0.0 {
                1.0
            } else if h[i] < 0.0 {
                -1.0
            } else if pairs {
                1.0
            } else {
                cue[i]
            }
        })
        .collect();
    let ok = correct(&recalled);
    let target_name = if pairs { "b1" } else { "pattern 1" };
    let caption = if ok == len {
        format!("Recall: sign(W × cue) gives back {target_name} exactly, {ok} of {len} bits.")
    } else {
        format!("Recall: {ok} of {len} bits match {target_name}.")
    };
    let mut fr = frame(caption);
    fr.matrices = vec![
        row_view("W × cue", &h, Vec::new()),
        row_view("recalled", &recalled, Vec::new()),
        w_view(&w),
    ];
    fr.table = Some(bits_table(&cue, Some(&recalled)));
    fr.value = Some(ok as f64);
    out.push(fr);
    Ok(out)
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn sample(alg: &str) -> Map<String, Value> {
        obj(match alg {
            "euler_geometry" => json!({"rhs": "1 - y", "y0": 0, "t0": 0, "dt": 0.5, "n": 6}),
            "izh_step_through" => {
                json!({"params": {"a": 0.03, "b": 1, "c": -40, "d": 150, "k": 1.5, "v_r": -60,
                "v_t": -40, "c_m": 50, "v_peak": 25}, "v0": -60, "u0": 0, "i_inj": 600, "dt": 0.1, "n": 5})
            }
            "stencil" => json!({"nx": 5, "eta": 0.25, "u0": [0, 0, 1, 0, 0], "n": 3}),
            "matrix_fd" => json!({"nx": 4, "eta": 1.0, "theta": 0.5}),
            "stability_modes" => json!({"nx": 8, "eta": 0.6, "n": 4}),
            "ghost_point" => json!({"nx": 5, "eta": 0.25, "n": 4}),
            "thomas" => json!({"a": [-1, -1], "b": [4, 4, 4], "c": [-1, -1], "r": [1, 2, 3]}),
            "hines_numbering" => {
                json!({"nodes": ["a", "b", "c", "d"], "edges": [["a", "b"], [1, 2], ["b", "d"]], "root": "a"})
            }
            "hines_eliminate" => {
                json!({"parent": [2, 2, 3, -1], "diag": [4, 5, 6, 3], "off": [-1, -1.5, -1, 0], "rhs": [1, 2, 3, 4]})
            }
            "leapfrog" => json!({"dt": 0.05, "n": 4, "v0": -65, "gate0": 0.3177}),
            "interp_crossing" => json!({"t": [20, 21, 22, 23], "v": [-5, 2, 10, 60], "level": 35}),
            "trace_vs_list" => json!({"spikes": [3, 5, 6, 12], "tau": 2, "dt": 1, "t_end": 15}),
            "coin_poisson" => json!({"rate_hz": 25, "dt_ms": 1, "n_bins": 50, "seed": 1}),
            "outer_product_memory" => {
                json!({"patterns": [[1, -1, 1, -1, 1, -1, 1, -1], [1, 1, -1, -1, 1, 1, -1, -1],
                [1, 1, 1, 1, -1, -1, -1, -1], [-1, 1, 1, -1, -1, 1, 1, -1]]})
            }
            _ => unreachable!(),
        })
    }

    fn dense_solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
        let n = b.len();
        for col in 0..n {
            let piv = (col..n)
                .max_by(|&i, &j| a[i][col].abs().partial_cmp(&a[j][col].abs()).unwrap())
                .unwrap();
            a.swap(col, piv);
            b.swap(col, piv);
            for row in col + 1..n {
                let f = a[row][col] / a[col][col];
                for k in col..n {
                    a[row][k] -= f * a[col][k];
                }
                b[row] -= f * b[col];
            }
        }
        let mut x = vec![0.0; n];
        for i in (0..n).rev() {
            let s: f64 = (i + 1..n).map(|k| a[i][k] * x[k]).sum();
            x[i] = (b[i] - s) / a[i][i];
        }
        x
    }

    fn words(s: &str) -> usize {
        s.split_whitespace().count()
    }

    #[test]
    fn every_algorithm_has_frames_and_short_captions() {
        let mut total_words = 0usize;
        let mut total_caps = 0usize;
        for alg in ALGORITHMS {
            let f = frames(alg, &sample(alg), None).unwrap_or_else(|e| panic!("{alg}: {e}"));
            assert!(f.len() >= 2, "{alg}: {} frames", f.len());
            for fr in &f {
                let w = words(&fr.caption);
                assert!(w > 0 && w <= 30, "{alg}: caption too long: {}", fr.caption);
                total_words += w;
                total_caps += 1;
            }
        }
        assert!(total_words as f64 / total_caps as f64 <= 12.5);
    }

    #[test]
    fn max_steps_caps() {
        let f = frames("euler_geometry", &sample("euler_geometry"), Some(2)).unwrap();
        assert_eq!(f.len(), 3);
    }

    #[test]
    fn euler_first_step() {
        let f = frames("euler_geometry", &sample("euler_geometry"), None).unwrap();
        // y1 = y0 + dt f(t0, y0) = 0 + 0.5 × (1 − 0)
        assert_eq!(f[1].value, Some(0.5));
        assert_eq!(f.len(), 7);
    }

    #[test]
    fn izh_first_step_rises_by_1_2() {
        let f = frames("izh_step_through", &sample("izh_step_through"), None).unwrap();
        assert!((f[1].value.unwrap() - (-58.8)).abs() < 1e-9);
    }

    #[test]
    fn thomas_matches_dense() {
        let f = frames("thomas", &sample("thomas"), None).unwrap();
        let a = vec![
            vec![4.0, -1.0, 0.0],
            vec![-1.0, 4.0, -1.0],
            vec![0.0, -1.0, 4.0],
        ];
        let x = dense_solve(a, vec![1.0, 2.0, 3.0]);
        let last = f.last().unwrap();
        assert!((last.value.unwrap() - x[0]).abs() < 1e-12);
        let tab = last.table.as_ref().unwrap();
        for i in 0..3 {
            let xi: f64 = tab.rows[i][1].parse().unwrap();
            assert!((xi - x[i]).abs() < 1e-3);
        }
        // back-substitution frames carry x3, x2, x1 exactly
        let n = f.len();
        assert!((f[n - 2].value.unwrap() - x[0]).abs() < 1e-12);
        assert!((f[n - 3].value.unwrap() - x[1]).abs() < 1e-12);
        assert!((f[n - 4].value.unwrap() - x[2]).abs() < 1e-12);
    }

    #[test]
    fn hines_eliminate_matches_dense() {
        let d = sample("hines_eliminate");
        let f = frames("hines_eliminate", &d, None).unwrap();
        let parent = [2usize, 2, 3];
        let diag = [4.0, 5.0, 6.0, 3.0];
        let off = [-1.0, -1.5, -1.0];
        let mut a = vec![vec![0.0; 4]; 4];
        for i in 0..4 {
            a[i][i] = diag[i];
        }
        for i in 0..3 {
            a[i][parent[i]] = off[i];
            a[parent[i]][i] = off[i];
        }
        let x = dense_solve(a, vec![1.0, 2.0, 3.0, 4.0]);
        // frames: 0, 3 eliminations, 4 back substitutions (nodes 4, 3, 2, 1), final
        assert_eq!(f.len(), 1 + 3 + 4 + 1);
        for (j, node) in [3usize, 2, 1, 0].iter().enumerate() {
            assert!(
                (f[4 + j].value.unwrap() - x[*node]).abs() < 1e-12,
                "node {node}"
            );
        }
        assert!((f.last().unwrap().value.unwrap() - x[0]).abs() < 1e-12);
    }

    #[test]
    fn hines_numbering_children_before_parents() {
        let f = frames("hines_numbering", &sample("hines_numbering"), None).unwrap();
        // 4 nodes: frame 0, 4 assignments, adjacency frame
        assert_eq!(f.len(), 6);
        assert_eq!(f[4].value, Some(4.0));
        let tab = f.last().unwrap().table.as_ref().unwrap();
        let num = |label: &str| -> usize {
            tab.rows.iter().find(|r| r[0] == label).unwrap()[2]
                .parse()
                .unwrap()
        };
        assert_eq!(num("a"), 4);
        assert!(num("c") < num("b") && num("d") < num("b") && num("b") < num("a"));
    }

    #[test]
    fn interp_crossing_exact() {
        let f = frames("interp_crossing", &sample("interp_crossing"), None).unwrap();
        // between t = 22 (v 10) and t = 23 (v 60): 22 + (35 − 10)/50 = 22.5
        assert!((f.last().unwrap().value.unwrap() - 22.5).abs() < 1e-12);
    }

    #[test]
    fn trace_equals_list() {
        let f = frames("trace_vs_list", &sample("trace_vs_list"), None).unwrap();
        for fr in &f {
            let p = fr.plot.as_ref().unwrap();
            let (a, b) = (
                p.series[0].points.last().unwrap().1,
                p.series[1].points.last().unwrap().1,
            );
            assert!((a - b).abs() < 1e-12);
        }
        // G after the third spike (t = 6): e^(−3/2) + e^(−1/2) + 1
        let want = (-1.5f64).exp() + (-0.5f64).exp() + 1.0;
        assert!((f[6].value.unwrap() - want).abs() < 1e-12);
    }

    #[test]
    fn outer_product_recall_exact() {
        let f = frames(
            "outer_product_memory",
            &sample("outer_product_memory"),
            None,
        )
        .unwrap();
        assert_eq!(f.len(), 1 + 4 + 2);
        assert_eq!(f.last().unwrap().value, Some(8.0));
        let mut d = sample("outer_product_memory");
        d.insert("mode".into(), json!("pairs"));
        let f = frames("outer_product_memory", &d, None).unwrap();
        assert_eq!(f.len(), 1 + 2 + 2);
        assert_eq!(f.last().unwrap().value, Some(8.0));
    }

    #[test]
    fn ghost_point_conserves_total() {
        let f = frames("ghost_point", &sample("ghost_point"), None).unwrap();
        for fr in &f {
            assert!((fr.value.unwrap() - 0.5).abs() < 1e-12);
        }
    }

    #[test]
    fn stability_modes_growth() {
        let f = frames("stability_modes", &sample("stability_modes"), None).unwrap();
        // η = 0.6: factor 1 − 2.4 = −1.4 per step
        assert!((f[4].value.unwrap() - 1.4f64.powi(4)).abs() < 1e-9);
        assert!(f[1].caption.contains("Growing"));
    }

    #[test]
    fn matrix_fd_crank_nicolson_stable() {
        let f = frames("matrix_fd", &sample("matrix_fd"), None).unwrap();
        assert_eq!(f.len(), 4);
        assert!(f[3].value.unwrap() < 1.0);
        let mut d = sample("matrix_fd");
        d.insert("theta".into(), json!(0));
        let f = frames("matrix_fd", &d, None).unwrap();
        assert!(f[3].value.unwrap() > 1.0);
    }

    #[test]
    fn coin_is_deterministic() {
        let a = frames("coin_poisson", &sample("coin_poisson"), None).unwrap();
        let b = frames("coin_poisson", &sample("coin_poisson"), None).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 51);
    }

    #[test]
    fn errors() {
        assert!(frames("matrix2", &Map::new(), None).is_err());
        let mut d = sample("thomas");
        d.remove("r");
        assert!(frames("thomas", &d, None).unwrap_err().contains("'r'"));
        let mut d = sample("euler_geometry");
        d.insert("dt".into(), json!("big"));
        assert!(frames("euler_geometry", &d, None).is_err());
    }

    #[test]
    fn integer_and_float_numbers() {
        let d = obj(json!({"rhs": "1 - y", "y0": 0.0, "t0": 0, "dt": 0.5, "n": 6.0}));
        assert_eq!(frames("euler_geometry", &d, None).unwrap().len(), 7);
    }
}
