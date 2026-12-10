//! Figure cards and figure-reproduction mode (tutorial §10.6): "Reproduce" runs the step (or opens the figure's
//! example), the book's reference curve is drawn dashed under the live curve in a bottom-panel instrument, and a fit
//! readout (RMSE, max deviation, pass/fail) appears under the card.
use super::data::{FigMode, FigureEntry};
use super::{TutAction, TutorialOut};
use crate::app::BioNetApp;
use crate::instruments::data::InstrumentData;
use crate::instruments::spec::{Instrument, Overlay, TraceSel};
use crate::theme;
use crate::widgets::{self, Kind, Status};
use egui::Ui;
use std::collections::BTreeMap;

/// CSV scaling header (L-harness, tutorial §9.1): `# t_scale_to_bionet = 20`, `# y_scale`, `# y_offset`, units.
#[derive(Clone, Debug, PartialEq)]
pub struct Scaling {
    pub t_scale: f64,
    pub y_scale: f64,
    pub y_offset: f64,
    pub t_unit: Option<String>,
    pub y_unit: Option<String>,
}

impl Default for Scaling {
    fn default() -> Self {
        Scaling { t_scale: 1.0, y_scale: 1.0, y_offset: 0.0, t_unit: None, y_unit: None }
    }
}

/// Read the `#` header lines of a reference CSV (and `t_s` as the time column means seconds).
pub fn parse_scaling(text: &str) -> Scaling {
    let mut s = Scaling::default();
    for line in text.lines() {
        let Some(c) = line.trim().strip_prefix('#') else {
            if line.trim().starts_with("t_s,") || line.trim() == "t_s" {
                s.t_scale = 1000.0;
            }
            break;
        };
        let c = c.trim();
        let Some((k, v)) = c.split_once('=').or_else(|| c.split_once(':')) else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "t_scale_to_bionet" | "t_scale" => s.t_scale = v.parse().unwrap_or(1.0),
            "y_scale" | "y_scale_to_bionet" => s.y_scale = v.parse().unwrap_or(1.0),
            "y_offset" => s.y_offset = v.parse().unwrap_or(0.0),
            "t_unit" => s.t_unit = Some(v.to_string()),
            "y_unit" => s.y_unit = Some(v.to_string()),
            _ => {}
        }
    }
    s
}

/// Result of comparing a live series with the book's curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub figure: String,
    pub column: String,
    pub rmse: f64,
    pub max_dev: f64,
    pub n: usize,
    pub tol: f64,
    pub passed: bool,
}

fn interp(t: &[f64], y: &[f64], x: f64) -> Option<f64> {
    if t.is_empty() || x < t[0] || x > *t.last()? {
        return None;
    }
    let k = t.partition_point(|v| *v < x);
    if k == 0 {
        return Some(y[0]);
    }
    let (t0, t1, y0, y1) = (t[k - 1], t[k], y[k - 1], y[k]);
    Some(if t1 > t0 { y0 + (y1 - y0) * (x - t0) / (t1 - t0) } else { y1 })
}

/// Running sums of a fit (several neurons of a long-format CSV add into one).
#[derive(Clone, Debug)]
struct Acc {
    sq: f64,
    max_dev: f64,
    n: usize,
    lo: f64,
    hi: f64,
}

impl Acc {
    fn new() -> Self {
        Acc { sq: 0.0, max_dev: 0.0, n: 0, lo: f64::INFINITY, hi: f64::NEG_INFINITY }
    }

    fn add(&mut self, csv_t: &[f64], csv_y: &[f64], sc: &Scaling, live_t: &[f64], live_y: &[f64]) {
        for (t, y) in csv_t.iter().zip(csv_y) {
            let (bt, by) = (t * sc.t_scale, y * sc.y_scale + sc.y_offset);
            self.lo = self.lo.min(by);
            self.hi = self.hi.max(by);
            if let Some(l) = interp(live_t, live_y, bt) {
                let d = l - by;
                self.sq += d * d;
                self.max_dev = self.max_dev.max(d.abs());
                self.n += 1;
            }
        }
    }

    fn finish(&self, figure: &str, column: &str, tol: Option<f64>) -> Option<Fit> {
        if self.n == 0 {
            return None;
        }
        let rmse = (self.sq / self.n as f64).sqrt();
        let tol = tol.unwrap_or(0.05 * (self.hi - self.lo).abs().max(1e-12));
        Some(Fit { figure: figure.to_string(), column: column.to_string(), rmse, max_dev: self.max_dev, n: self.n, tol, passed: rmse <= tol })
    }
}

/// RMSE and max |live − book| over the CSV rows inside the live time span. The book curve is mapped into BioNet units
/// with the scaling header. Pass when RMSE ≤ `tol` (default 5 % of the book curve's range).
#[allow(clippy::too_many_arguments)]
pub fn fit(figure: &str, column: &str, csv_t: &[f64], csv_y: &[f64], sc: &Scaling, live_t: &[f64], live_y: &[f64], tol: Option<f64>) -> Option<Fit> {
    let mut acc = Acc::new();
    acc.add(csv_t, csv_y, sc, live_t, live_y);
    acc.finish(figure, column, tol)
}

/// Position columns of long-format CSVs (one row per time and compartment, as `t_ms,x_mm,v`).
const POSITION_COLS: &[&str] = &["x_mm", "x_um", "x_cm", "comp", "compartment"];

/// The best fit of a live run with one of a figure's CSVs, and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct FitMatch {
    pub fit: Fit,
    pub csv: String,
    pub x_col: String,
    /// The live state (the CSV column, or the state it is mapped to in figures.json `states`).
    pub state: String,
    pub pop: String,
    /// The neuron (compartment) shown in the overlay.
    pub neuron: u32,
    /// Long-format CSV: the position column and the value of the shown compartment's rows.
    pub at: Option<(String, f64)>,
}

/// Fit one CSV column against all compartments of a population: the k-th distinct position is the k-th recorded
/// neuron (the CSV must list exactly as many positions as there are recorded neurons). The middle compartment is shown.
#[allow(clippy::too_many_arguments)]
fn fit_long(figure: &str, column: &str, ct: &[f64], cx: &[f64], cy: &[f64], sc: &Scaling, traces: &BTreeMap<u32, bionet_analysis::Trace>) -> Option<(Fit, u32, f64)> {
    let mut xs: Vec<f64> = cx.to_vec();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * b.abs().max(1.0));
    if xs.len() != traces.len() || xs.len() < 2 {
        return None;
    }
    let mut acc = Acc::new();
    for (x, tr) in xs.iter().zip(traces.values()) {
        let rows: Vec<usize> = (0..cx.len()).filter(|&i| (cx[i] - x).abs() <= 1e-9 * x.abs().max(1.0)).collect();
        let t: Vec<f64> = rows.iter().map(|&i| ct[i]).collect();
        let y: Vec<f64> = rows.iter().map(|&i| cy[i]).collect();
        acc.add(&t, &y, sc, &tr.t, &tr.y);
    }
    let mid = xs.len() / 2;
    let neuron = *traces.keys().nth(mid)?;
    Some((acc.finish(figure, column, None)?, neuron, xs[mid]))
}

/// Raw text of a repository-relative CSV.
/// Raw text of a repository-relative CSV.
pub fn read_csv(path: &str) -> Option<String> {
    let root = crate::instruments::overlay::locate_repo_root()?;
    std::fs::read_to_string(root.join(path)).ok()
}

/// Fit every CSV column of `fig` that matches a recorded state of the live run (directly or through the figure's
/// `states` map, `state` or `pop.state`); the best column wins. `t_offset_ms` shifts a CSV's time axis. Long-format CSVs (a position column after time) are fitted compartment by
/// compartment.
pub fn fit_live(fig: &FigureEntry, data: &InstrumentData, csv_text: &dyn Fn(&str) -> Option<String>) -> Option<FitMatch> {
    let mut best: Option<FitMatch> = None;
    for path in &fig.csv {
        let Some(text) = csv_text(path) else { continue };
        let sc = parse_scaling(&text);
        let Ok(csv) = bionet_analysis::Csv::parse(&text) else { continue };
        let Some(tcol) = csv.header.first().cloned() else { continue };
        // a time offset in the CSV's own unit, so that it survives the scaling
        let shift = fig.t_offset_ms.get(path).copied().unwrap_or(0.0) / sc.t_scale;
        let ct: Vec<f64> = csv.col(0).iter().map(|t| t + shift).collect();
        let pos = csv.header.get(1).filter(|h| POSITION_COLS.contains(&h.as_str())).map(|h| (h.clone(), csv.col(1)));
        let first = if pos.is_some() { 2 } else { 1 };
        for (ci, col) in csv.header.iter().enumerate().skip(first) {
            let cy = csv.col(ci);
            let target = fig.states.get(col).unwrap_or(col);
            let (want_pop, state) = match target.split_once('.') {
                Some((p, s)) => (Some(p), s),
                None => (None, target.as_str()),
            };
            for ((pop, st), traces) in &data.traces {
                if st != state || want_pop.is_some_and(|p| p != pop) {
                    continue;
                }
                let found = match &pos {
                    Some((pc, cx)) => fit_long(&fig.figure, col, &ct, cx, &cy, &sc, traces).map(|(f, n, x)| (f, n, Some((pc.clone(), x)))),
                    None => {
                        let Some((n, tr)) = traces.iter().next() else { continue };
                        fit(&fig.figure, col, &ct, &cy, &sc, &tr.t, &tr.y, None).map(|f| (f, *n, None))
                    }
                };
                let Some((f, neuron, at)) = found else { continue };
                if best.as_ref().is_none_or(|b| f.rmse / f.tol < b.fit.rmse / b.fit.tol) {
                    best = Some(FitMatch { fit: f, csv: path.clone(), x_col: tcol.clone(), state: state.to_string(), pop: pop.clone(), neuron, at });
                }
            }
        }
    }
    best
}

/// The overlay instrument for a fitted figure (opened in the bottom panel).
pub fn overlay_instrument(fig: &FigureEntry, csv: &str, x_col: &str, y_col: &str, pop: &str, neuron: u32) -> Instrument {
    overlay_instrument_at(fig, csv, x_col, y_col, y_col, pop, neuron, None)
}

/// [`overlay_instrument`] for a live state named differently from the CSV column, or one compartment of a
/// long-format CSV (`at` = position column and value).
#[allow(clippy::too_many_arguments)]
pub fn overlay_instrument_at(fig: &FigureEntry, csv: &str, x_col: &str, y_col: &str, state: &str, pop: &str, neuron: u32, at: Option<(String, f64)>) -> Instrument {
    let mut label = format!("published curve, Fig {}", fig.figure);
    if let Some((c, v)) = &at {
        label.push_str(&format!(", {c} = {v}"));
    }
    Instrument::Trace {
        title: Some(format!("Published curve (dashed) and your run (solid), Fig {}", fig.figure)),
        traces: vec![TraceSel { pop: Some(pop.to_string()), proj: None, state: state.to_string(), neurons: Some(vec![neuron]) }],
        overlays: vec![Overlay { csv: csv.to_string(), x_col: x_col.to_string(), y_col: y_col.to_string(), label, figure: Some(fig.figure.clone()), at }],
    }
}

fn match_instrument(fig: &FigureEntry, m: &FitMatch) -> Instrument {
    overlay_instrument_at(fig, &m.csv, &m.x_col, &m.fit.column, &m.state, &m.pop, m.neuron, m.at.clone())
}

/// The live run's traces: the app's recording (the first probe state of every population) plus, for a lesson step
/// that has run, every probe the step recorded (e.g. `v_pad`), at the step's own sample times.
pub fn run_data(app: &BioNetApp, step: Option<&str>) -> InstrumentData {
    let mut data = InstrumentData::from_live(&app.model, &app.history, &app.catalog, &[]);
    if let Some(sim) = step.and_then(|s| app.lesson.as_ref()?.results.runs.get(s)) {
        add_sim(&mut data, sim);
    }
    data
}

/// Add the probe traces of a lesson run that the app recording lacks (the recording keeps every step, a lesson run
/// may keep fewer samples).
pub fn add_sim(data: &mut InstrumentData, sim: &bionet_lesson::SimResults) {
    let have: std::collections::BTreeSet<(String, String)> = data.traces.keys().cloned().collect();
    for p in &sim.probes {
        if have.contains(&(p.pop.clone(), p.state.clone())) {
            continue;
        }
        let (t, y): (Vec<f64>, Vec<f64>) = p.samples.iter().map(|(t, y)| (*t, *y as f64)).unzip();
        data.add_trace(&p.pop, &p.state, p.neuron, t, y);
    }
}

/// Compare the live run with the book's figure, store the fit, open the overlay and report it.
pub fn fit_now(app: &mut BioNetApp, figure: &str, step: Option<&str>) -> bool {
    let Some(fig) = app.tutorial.data.figure(figure).cloned() else { return false };
    let data = run_data(app, step);
    let Some(m) = fit_live(&fig, &data, &read_csv) else { return false };
    if std::env::var_os("BIONET_FIGFIT_LOG").is_some() {
        eprintln!("[figfit] {} {:?}", fig.figure, m);
    }
    let spec = match_instrument(&fig, &m);
    let f = m.fit;
    if !app.instruments.panels.iter().any(|p| p.spec == spec) {
        app.instruments.open(spec);
    }
    app.tutorial.out.push(TutorialOut::FigureReproduced { figure: fig.figure.clone(), passed: f.passed, rmse: Some(f.rmse) });
    app.tutorial.store.figures.insert(fig.figure.clone(), super::progress::FigureResult { passed: f.passed, rmse: Some(f.rmse) });
    app.tutorial.fits.insert(fig.figure.clone(), f);
    let now = app.now_s;
    app.tutorial.debounce.touch(now);
    true
}

/// "Reproduce": run the figure's step in the open lesson, else open the example network, else fit what ran.
pub fn reproduce(app: &mut BioNetApp, figure: &str) {
    let Some(fig) = app.tutorial.data.figure(figure).cloned() else { return };
    if let Some(short) = super::running_tutorial(app) {
        let meta = app.tutorial.data.meta(&short).cloned().unwrap_or_default();
        let base = fig.figure.clone();
        let step = app.lesson.as_ref().and_then(|r| r.lesson.steps.iter().find(|s| meta.steps.get(&s.id).is_some_and(|m| m.figures.iter().any(|f| *f == figure || *f == base))).map(|s| s.id.clone()));
        if let Some(sid) = step {
            app.tutorial.pending_fit_step = Some((sid.clone(), fig.figure.clone()));
            super::apply_actions(app, vec![TutAction::RunStep(sid)]);
            return;
        }
    }
    let cur = app.lesson.as_ref().map(|r| r.lesson.steps[r.current].id.clone());
    if app.history.latest_step.is_some() && fit_now(app, figure, cur.as_deref()) {
        return;
    }
    if let Some(t) = fig.targets.first() {
        let short = super::data::short_id(&t.lesson).to_string();
        if app.tutorial.gated.get(&short).is_some_and(|g| g.lesson.is_some()) && super::running_tutorial(app).as_deref() != Some(short.as_str()) {
            super::open_figure(app, figure);
            app.toast("Here is the lesson step that re-creates this figure. Press Run it again to start it.");
            return;
        }
    }
    match fig.example.clone() {
        Some(ex) => {
            super::apply_actions(app, vec![TutAction::OpenExample(ex)]);
            app.toast("Press Run, then Run it again to compare your curve with the published one.");
        }
        None => app.toast("This figure's experiment arrives in a later update."),
    }
}

/// Write the live series (CSV) and, in builds with headless rendering, a PNG of the comparison.
pub fn save_figure(app: &mut BioNetApp, figure: &str) {
    let Some(fig) = app.tutorial.data.figure(figure).cloned() else { return };
    let Some(dir) = app.paths.docs.clone().map(|d| d.join("figures")) else {
        app.toast("Figures can be saved when BioNet runs with a documents folder.");
        return;
    };
    let cur = app.lesson.as_ref().map(|r| r.lesson.steps[r.current].id.clone());
    let data = run_data(app, cur.as_deref());
    let Some(m) = fit_live(&fig, &data, &read_csv) else {
        app.toast("Run the experiment first, then save the figure.");
        return;
    };
    let (f, csv_path) = (&m.fit, m.csv.clone());
    let Some(tr) = data.trace(&m.pop, &m.state, m.neuron) else { return };
    let stem = format!("fig_{}", fig.figure.replace('.', "_"));
    let mut text = format!("t_ms,{}\n", f.column);
    for (t, y) in tr.t.iter().zip(&tr.y) {
        text.push_str(&format!("{t},{y}\n"));
    }
    let csv_file = dir.join(format!("{stem}.csv"));
    let mut saved = Vec::new();
    if crate::storage::write_atomic(&csv_file, text.as_bytes()).is_ok() {
        saved.push(csv_file.display().to_string());
    }
    #[cfg(feature = "mock")]
    {
        let book = read_csv(&csv_path).and_then(|t| {
            let sc = parse_scaling(&t);
            let c = bionet_analysis::Csv::parse(&t).ok()?;
            let ci = c.column_index(&f.column)?;
            let at = match &m.at {
                Some((col, v)) => Some((c.column_index(col)?, *v)),
                None => None,
            };
            Some(c.rows.iter().filter(|r| at.is_none_or(|(k, v)| (r[k] - v).abs() <= 1e-9 * v.abs().max(1.0))).map(|r| (r[0] * sc.t_scale, r[ci] * sc.y_scale + sc.y_offset)).collect::<Vec<_>>())
        });
        let plot = super::widgets::plot::MiniPlot {
            series: vec![
                super::widgets::plot::Series { label: format!("published curve, Fig {}", fig.figure), points: book.unwrap_or_default(), style: super::widgets::plot::Style::Dashed, color: Some(egui::Color32::WHITE) },
                super::widgets::plot::Series { label: "your run".into(), points: tr.t.iter().copied().zip(tr.y.iter().copied()).collect(), style: super::widgets::plot::Style::Line, color: None },
            ],
            x_label: "time (ms)".into(),
            y_label: f.column.clone(),
            ..Default::default()
        };
        let mut stage = crate::instruments::shots::Stage::new(crate::theme::ThemeChoice::Dark, 800.0, 450.0);
        for _ in 0..2 {
            stage.frame(|ui| {
                let r = ui.max_rect().shrink(8.0);
                plot.paint(ui.painter(), r, &crate::theme::bench(ui.ctx()));
            });
        }
        let png = dir.join(format!("{stem}.png"));
        if crate::storage::write_atomic(&png, &crate::shot::encode_png(&stage.render())).is_ok() {
            saved.push(png.display().to_string());
        }
    }
    let _ = &csv_path;
    app.toast(format!("Saved {}", saved.join(" and ")));
}

/// Figure card (reader and steps). Emits FigureViewed once per lesson view.
pub fn figure_card(ui: &mut Ui, id: &str, fig: Option<&FigureEntry>, fit: Option<&Fit>, step_here: bool, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    widgets::card(ui, |ui| {
        let Some(fig) = fig else {
            ui.label(theme::b(format!("Published figure {id}")));
            ui.label(theme::muted("This figure is not in the course data yet.", &t));
            return;
        };
        ui.horizontal_wrapped(|ui| {
            let (fg, bg) = match fig.mode {
                FigMode::S => (t.success, t.success_soft),
                FigMode::W => (t.info, t.info_soft),
                FigMode::D => (t.text_muted, t.bg_sunken),
            };
            widgets::chip(ui, None, fig.mode.chip_word(), fg, bg).on_hover_text(fig.mode.words());
            ui.label(theme::b(format!("Published figure {}", id)));
            ui.label(theme::muted(format!("(textbook p. {})", fig.page), &t));
        });
        ui.add(egui::Label::new(egui::RichText::new(&fig.caption_summary).size(14.0)).wrap());
        ui.horizontal_wrapped(|ui| match fig.mode {
            FigMode::S => {
                let can = step_here || fig.example.is_some() || !fig.targets.is_empty();
                if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Play), "Run it", can).on_hover_text("Run the experiment behind this figure and lay your curve over the published one.").clicked() {
                    out.push(TutAction::Reproduce(id.to_string()));
                }
                if fit.is_some() && widgets::button_small(ui, Kind::Ghost, None, "Save figure", true).clicked() {
                    out.push(TutAction::SaveFigure(id.to_string()));
                }
                if fig.csv.is_empty() {
                    ui.label(theme::muted(if fig.csv_planned { "Published curve not added yet. You can still run the experiment." } else { "No published curve for this figure." }, &t));
                }
            }
            FigMode::W => {
                ui.label(theme::muted("Open its widget below or in the lesson.", &t));
            }
            FigMode::D => {
                ui.label(theme::muted("A new drawing made for this course. The textbook's own figure is not reproduced here.", &t));
            }
        });
        if let Some(f) = fit {
            ui.add_space(theme::SP_XS);
            widgets::callout(
                ui,
                if f.passed { Status::Pass } else { Status::Warning },
                &if f.passed {
                    format!("Your run matches the published curve ({}). Typical gap (RMSE) {:.2}, largest gap {:.2}, over {} points, in the plot's units.", f.column, f.rmse, f.max_dev, f.n)
                } else {
                    format!("Your run does not match the published curve ({}) yet. Typical gap (RMSE) {:.2}, largest gap {:.2}. Compare the two curves below.", f.column, f.rmse, f.max_dev)
                },
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_header() {
        let s = parse_scaling("# t_unit = s\n# t_scale_to_bionet = 20\n# y_offset: -65\nt,v\n0,0\n");
        assert_eq!((s.t_scale, s.y_scale, s.y_offset), (20.0, 1.0, -65.0));
        assert_eq!(s.t_unit.as_deref(), Some("s"));
        assert_eq!(parse_scaling("t_s,v\n0,1\n").t_scale, 1000.0);
        assert_eq!(parse_scaling("t_ms,v\n").t_scale, 1.0);
    }

    #[test]
    fn fit_identical_and_offset() {
        let t: Vec<f64> = (0..101).map(|k| k as f64 * 0.1).collect();
        let y: Vec<f64> = t.iter().map(|x| (x * 0.5).sin()).collect();
        let f = fit("2.8a", "v", &t, &y, &Scaling::default(), &t, &y, None).unwrap();
        assert!(f.rmse < 1e-12 && f.passed && f.n == 101);
        let y2: Vec<f64> = y.iter().map(|v| v + 1.0).collect();
        let f = fit("2.8a", "v", &t, &y, &Scaling::default(), &t, &y2, None).unwrap();
        assert!((f.rmse - 1.0).abs() < 1e-9 && !f.passed && (f.max_dev - 1.0).abs() < 1e-9);
        // book curve in seconds mapped to ms
        let ts: Vec<f64> = t.iter().map(|x| x / 1000.0).collect();
        let sc = Scaling { t_scale: 1000.0, ..Default::default() };
        assert!(fit("x", "v", &ts, &y, &sc, &t, &y, None).unwrap().rmse < 1e-9);
        assert!(fit("x", "v", &t, &y, &Scaling::default(), &[100.0, 200.0], &[0.0, 0.0], None).is_none());
    }

    #[test]
    fn fit_live_picks_matching_state() {
        let fig = FigureEntry { figure: "4.11".into(), page: 142, csv: vec!["x.csv".into()], ..Default::default() };
        let mut d = InstrumentData::new(0.1);
        let t: Vec<f64> = (0..50).map(|k| k as f64 * 0.1).collect();
        d.add_trace("patch", "v", 0, t.clone(), t.iter().map(|x| -65.0 + x).collect());
        let csv = |_: &str| Some("t_ms,v,m\n0,-65,0\n1,-64,0.1\n2,-63,0.2\n".to_string());
        let m = fit_live(&fig, &d, &csv).unwrap();
        assert_eq!((m.fit.column.as_str(), m.csv.as_str(), m.x_col.as_str(), m.pop.as_str(), m.neuron), ("v", "x.csv", "t_ms", "patch", 0));
        assert!(m.fit.rmse < 1e-9);
        let spec = overlay_instrument(&fig, &m.csv, &m.x_col, &m.fit.column, &m.pop, m.neuron);
        assert_eq!(spec.kind(), "trace");
        // a CSV column mapped to a differently named live state
        let mut fig2 = fig.clone();
        fig2.states.insert("w".into(), "v".into());
        let csv2 = |_: &str| Some("t_ms,w\n0,-65\n1,-64\n".to_string());
        let m = fit_live(&fig2, &d, &csv2).unwrap();
        assert_eq!((m.fit.column.as_str(), m.state.as_str()), ("w", "v"));
        assert!(m.fit.rmse < 1e-9);
    }

    #[test]
    fn fit_live_long_format_per_compartment() {
        let fig = FigureEntry { figure: "5.16".into(), page: 185, csv: vec!["x.csv".into()], ..Default::default() };
        let mut d = InstrumentData::new(0.5);
        let t = vec![0.0, 0.5, 1.0];
        for n in 0..3u32 {
            d.add_trace("axon", "v", n, t.clone(), t.iter().map(|x| -65.0 + 10.0 * n as f64 + x).collect());
        }
        let mut text = String::from("t_ms,x_mm,v\n");
        for tt in &t {
            for n in 0..3 {
                text.push_str(&format!("{tt},{},{}\n", 0.04 * n as f64, -65.0 + 10.0 * n as f64 + tt));
            }
        }
        let m = fit_live(&fig, &d, &|_: &str| Some(text.clone())).unwrap();
        assert!(m.fit.rmse < 1e-9 && m.fit.n == 9, "{m:?}");
        assert_eq!((m.neuron, m.at.as_ref().map(|a| a.0.as_str())), (1, Some("x_mm")));
        assert!((m.at.unwrap().1 - 0.04).abs() < 1e-12);
    }
}
