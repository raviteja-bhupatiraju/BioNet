//! The Sweep tab: a parameter sweep of any group and value of the live network (the f-I instrument's sweep,
//! generalised), with a curve, a table, CSV export and a `bionet-sweep/1` spec for `bionet-cli sweep`.
use super::{ResearchAction, ResearchState};
use crate::app::BioNetApp;
use crate::instruments::spec::SweepMeasure;
use crate::instruments::sweep::{measure_point, SweepJob, SweepRequest};
use crate::instruments::SweepData;
use crate::theme;
use crate::widgets::{self, Kind};

/// One row of the Sweep tab's table: the value, the measured number (None = failed), and why it is empty or zero.
#[derive(Clone, Debug, PartialEq)]
pub struct SweepRow {
    pub x: f64,
    pub y: Option<f64>,
    pub note: String,
}

pub struct SweepForm {
    /// Swept group (display name) and value name.
    pub pop: String,
    pub param: String,
    pub from: f64,
    pub to: f64,
    pub n: usize,
    /// Measured group (display name).
    pub measure_pop: String,
    pub measure: SweepMeasure,
    pub duration_ms: f64,
    pub window_from_ms: f64,
    /// Parallel engine processes (full engine only).
    pub jobs: usize,
    pub job: Option<SweepJob>,
    /// Finished result: per-point runs, and (x, measured y) of each point.
    pub data: Option<SweepData>,
    pub points: Vec<(f64, Option<f64>)>,
    /// (label, measure) of the finished result.
    pub result_label: (String, SweepMeasure),
    /// Measured group of the finished (or running) sweep.
    pub result_pop: String,
    pub error: Option<String>,
    /// Parameter name of the finished (or running) sweep.
    pub result_param: String,
    /// One table row per point, failed points included, sorted by value.
    pub rows: Vec<SweepRow>,
    /// Bumped by every new result (the figure painter caches by it).
    pub rev: u64,
    pub heat: crate::plots::HeatTex,
}

impl Default for SweepForm {
    fn default() -> Self {
        SweepForm {
            pop: String::new(),
            param: String::new(),
            from: 0.0,
            to: 1000.0,
            n: 21,
            measure_pop: String::new(),
            measure: SweepMeasure::Rate,
            duration_ms: 1000.0,
            window_from_ms: 100.0,
            jobs: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 4),
            job: None,
            data: None,
            points: Vec::new(),
            result_label: (String::new(), SweepMeasure::Rate),
            result_pop: String::new(),
            error: None,
            result_param: String::new(),
            rows: Vec::new(),
            rev: 0,
            heat: Default::default(),
        }
    }
}

pub fn measure_label(m: SweepMeasure) -> &'static str {
    m.label()
}

fn measure_column(m: SweepMeasure) -> &'static str {
    match m {
        SweepMeasure::Rate => "rate_hz",
        SweepMeasure::IsiRate => "isi_rate_hz",
        SweepMeasure::Count => "spike_count",
    }
}

impl SweepForm {
    pub fn values(&self) -> Vec<f64> {
        bionet_analysis::linspace(self.from, self.to, self.n)
    }

    /// `x,measure,error` rows of the finished result.
    pub fn csv(&self) -> String {
        let (label, m) = &self.result_label;
        // the CSV header keeps the bare `group.param` name (no unit), as documented in the research guide
        let head = label.split(" (").next().unwrap_or(label);
        let mut s = format!("{head},{},error\n", measure_column(*m));
        let mut rows: Vec<(f64, String, String)> = self.points.iter().map(|(x, y)| (*x, y.map(|v| v.to_string()).unwrap_or_default(), String::new())).collect();
        if let Some(d) = &self.data {
            rows.extend(d.errors.iter().filter(|(x, _)| x.is_finite()).map(|(x, e)| (*x, String::new(), format!("\"{}\"", e.replace('"', "'")))));
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (x, y, e) in rows {
            s.push_str(&format!("{x},{y},{e}\n"));
        }
        s
    }
}

/// A `bionet-sweep/1` spec (the `bionet_host::SweepSpec` layout) for a request: one grid axis.
pub fn sweep_spec_json(req: &SweepRequest) -> serde_json::Value {
    serde_json::json!({
        "format": "bionet-sweep/1",
        "input": { "format": "bionet-run/1", "components": req.components, "network": req.network },
        "duration_ms": req.duration_ms,
        "axes": [ { "target": req.target, "param": req.param, "values": req.values } ],
        "mode": "grid",
        "window_from_ms": req.window_from_ms,
    })
}

impl BioNetApp {
    /// Fill empty or stale form fields from the network (first group, its input current or first live value).
    pub(crate) fn sweep_form_defaults(&mut self) {
        let f = &mut self.research.sweep;
        let names: Vec<String> = self.model.pops.values().map(|p| p.name.clone()).collect();
        if names.is_empty() {
            return;
        }
        if !names.contains(&f.pop) {
            f.pop = self.model.pops.values().find(|p| self.catalog.get(&p.component).is_some_and(|c| c.params.iter().any(|q| q.name == "i_e"))).map_or_else(|| names[0].clone(), |p| p.name.clone());
            f.param.clear();
        }
        if !names.contains(&f.measure_pop) {
            f.measure_pop = f.pop.clone();
        }
        let Some(p) = self.model.pops.values().find(|p| p.name == f.pop) else { return };
        let comp = self.catalog.get(&p.component);
        if !p.params.iter().any(|(n, _)| *n == f.param) {
            let pick = comp.and_then(|c| c.params.iter().find(|q| q.name == "i_e").or_else(|| c.params.iter().find(|q| q.live)).or(c.params.first()));
            if let Some(q) = pick {
                f.param = q.name.clone();
                let (lo, hi) = match (q.name.as_str(), q.min.zip(q.max)) {
                    ("i_e", _) => (0.0, 1000.0),
                    (_, Some(r)) => r,
                    _ => (q.default * 0.5, if q.default == 0.0 { 1.0 } else { q.default * 1.5 }),
                };
                f.from = lo;
                f.to = hi;
            }
        }
    }

    /// The request of the form for the live network.
    pub fn sweep_form_request(&self) -> Result<SweepRequest, String> {
        let f = &self.research.sweep;
        if f.pop.is_empty() || f.param.is_empty() {
            return Err("Choose a group and a value to sweep.".into());
        }
        if f.duration_ms.is_nan() || f.duration_ms <= 0.0 || f.window_from_ms >= f.duration_ms {
            return Err("The measuring window must start before the end of the run.".into());
        }
        crate::instruments::sweep_request(&self.model, &self.catalog, &f.pop, &f.param, f.values(), f.duration_ms, f.window_from_ms.max(0.0), &f.measure_pop)
    }

    /// The `bionet-sweep/1` spec of the form as pretty JSON (also used by File > Export > Sweep spec).
    pub fn sweep_spec_text(&self) -> Result<String, String> {
        let req = self.sweep_form_request()?;
        serde_json::to_string_pretty(&sweep_spec_json(&req)).map_err(|e| e.to_string())
    }

    pub(crate) fn start_sweep(&mut self) {
        if self.research.sweep.job.is_some() {
            return;
        }
        self.sweep_form_defaults();
        let req = match self.sweep_form_request() {
            Ok(r) => r,
            Err(e) => {
                self.research.sweep.error = Some(e);
                return;
            }
        };
        match crate::instruments::pick_sweep_backend(&self.model, &self.catalog, self.engine_name.as_deref(), self.research.sweep.jobs) {
            Ok(be) => {
                let f = &mut self.research.sweep;
                f.error = None;
                f.result_label = (req.label.clone(), f.measure);
                f.result_pop = req.measure_name.clone();
                f.result_param = req.param.clone();
                f.job = Some(SweepJob::start(be, req));
            }
            Err(e) => self.research.sweep.error = Some(e),
        }
    }

    pub(crate) fn poll_sweep(&mut self) {
        let f = &mut self.research.sweep;
        let Some(d) = f.job.as_mut().and_then(|j| j.poll()) else { return };
        f.job = None;
        f.set_result(d);
    }

    /// Sweep tab > Export CSV: the same export window (folder rule, overwrite check, Open folder) as File > Export.
    pub(crate) fn export_sweep_csv(&mut self) {
        self.export(crate::export::ExportKind::SweepCsv);
    }

    /// Sweep tab > Export for the command-line tool: the form must describe a sweep (else its reason shows in the
    /// tab), then the File > Export window for the sweep file, which shows the terminal command.
    pub(crate) fn export_sweep_spec(&mut self) {
        match self.sweep_spec_text() {
            Err(e) => self.research.sweep.error = Some(e),
            Ok(_) => {
                self.research.sweep.error = None;
                self.export(crate::export::ExportKind::SweepSpec);
            }
        }
    }

    /// Sweep tab > Open as instrument: an f-I tab in the bottom panel showing the finished result.
    pub(crate) fn open_sweep_instrument(&mut self) {
        let f = &self.research.sweep;
        let Some(d) = f.data.clone() else { return };
        let mut values: Vec<f64> = f.rows.iter().map(|r| r.x).collect();
        values.dedup();
        let spec = crate::instruments::Instrument::SweepCurve {
            title: None,
            overlays: vec![],
            pop: Some(f.result_pop.clone()),
            name: Some(f.result_param.clone()),
            values: (values.len() >= 2).then_some(values),
            range: None,
            measure: f.result_label.1,
            duration_ms: Some(f.duration_ms),
            window_from_ms: Some(f.window_from_ms),
        };
        let k = self.instruments.open(spec);
        if let Some(p) = self.instruments.panels.get_mut(k.saturating_sub(1)) {
            p.set_sweep(d);
        }
    }
}

/// Why a table cell is empty or zero.
pub fn point_note(m: SweepMeasure, y: Option<f64>) -> String {
    match y {
        None => "the measured group is not in this run".into(),
        Some(0.0) => match m {
            SweepMeasure::IsiRate => "no gaps to measure: fewer than 2 spikes per neuron".into(),
            SweepMeasure::Rate | SweepMeasure::Count => "no spikes in the measuring window".into(),
        },
        Some(_) => String::new(),
    }
}

impl SweepForm {
    pub fn set_result(&mut self, d: SweepData) {
        let (name, m) = (self.result_pop.clone(), self.result_label.1);
        self.points = d.points.iter().map(|(x, run)| (*x, measure_point(run, &name, m, self.window_from_ms))).collect();
        let mut rows: Vec<SweepRow> = self.points.iter().map(|(x, y)| SweepRow { x: *x, y: *y, note: point_note(m, *y) }).collect();
        rows.extend(d.errors.iter().filter(|(x, _)| x.is_finite()).map(|(x, e)| SweepRow { x: *x, y: None, note: format!("failed: {e}") }));
        rows.sort_by(|a, b| a.x.total_cmp(&b.x));
        self.rows = rows;
        if let Some((_, e)) = d.errors.iter().find(|(x, _)| !x.is_finite()) {
            self.error = Some(e.clone());
        }
        self.data = Some(d);
        self.rev += 1;
    }

    /// "8 of 11 points worked. ..." when some points failed or measured nothing.
    pub fn summary(&self) -> Option<String> {
        let ok = self.rows.iter().filter(|r| r.y.is_some()).count();
        (ok < self.rows.len()).then(|| format!("{ok} of {} points worked. The Note column says why the others did not.", self.rows.len()))
    }
}

fn combo(ui: &mut egui::Ui, id: &str, cur: &mut String, opts: &[String]) {
    egui::ComboBox::from_id_salt(id).selected_text(cur.clone()).width(130.0).show_ui(ui, |ui| {
        for o in opts {
            ui.selectable_value(cur, o.clone(), o);
        }
    });
}

/// A combo that stores `name` but shows `label` (options: (name, label)).
fn combo_labeled(ui: &mut egui::Ui, id: &str, cur: &mut String, opts: &[(String, String)]) {
    let shown = opts.iter().find(|(n, _)| n == cur).map_or_else(|| cur.clone(), |(_, l)| l.clone());
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(190.0).show_ui(ui, |ui| {
        for (n, l) in opts {
            ui.selectable_value(cur, n.clone(), l);
        }
    });
}

pub fn sweep_tab_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(6.0);
    ui.label(theme::b("Parameter sweep").size(14.0));
    ui.label(theme::muted("Run the network once per value and plot what you measure. Each run starts fresh.", &t));
    if st.view.pops.is_empty() {
        ui.label(theme::muted("Add a group to the network first.", &t));
        return;
    }
    let names: Vec<String> = st.view.pops.iter().map(|p| p.name.clone()).collect();
    let practice = st.view.sweep_on_practice;
    let f = &mut st.sweep;
    let pop = st.view.pops.iter().find(|p| p.name == f.pop).cloned();
    let params: Vec<(String, String)> = pop.as_ref().map(|p| p.params.iter().map(|(n, _, _)| (n.clone(), p.label_of(n))).collect()).unwrap_or_default();
    let unit = pop.as_ref().map(|p| p.unit_of(&f.param)).unwrap_or_default();
    let suffix = if unit.is_empty() { String::new() } else { format!(" {unit}") };
    egui::Grid::new("research_sweep_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Group to change");
        combo(ui, "sweep_pop", &mut f.pop, &names);
        ui.end_row();
        ui.label("Parameter");
        combo_labeled(ui, "sweep_param", &mut f.param, &params);
        ui.end_row();
        ui.label("From");
        ui.add(egui::DragValue::new(&mut f.from).speed(1.0).suffix(suffix.clone()));
        ui.end_row();
        ui.label("To");
        ui.add(egui::DragValue::new(&mut f.to).speed(1.0).suffix(suffix.clone()));
        ui.end_row();
        ui.label("Points").on_hover_text("How many runs, evenly spaced from From to To.");
        ui.add(egui::DragValue::new(&mut f.n).range(2..=200));
        ui.end_row();
        ui.label("Group to measure");
        combo(ui, "sweep_measure_pop", &mut f.measure_pop, &names);
        ui.end_row();
        ui.label("Measure");
        egui::ComboBox::from_id_salt("sweep_measure").selected_text(f.measure.label()).width(190.0).show_ui(ui, |ui| {
            for m in [SweepMeasure::Rate, SweepMeasure::IsiRate, SweepMeasure::Count] {
                ui.selectable_value(&mut f.measure, m, m.label());
            }
        });
        ui.end_row();
        ui.label("Run length");
        ui.add(egui::DragValue::new(&mut f.duration_ms).range(1.0..=1.0e6).speed(10.0).suffix(" ms"));
        ui.end_row();
        ui.label("Measure from").on_hover_text("Skip the start of each run, while the network settles.");
        ui.add(egui::DragValue::new(&mut f.window_from_ms).range(0.0..=1.0e6).speed(10.0).suffix(" ms"));
        ui.end_row();
        ui.label("Parallel runs").on_hover_text("How many runs go at the same time (full engine only; the built-in engine runs one at a time).");
        ui.add_enabled(!practice, egui::DragValue::new(&mut f.jobs).range(1..=32)).on_disabled_hover_text("The built-in engine runs one point at a time.");
        ui.end_row();
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| match &f.job {
        Some(j) => {
            ui.add(egui::ProgressBar::new(j.done as f32 / j.total.max(1) as f32).desired_width(160.0).text(format!("{}/{} on the {}", j.done, j.total, j.backend)));
        }
        None => {
            if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Play), "Run sweep", true).clicked() {
                st.pending.push(ResearchAction::StartSweep);
            }
            if widgets::button_small(ui, Kind::Ghost, None, "Export for the command-line tool", true)
                .on_hover_text("Save this sweep as a file that the bionet-cli command-line tool can run without the window. A window asks where to save it and shows the command.")
                .clicked()
            {
                st.pending.push(ResearchAction::ExportSweepSpec);
            }
        }
    });
    if let Some(e) = &f.error {
        ui.label(egui::RichText::new(e).color(t.warning));
    }
    let fig = {
        let Some(d) = f.data.as_ref() else { return };
        crate::instruments::compute::sweep_result_figure(d, &f.result_pop, f.result_label.1, f.window_from_ms, "Sweep result")
    };
    ui.add_space(6.0);
    if let Some(s) = f.summary() {
        ui.label(egui::RichText::new(s).color(t.warning));
    }
    let w = ui.available_width().max(200.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 240.0), egui::Sense::hover());
    let b = theme::bench(ui.ctx());
    let fid = ui.scope_id().with("research_sweep_fig");
    let _ = crate::plots::paint_figure(ui, rect, &fig, f.rev, &b, fid, &mut f.heat);
    ui.horizontal(|ui| {
        if widgets::button_small(ui, Kind::Secondary, None, "Export CSV", true).on_hover_text("Save the table as a CSV file. A window asks where to save it.").clicked() {
            st.pending.push(ResearchAction::ExportSweepCsv);
        }
        if widgets::button_small(ui, Kind::Secondary, None, "Open as instrument", true).on_hover_text("Show this result as an f-I curve tab in the bottom panel, drawn like the other instruments.").clicked() {
            st.pending.push(ResearchAction::OpenSweepInstrument);
        }
    });
    let (label, m) = f.result_label.clone();
    egui::Grid::new("research_sweep_table").striped(true).num_columns(3).show(ui, |ui| {
        ui.label(theme::b(&label));
        ui.label(theme::b(m.label()));
        ui.label(theme::b("Note"));
        ui.end_row();
        for r in &f.rows {
            ui.label(super::run::fmt_num(r.x));
            ui.label(r.y.map_or("\u{2013}".to_string(), |v| format!("{v:.3}")));
            ui.label(theme::muted(&r.note, &t));
            ui.end_row();
        }
    });
}
