//! Data export from the app (WP-B): spikes and traces as CSV, the run result as bionet-cli JSON, `bionet-run/1`
//! inputs and `bionet-sweep/1` specs for bionet-cli, the Sweep tab's result table, each with a `.run.json` sidecar (`runmeta`).
//!
//! The CSV layouts and the JSON shapes are those of `bionet-host` (`export.rs`, `record.rs`, `sweep.rs`), so
//! `bionet-cli export`, `bionet-cli run/sweep` and analysis scripts read the files unchanged. The structs below
//! mirror the host's field order, which makes `input_hash`/`content_hash` identical to the host's (tested with the
//! `julia` feature, which links `bionet-host`). Populations and projections are named by their document ids (the
//! ids in the saved file), never by engine ids such as `p1`.
use crate::app::BioNetApp;
use crate::ids::{NeuronRef, PopId, ProjId};
use crate::recording::{SimHistory, Trace};
use crate::runmeta::{now_timestamp, sidecar_path, RunMeta, RUN_META_FORMAT};
use crate::widgets::{self, Kind};
use bionet_core::ir::ComponentIr;
use bionet_proto::NetworkSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// File > Export entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    /// `pop,neuron,step,t_ms` (Ctrl+E).
    SpikesCsv,
    /// Wide `step,t_ms,pop.state[n]`.
    TracesCsv,
    /// Run result as bionet-cli JSON.
    RunResult,
    /// `bionet-run/1` batch-run input for bionet-cli.
    RunInput,
    /// `bionet-sweep/1` sweep spec for bionet-cli.
    SweepSpec,
    /// The Sweep tab's result table, `<group>.<param>,<measure>,error`.
    SweepCsv,
}

impl ExportKind {
    pub fn title(self) -> &'static str {
        match self {
            ExportKind::SpikesCsv => "Export spikes as CSV",
            ExportKind::TracesCsv => "Export traces as CSV",
            ExportKind::RunResult => "Export run result for the command-line tool (JSON)",
            ExportKind::RunInput => "Export batch-run file for the command-line tool",
            ExportKind::SweepSpec => "Export sweep file for the command-line tool",
            ExportKind::SweepCsv => "Export sweep results as CSV",
        }
    }
    /// Default file-name suffix after the document slug.
    pub fn suffix(self) -> &'static str {
        match self {
            ExportKind::SpikesCsv => "spikes.csv",
            ExportKind::TracesCsv => "traces.csv",
            ExportKind::RunResult => "result.json",
            ExportKind::RunInput => "input.json",
            ExportKind::SweepSpec => "sweep.json",
            ExportKind::SweepCsv => "sweep.csv",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            ExportKind::SpikesCsv => "spikes_csv",
            ExportKind::TracesCsv => "traces_csv",
            ExportKind::RunResult => "run_result",
            ExportKind::RunInput => "run_input",
            ExportKind::SweepSpec => "sweep_spec",
            ExportKind::SweepCsv => "sweep_csv",
        }
    }
    fn needs_recording(self) -> bool {
        matches!(self, ExportKind::SpikesCsv | ExportKind::TracesCsv | ExportKind::RunResult)
    }
}

// ---- file shapes (field order = bionet-host's) ----

/// = `bionet_host::PopSpikes`: parallel arrays sorted by (step, neuron).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopSpikesOut {
    pub pop: String,
    pub size: u32,
    pub steps: Vec<u64>,
    pub neurons: Vec<u32>,
}

/// = `bionet_host::ProbeTrace`: one row of `neurons.len()` values per step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraceOut {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
    pub steps: Vec<u64>,
    pub values: Vec<Vec<f32>>,
}

/// = `bionet_host::ProtocolStep`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProtocolStepOut {
    pub at_ms: f64,
    pub target: String,
    pub name: String,
    pub value: f64,
}

/// = `bionet_host::ProbeSpec`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProbeSpecOut {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
}

/// = `bionet_host::RunInput` ("bionet-run/1").
#[derive(Clone, Debug, Serialize)]
pub struct RunInputOut {
    pub format: String,
    pub components: Vec<ComponentIr>,
    pub network: NetworkSpec,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub protocol: Vec<ProtocolStepOut>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<ProbeSpecOut>,
}

impl RunInputOut {
    /// = `RunInput::input_hash`.
    pub fn input_hash(&self) -> String {
        hash_string(&serde_json::to_vec(self).unwrap_or_default())
    }
}

/// = `bionet_host::RunResult` ("bionet-result/1").
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunResultOut {
    pub format: String,
    pub engine: String,
    pub engine_version: String,
    pub protocol: u32,
    pub host_version: String,
    pub seed: u64,
    pub dt_ms: f64,
    pub steps: u64,
    pub input_hash: String,
    pub content_hash: String,
    pub restarts: u32,
    pub replay_divergences: u64,
    pub total_spikes: u64,
    pub spikes: Vec<PopSpikesOut>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<TraceOut>,
}

#[derive(Serialize)]
struct HashedContent<'a> {
    format: &'a str,
    input_hash: &'a str,
    seed: u64,
    dt_ms: f64,
    steps: u64,
    spikes: &'a [PopSpikesOut],
    #[serde(skip_serializing_if = "no_traces")]
    probes: &'a [TraceOut],
}

fn no_traces(p: &&[TraceOut]) -> bool {
    p.is_empty()
}

/// = `bionet_host::step_at`: `(at_ms / dt_ms).round()`, negative or NaN -> 0.
pub fn step_at(at_ms: f64, dt_ms: f64) -> u64 {
    let k = (at_ms / dt_ms).round();
    if k.is_finite() && k > 0.0 {
        k as u64
    } else {
        0
    }
}

/// = `RunResult::compute_content_hash_full`.
pub fn content_hash(input_hash: &str, seed: u64, dt_ms: f64, steps: u64, spikes: &[PopSpikesOut], probes: &[TraceOut]) -> String {
    let c = HashedContent { format: "bionet-content/1", input_hash, seed, dt_ms, steps, spikes, probes };
    hash_string(&serde_json::to_vec(&c).unwrap_or_default())
}

/// = `bionet_host::SweepAxis`. `target` is "network", "protocol[i]", or a population/projection id (document id;
/// engine ids like `p1`/`j1` are translated on export).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SweepAxisOut {
    pub target: String,
    pub param: String,
    pub values: Vec<f64>,
}

/// = `bionet_host::SweepSpec` ("bionet-sweep/1").
#[derive(Clone, Debug, Serialize)]
pub struct SweepSpecOut {
    pub format: String,
    pub input: RunInputOut,
    pub duration_ms: f64,
    pub axes: Vec<SweepAxisOut>,
    /// "grid" or "zip".
    pub mode: String,
    pub window_from_ms: f64,
}

/// An explicit sweep for File > Export > Sweep spec. Without it the export writes the Sweep tab's spec
/// (`sweep_spec_text`), or a 5-seed repeat of the current network (`default_sweep`) when the tab has none.
#[derive(Clone, Debug, PartialEq)]
pub struct SweepExport {
    pub axes: Vec<SweepAxisOut>,
    pub duration_ms: f64,
    pub window_from_ms: f64,
    pub zip: bool,
}

/// `"sha256:<64 hex>"` (= `bionet_host::sha256::hash_string`).
fn hash_string(data: &[u8]) -> String {
    bionet_doc::sha256_hex(data)
}

// ---- pure writers ----

/// Spikes per population (in `pops` order), sorted by (step, neuron). `pops` = (app id, document id, size).
pub fn pop_spikes(h: &SimHistory, pops: &[(PopId, String, u32)]) -> Vec<PopSpikesOut> {
    let mut per: BTreeMap<PopId, Vec<(u64, u32)>> = BTreeMap::new();
    for s in &h.spikes {
        per.entry(s.pop).or_default().push((s.step, s.idx));
    }
    pops.iter()
        .map(|(id, doc, size)| {
            let mut v = per.remove(id).unwrap_or_default();
            v.sort_unstable();
            v.dedup();
            PopSpikesOut { pop: doc.clone(), size: *size, steps: v.iter().map(|x| x.0).collect(), neurons: v.iter().map(|x| x.1).collect() }
        })
        .collect()
}

/// Same text as `bionet_host::export::spikes_to_csv`.
pub fn spikes_to_csv(spikes: &[PopSpikesOut], dt_ms: f64) -> String {
    let mut out = String::from("pop,neuron,step,t_ms\n");
    for p in spikes {
        for (&k, &n) in p.steps.iter().zip(&p.neurons) {
            out.push_str(&format!("{},{},{},{}\n", p.pop, n, k, k as f64 * dt_ms));
        }
    }
    out
}

/// One trace per population: the neurons recorded at exactly the same steps as the most recently recorded one
/// (the current probe set). Neurons recorded at other steps (an earlier probe set) are left out, because the wide
/// CSV needs one complete row per step for each `pop.state`; the second value counts them.
/// `pops` = (app id, document id, probed state).
pub fn trace_groups(h: &SimHistory, pops: &[(PopId, String, String)]) -> (Vec<TraceOut>, usize) {
    let mut out = Vec::new();
    let mut left_out = 0;
    for (id, doc, state) in pops {
        let lo = NeuronRef { pop: *id, index: 0 };
        let hi = NeuronRef { pop: *id, index: u32::MAX };
        let ts: Vec<(u32, &Trace)> = h.traces.range(lo..=hi).filter(|(_, t)| !t.steps.is_empty()).map(|(n, t)| (n.index, t)).collect();
        // groups of identical step sequences; pick the one whose last step is newest, then the biggest
        let mut groups: Vec<(&Trace, Vec<u32>)> = Vec::new();
        for (n, t) in &ts {
            match groups.iter_mut().find(|(g, _)| g.steps == t.steps) {
                Some((_, ns)) => ns.push(*n),
                None => groups.push((t, vec![*n])),
            }
        }
        let Some((best, neurons)) = groups.into_iter().max_by_key(|(t, ns)| (t.steps.back().copied(), ns.len())) else { continue };
        left_out += ts.len() - neurons.len();
        let cols: Vec<&Trace> = neurons.iter().map(|n| ts.iter().find(|(m, _)| m == n).map(|x| x.1).unwrap_or(best)).collect();
        let values = (0..best.steps.len()).map(|r| cols.iter().map(|t| t.values.get(r).copied().unwrap_or(f32::NAN)).collect()).collect();
        out.push(TraceOut { pop: doc.clone(), state: state.clone(), neurons, steps: best.steps.iter().copied().collect(), values });
    }
    (out, left_out)
}

/// Same text as `bionet_host::export::probes_to_csv`.
pub fn traces_to_csv(traces: &[TraceOut], dt_ms: f64) -> String {
    let mut header = String::from("step,t_ms");
    let mut cols = 0usize;
    for t in traces {
        for &n in &t.neurons {
            header.push_str(&format!(",{}.{}[{}]", t.pop, t.state, n));
            cols += 1;
        }
    }
    let mut rows: BTreeMap<u64, Vec<Option<f32>>> = BTreeMap::new();
    let mut base = 0usize;
    for t in traces {
        for (k, vals) in t.steps.iter().zip(&t.values) {
            let row = rows.entry(*k).or_insert_with(|| vec![None; cols]);
            for (c, v) in vals.iter().take(t.neurons.len()).enumerate() {
                row[base + c] = Some(*v);
            }
        }
        base += t.neurons.len();
    }
    let mut out = header;
    out.push('\n');
    for (k, row) in rows {
        out.push_str(&format!("{},{}", k, k as f64 * dt_ms));
        for cell in row {
            out.push(',');
            if let Some(v) = cell {
                out.push_str(&v.to_string());
            }
        }
        out.push('\n');
    }
    out
}

/// Quote an argument for a shell command line when it contains spaces or quotes.
fn shell_arg(p: &Path) -> String {
    let s = p.display().to_string();
    if s.is_empty() || s.chars().any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '&' | ';' | '(' | ')')) {
        format!("\"{}\"", s.replace('"', "\\\""))
    } else {
        s
    }
}

/// Replace the export suffix (`.input.json`, `.sweep.json`, or the last extension) of `p` with `suffix`.
fn sibling(p: &Path, from: &str, suffix: &str) -> PathBuf {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let stem = name.strip_suffix(&format!(".{from}")).or_else(|| name.rsplit_once('.').map(|x| x.0)).unwrap_or(&name).to_string();
    p.with_file_name(format!("{stem}.{suffix}"))
}

/// `bionet-cli run <input> --steps N --out <stem>.result.json`
pub fn run_command(input: &Path, steps: u64) -> String {
    format!("bionet-cli run {} --steps {steps} --out {}", shell_arg(input), shell_arg(&sibling(input, "input.json", "result.json")))
}

/// `bionet-cli sweep <spec> --out <stem>.summary.json --csv <stem>.summary.csv --jobs N` (N = the Sweep tab's
/// Parallel runs, at least 1). The one command for a sweep file, from the Sweep tab and from File > Export.
pub fn sweep_command(spec: &Path, jobs: usize) -> String {
    format!(
        "bionet-cli sweep {} --out {} --csv {} --jobs {}",
        shell_arg(spec),
        shell_arg(&sibling(spec, "sweep.json", "summary.json")),
        shell_arg(&sibling(spec, "sweep.json", "summary.csv")),
        jobs.max(1)
    )
}

/// The files a command of an export of `kind` saved at `path` writes (empty for files that are not commands).
pub fn command_outputs(kind: ExportKind, path: &Path) -> Vec<PathBuf> {
    match kind {
        ExportKind::RunInput => vec![sibling(path, "input.json", "result.json")],
        ExportKind::SweepSpec => vec![sibling(path, "sweep.json", "summary.json"), sibling(path, "sweep.json", "summary.csv")],
        _ => Vec::new(),
    }
}

/// The text over a bionet-cli command: where to type it, from which folder, and what it writes.
pub fn cli_hint(engine_root: Option<&Path>, outputs: &[PathBuf]) -> Vec<String> {
    let mut v = vec!["This command is for a terminal window (PowerShell on Windows), not for BioNet.".to_string()];
    match engine_root {
        Some(r) => {
            v.push(format!("Open a terminal in the BioNet folder, {}, and paste the command.", r.display()));
            v.push("In PowerShell, type .\\ in front of bionet-cli (.\\bionet-cli ...).".to_string());
        }
        None => v.push("It needs BioNet's full engine, which was not found on this computer. Add --mock at the end to check the file without running a simulation.".to_string()),
    }
    if !outputs.is_empty() {
        v.push(format!("It writes {}.", outputs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" and ")));
    }
    v
}

/// The typed path as an absolute path (relative paths are taken from the current folder), so commands and the
/// "Saved" line name the real place.
pub fn resolve_export_path(text: &str) -> PathBuf {
    let p = PathBuf::from(text.trim());
    std::path::absolute(&p).unwrap_or(p)
}

/// `path_text` with its folder replaced by `dir` (the file name is kept; "export" when there is none).
pub fn with_folder(path_text: &str, dir: &Path) -> String {
    let name = Path::new(path_text.trim()).file_name().map(|n| n.to_os_string()).unwrap_or_else(|| "export".into());
    dir.join(name).display().to_string()
}

/// The folder the folder browser starts in: the nearest existing folder of the typed path, else the current folder.
pub fn start_folder(path_text: &str) -> PathBuf {
    Path::new(path_text.trim())
        .parent()
        .and_then(|p| p.ancestors().find(|a| a.is_dir()))
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

/// The in-window folder browser of the export window (there is no system file dialog): one folder and its
/// sub-folders, read when the folder changes.
#[derive(Clone, Debug, PartialEq)]
pub struct FolderBrowse {
    pub dir: PathBuf,
    pub subdirs: Vec<PathBuf>,
}

impl FolderBrowse {
    pub fn open(dir: PathBuf) -> Self {
        let mut b = FolderBrowse { dir: PathBuf::new(), subdirs: Vec::new() };
        b.go(dir);
        b
    }
    /// Show `dir`: its visible sub-folders, sorted, at most 500.
    pub fn go(&mut self, dir: PathBuf) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'))).collect())
            .unwrap_or_default();
        v.sort();
        v.truncate(500);
        self.subdirs = v;
        self.dir = dir;
    }
    pub fn up(&mut self) {
        if let Some(p) = self.dir.parent().map(Path::to_path_buf) {
            self.go(p);
        }
    }
}

/// Draw the folder browser; returns the folder the student chose with "Use this folder".
fn folder_browse_ui(ui: &mut egui::Ui, b: &mut FolderBrowse) -> Option<PathBuf> {
    let mut chosen = None;
    let mut go: Option<PathBuf> = None;
    ui.group(|ui| {
        ui.weak(format!("Folder: {}", b.dir.display()));
        ui.horizontal(|ui| {
            if widgets::button_small(ui, Kind::Ghost, None, "Up one folder", b.dir.parent().is_some()).clicked() {
                go = b.dir.parent().map(Path::to_path_buf);
            }
            if widgets::button_small(ui, Kind::Primary, None, "Use this folder", true).clicked() {
                chosen = Some(b.dir.clone());
            }
        });
        egui::ScrollArea::vertical().id_salt("export_folder_browse").max_height(180.0).show(ui, |ui| {
            if b.subdirs.is_empty() {
                ui.weak("No folders inside this one.");
            }
            for d in &b.subdirs {
                let name = d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                if ui.button(format!("{name}/")).on_hover_text("Open this folder").clicked() {
                    go = Some(d.clone());
                }
            }
        });
    });
    if let Some(p) = go {
        b.go(p);
    }
    chosen
}

// ---- app side ----

/// Everything one export writes (before it is written).
#[derive(Clone, Debug)]
pub struct Exported {
    pub bytes: Vec<u8>,
    pub meta: RunMeta,
    pub command: Option<String>,
    /// Extra line for the user (e.g. neurons left out of the trace CSV).
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportDone {
    pub path: PathBuf,
    pub sidecar: PathBuf,
    pub command: Option<String>,
    pub note: Option<String>,
    /// The BioNet folder the command must run in (None when the full engine was not found).
    pub engine_root: Option<PathBuf>,
    /// Files the command writes.
    pub outputs: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportWindow {
    pub kind: ExportKind,
    pub path_text: String,
    pub confirm_overwrite: bool,
    pub done: Option<ExportDone>,
    pub error: Option<String>,
    pub browse: Option<FolderBrowse>,
}

/// Export state kept on the app (`app.export_ui`).
#[derive(Clone, Debug, Default)]
pub struct ExportUi {
    pub window: Option<ExportWindow>,
    /// Explicit sweep for File > Export > Sweep spec (overrides the Sweep tab's form).
    pub sweep: Option<SweepExport>,
}

/// Document-id view of the current model.
struct Ids {
    doc: bionet_doc::Document,
    pops: BTreeMap<PopId, String>,
    projs: BTreeMap<ProjId, String>,
}

impl BioNetApp {
    pub(crate) fn recording_input_hash(&self) -> String {
        let (doc, _, pops, projs) = crate::docio::model_to_document(&self.model, &self.catalog, &self.view, &self.doc.title, &self.doc.extras);
        self.run_input_out(&Ids { doc, pops, projs }).input_hash()
    }

    fn recorded_pops(&self, ids: &Ids) -> Vec<(PopId, String, u32)> {
        match &self.recording_origin {
            Some(origin) => origin.model.pops.values().map(|p| (p.id, p.doc_id.clone().unwrap_or_else(|| p.id.engine_id()), p.size)).collect(),
            None => self.model.pops.values().filter_map(|p| ids.pops.get(&p.id).map(|id| (p.id, id.clone(), p.size))).collect(),
        }
    }

    fn recorded_state(&self, pop: PopId) -> String {
        self.recording_origin.as_ref().and_then(|o| o.states.get(&pop)).cloned().unwrap_or_else(|| self.probed_state(pop))
    }

    fn run_result_out(&self, ids: &Ids) -> (RunResultOut, usize) {
        let origin = self.recording_origin.as_ref();
        let input_hash = origin.map_or_else(|| self.run_input_out(ids).input_hash(), |o| o.metadata.input_hash.clone());
        let seed = origin.map_or(self.model.seed, |o| o.metadata.seed);
        let pops = self.recorded_pops(ids);
        let trace_pops: Vec<_> = pops.iter().map(|(p, id, _)| (*p, id.clone(), self.recorded_state(*p))).collect();
        let spikes = pop_spikes(&self.history, &pops);
        let (probes, left) = trace_groups(&self.history, &trace_pops);
        let steps = self.history.latest_step.unwrap_or(0);
        let result = RunResultOut {
            format: "bionet-result/1".into(),
            engine: origin.map_or_else(|| self.engine_name.clone().unwrap_or_else(|| "unknown".into()), |o| o.metadata.engine.clone()),
            engine_version: origin.map_or_else(|| self.engine_version.clone().unwrap_or_default(), |o| o.metadata.engine_version.clone()),
            protocol: bionet_proto::PROTOCOL_VERSION,
            host_version: format!("bionet-app {}", env!("CARGO_PKG_VERSION")),
            seed,
            dt_ms: self.history.dt_ms,
            steps,
            content_hash: content_hash(&input_hash, seed, self.history.dt_ms, steps, &spikes, &probes),
            input_hash,
            restarts: 0,
            replay_divergences: 0,
            total_spikes: spikes.iter().map(|p| u64::try_from(p.steps.len()).unwrap_or(u64::MAX)).sum(),
            spikes,
            probes,
        };
        (result, left)
    }

    /// File > Export: open the export window (or say why there is nothing to export).
    pub fn export(&mut self, kind: ExportKind) {
        if let Some(why) = self.export_blocker(kind) {
            self.toast(why);
            return;
        }
        let path = self.default_export_path(kind);
        self.export_ui.window = Some(ExportWindow { kind, path_text: path.display().to_string(), confirm_overwrite: false, done: None, error: None, browse: None });
    }

    fn export_blocker(&self, kind: ExportKind) -> Option<&'static str> {
        if self.model.pops.is_empty() {
            return Some("Nothing to export: the network is empty");
        }
        if kind.needs_recording() && self.history.latest_step.is_none() {
            return Some("Nothing recorded yet: build and run the network first");
        }
        if kind == ExportKind::TracesCsv && self.history.traces.values().all(|t| t.steps.is_empty()) {
            return Some("No traces recorded: click a neuron to record its trace, then run");
        }
        if kind == ExportKind::SweepCsv && self.research.sweep.data.is_none() {
            return Some("Nothing to export yet: press Run sweep in the Sweep tab first");
        }
        None
    }

    /// `<stem>.<suffix>` next to the saved document (stem = its file name without `.bionet.json`), else in
    /// `<docs>/exports/` with the title slug, else in the current folder.
    pub fn default_export_path(&self, kind: ExportKind) -> PathBuf {
        let saved = self.doc.path.as_ref().and_then(|p| {
            let name = p.file_name()?.to_string_lossy().into_owned();
            Some((p.parent()?.to_path_buf(), name.strip_suffix(".bionet.json").unwrap_or(&name).to_string()))
        });
        let (dir, stem) = saved.unwrap_or_else(|| {
            let dir = self.paths.docs.as_ref().map_or_else(|| PathBuf::from("."), |d| d.join("exports"));
            (dir, bionet_doc::slugify(&self.doc.title, "network"))
        });
        dir.join(format!("{stem}.{}", kind.suffix()))
    }

    /// Document ids for every population/projection (stored back into `doc_id`, like Save does, so later saves
    /// and exports agree).
    fn export_ids(&mut self) -> Ids {
        self.finish_tidy();
        let (doc, _, pops, projs) =
            crate::docio::model_to_document(&self.model, &self.catalog, &self.view, &self.doc.title, &self.doc.extras);
        for (p, id) in &pops {
            if let Some(pop) = self.model.pops.get_mut(p) {
                pop.doc_id = Some(id.clone());
            }
        }
        for (j, id) in &projs {
            if let Some(proj) = self.model.projs.get_mut(j) {
                proj.doc_id = Some(id.clone());
            }
        }
        Ids { doc, pops, projs }
    }

    /// Probed state of a population: the live probe's state, else the component's first probe state, else "v".
    pub(crate) fn probed_state(&self, pop: PopId) -> String {
        let prefix = format!("{}.", pop.engine_id());
        if let Some(k) = self.probe_layout.iter().find(|(_, (p, _))| *p == pop).map(|(k, _)| k) {
            if let Some(s) = k.strip_prefix(&prefix) {
                return s.to_string();
            }
        }
        self.model
            .pops
            .get(&pop)
            .and_then(|p| self.catalog.first_probe_state(&p.component))
            .unwrap_or("v")
            .to_string()
    }

    /// The current network as a `bionet-run/1` input, with document ids, the catalog components in use, the
    /// document protocol and the current probes.
    fn run_input_out(&self, ids: &Ids) -> RunInputOut {
        let mut net = self.model.to_spec();
        let pop_of = |e: &str| PopId::from_engine(e).and_then(|p| ids.pops.get(&p)).cloned().unwrap_or_else(|| e.to_string());
        let proj_of = |e: &str| ProjId::from_engine(e).and_then(|p| ids.projs.get(&p)).cloned().unwrap_or_else(|| e.to_string());
        for p in &mut net.pops {
            p.id = pop_of(&p.id);
        }
        for j in &mut net.projs {
            j.id = proj_of(&j.id);
            j.pre = pop_of(&j.pre);
            j.post = pop_of(&j.post);
        }
        let mut comp_ids: Vec<&str> = net.pops.iter().map(|p| p.component.as_str()).chain(net.projs.iter().map(|j| j.synapse.as_str())).collect();
        comp_ids.sort_unstable();
        comp_ids.dedup();
        let components: Vec<ComponentIr> = comp_ids.iter().filter_map(|c| self.catalog.get(c).cloned()).collect();
        let is_target = |id: &str| net.pops.iter().any(|p| p.id == id) || net.projs.iter().any(|j| j.id == id);
        let protocol = self
            .doc
            .extras
            .protocol
            .steps
            .iter()
            .filter_map(|s| match &s.action {
                bionet_doc::ProtocolAction::SetParam { node, name, value } => (is_target(node) && s.at_ms.is_finite() && s.at_ms >= 0.0)
                    .then(|| ProtocolStepOut { at_ms: s.at_ms, target: node.clone(), name: name.clone(), value: *value }),
            })
            .collect();
        let probes = self
            .probe_layout
            .iter()
            .filter_map(|(k, (pop, neurons))| {
                let state = k.split_once('.')?.1.to_string();
                if neurons.is_empty() || state.is_empty() {
                    return None;
                }
                Some(ProbeSpecOut { pop: ids.pops.get(pop)?.clone(), state, neurons: neurons.clone() })
            })
            .collect();
        RunInputOut { format: "bionet-run/1".into(), components, network: net, protocol, probes }
    }

    /// A seed repeat: 5 runs of the current network with seeds seed..seed+4 over the protocol duration.
    pub fn default_sweep(&self) -> SweepExport {
        let s0 = if self.model.seed + 4 <= 1 << 53 { self.model.seed } else { 1 };
        SweepExport {
            axes: vec![SweepAxisOut { target: "network".into(), param: "seed".into(), values: (0..5).map(|i| (s0 + i) as f64).collect() }],
            duration_ms: self.run_duration_ms(),
            window_from_ms: 0.0,
            zip: false,
        }
    }

    /// Protocol duration of the document (the Setup tab's "duration"), ms.
    pub fn run_duration_ms(&self) -> f64 {
        let d = self.doc.extras.protocol.duration_ms;
        if d.is_finite() && d > 0.0 {
            d
        } else {
            1000.0
        }
    }

    fn sweep_spec_out(&self, ids: &Ids, req: &SweepExport) -> SweepSpecOut {
        let target = |t: &str| {
            PopId::from_engine(t)
                .and_then(|p| ids.pops.get(&p))
                .or_else(|| ProjId::from_engine(t).and_then(|j| ids.projs.get(&j)))
                .cloned()
                .unwrap_or_else(|| t.to_string())
        };
        SweepSpecOut {
            format: "bionet-sweep/1".into(),
            input: self.run_input_out(ids),
            duration_ms: req.duration_ms,
            axes: req.axes.iter().map(|a| SweepAxisOut { target: target(&a.target), ..a.clone() }).collect(),
            mode: if req.zip { "zip" } else { "grid" }.into(),
            window_from_ms: req.window_from_ms,
        }
    }

    fn run_meta(&self, kind: ExportKind, file: &str, doc: &bionet_doc::Document, input_hash: Option<String>, command: Option<String>) -> RunMeta {
        let steps = self.history.latest_step.unwrap_or(0);
        let origin = matches!(kind, ExportKind::RunResult | ExportKind::SpikesCsv | ExportKind::TracesCsv).then_some(self.recording_origin.as_ref()).flatten();
        let dt = origin.map_or(self.model.dt_ms, |o| o.metadata.dt_ms);
        RunMeta {
            format: RUN_META_FORMAT.into(),
            file: file.into(),
            kind: kind.key().into(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            engine: origin.map_or_else(|| self.engine_name.clone().unwrap_or_else(|| "unknown".into()), |o| o.metadata.engine.clone()),
            engine_version: origin.map_or_else(|| self.engine_version.clone().unwrap_or_default(), |o| o.metadata.engine_version.clone()),
            backend: origin.map_or_else(|| self.settings.backend.env_value().unwrap_or("auto").into(), |o| o.backend.clone()),
            title: origin.map_or_else(|| self.doc.title.clone(), |o| o.network.meta.title.clone()),
            seed: origin.map_or(self.model.seed, |o| o.metadata.seed),
            dt_ms: dt,
            steps,
            t_ms: steps as f64 * dt,
            document_hash: hash_string(origin.map_or(doc, |o| &o.network).to_json().as_bytes()),
            input_hash,
            neurons: self.last_built.map(|b| b.neurons),
            synapses: self.last_built.map(|b| b.synapses),
            bytes: self.last_built.map(|b| b.bytes),
            timestamp: now_timestamp(),
            truncated: self.history.truncated(),
            spikes_dropped: self.history.spikes_dropped,
            samples_dropped: self.history.samples_dropped,
            cli_command: command,
        }
    }

    /// Build the bytes, sidecar and command of an export to `path` (nothing is written).
    pub fn export_bytes(&mut self, kind: ExportKind, path: &Path) -> Exported {
        let ids = self.export_ids();
        let jobs = self.research.sweep.jobs;
        let dt = self.history.dt_ms;
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let pops = self.recorded_pops(&ids);
        let trace_pops: Vec<(PopId, String, String)> = pops.iter().map(|(p, d, _)| (*p, d.clone(), self.recorded_state(*p))).collect();
        let left_note = |n: usize| (n > 0).then(|| format!("{n} older voltage trace(s), recorded from a different set of neurons, were left out"));
        let (bytes, input_hash, command, note) = match kind {
            ExportKind::SpikesCsv => (spikes_to_csv(&pop_spikes(&self.history, &pops), dt).into_bytes(), None, None, None),
            ExportKind::TracesCsv => {
                let (t, left) = trace_groups(&self.history, &trace_pops);
                (traces_to_csv(&t, dt).into_bytes(), None, None, left_note(left))
            }
            ExportKind::RunResult => {
                let (r, left) = self.run_result_out(&ids);
                let ih = r.input_hash.clone();
                let mut v = serde_json::to_vec_pretty(&r).unwrap_or_default();
                v.push(b'\n');
                (v, Some(ih), None, left_note(left))
            }
            ExportKind::RunInput => {
                let input = self.run_input_out(&ids);
                let ih = input.input_hash();
                let steps = step_at(self.run_duration_ms(), dt);
                let mut v = serde_json::to_vec_pretty(&input).unwrap_or_default();
                v.push(b'\n');
                (v, Some(ih), Some(run_command(path, steps)), None)
            }
            ExportKind::SweepSpec => {
                // Same file as the Sweep tab's "Export for the command-line tool" (WP-C), unless a caller set an explicit request;
                // a seed repeat when the Sweep form cannot describe a sweep of this network.
                let tab = if self.export_ui.sweep.is_none() {
                    self.sweep_form_defaults();
                    self.sweep_spec_text()
                } else {
                    Err(String::new())
                };
                match tab {
                    Ok(text) => (format!("{text}\n").into_bytes(), None, Some(sweep_command(path, jobs)), None),
                    Err(why) => {
                        let req = self.export_ui.sweep.clone().unwrap_or_else(|| self.default_sweep());
                        let spec = self.sweep_spec_out(&ids, &req);
                        let ih = spec.input.input_hash();
                        let mut v = serde_json::to_vec_pretty(&spec).unwrap_or_default();
                        v.push(b'\n');
                        let note = (!why.is_empty()).then(|| format!("{why} This spec repeats the run with 5 seeds instead."));
                        (v, Some(ih), Some(sweep_command(path, jobs)), note)
                    }
                }
            }
            ExportKind::SweepCsv => (self.research.sweep.csv().into_bytes(), None, None, None),
        };
        let meta = self.run_meta(kind, &file, &ids.doc, input_hash, command.clone());
        Exported { bytes, meta, command, note }
    }

    /// Write an export and its `.run.json` sidecar to `path`.
    pub fn export_to(&mut self, kind: ExportKind, path: &Path) -> Result<ExportDone, String> {
        let e = self.export_bytes(kind, path);
        let sidecar = sidecar_path(path);
        crate::storage::write_atomic(path, &e.bytes).map_err(|err| format!("Could not write {}: {err}. Choose another folder above and press Export again.", path.display()))?;
        crate::storage::write_atomic(&sidecar, &e.meta.to_json_bytes()).map_err(|err| format!("Could not write {}: {err}. Choose another folder above and press Export again.", sidecar.display()))?;
        #[cfg(feature = "julia")]
        let engine_root = if e.command.is_some() { crate::hostclient::locate_engine_root() } else { None };
        #[cfg(not(feature = "julia"))]
        let engine_root: Option<PathBuf> = None;
        if kind == ExportKind::RunResult && e.note.is_none() && self.history.dt_ms == self.model.dt_ms
            && self.history.spikes.iter().all(|s| self.model.pops.get(&s.pop).is_some_and(|p| s.idx < p.size))
            && self.history.traces.keys().all(|n| self.model.pops.get(&n.pop).is_some_and(|p| n.index < p.size)) {
            self.doc.recordings_dirty = false;
        }
        Ok(ExportDone { path: path.to_path_buf(), sidecar, command: e.command, note: e.note, engine_root, outputs: command_outputs(kind, path) })
    }

    /// The export window: full path with folder shortcuts and an in-window folder browser, the overwrite check,
    /// then the result with Open folder / Copy path and, for command-line files, where and how to run the command.
    pub fn export_window_ui(&mut self, ctx: &egui::Context) {
        let Some(mut w) = self.export_ui.window.clone() else { return };
        let mut open = true;
        let mut write = false;
        let mut close = false;
        let mut reveal: Option<PathBuf> = None;
        let mut copied: Option<&'static str> = None;
        let doc_dir = self.doc.path.as_ref().and_then(|p| p.parent().map(Path::to_path_buf));
        let exports_dir = self.paths.docs.as_ref().map(|d| d.join("exports"));
        egui::Window::new(crate::theme::b(w.kind.title()).size(18.0))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                if let Some(d) = &w.done {
                    ui.label(format!("Saved {}", d.path.display()));
                    ui.weak(format!("Run details (seed, time step, engine): {}", d.sidecar.display()));
                    if let Some(n) = &d.note {
                        ui.label(n);
                    }
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Secondary, None, "Open folder", true).on_hover_text("Show the folder in your file manager").clicked() {
                            reveal = d.path.parent().map(Path::to_path_buf);
                        }
                        if widgets::button(ui, Kind::Secondary, None, "Copy path", true).clicked() {
                            ui.ctx().copy_text(d.path.display().to_string());
                            copied = Some("Path copied");
                        }
                    });
                    if let Some(cmd) = &d.command {
                        ui.add_space(6.0);
                        for line in cli_hint(d.engine_root.as_deref(), &d.outputs) {
                            ui.label(line);
                        }
                        let mut text = cmd.as_str();
                        ui.add(egui::TextEdit::multiline(&mut text).code_editor().desired_rows(2).desired_width(520.0));
                        ui.horizontal(|ui| {
                            if widgets::button(ui, Kind::Primary, None, "Copy command", true).clicked() {
                                ui.ctx().copy_text(cmd.clone());
                                copied = Some("Command copied");
                            }
                            if let Some(root) = &d.engine_root {
                                if widgets::button(ui, Kind::Secondary, None, "Copy folder path", true).clicked() {
                                    ui.ctx().copy_text(root.display().to_string());
                                    copied = Some("Folder path copied");
                                }
                            }
                            if widgets::button(ui, Kind::Secondary, None, "Close", true).clicked() {
                                close = true;
                            }
                        });
                    } else if widgets::button(ui, Kind::Primary, None, "Close", true).clicked() {
                        close = true;
                    }
                    return;
                }
                ui.label("Save to (full path of the file):");
                let r = ui.add(egui::TextEdit::singleline(&mut w.path_text).desired_width(520.0));
                if r.changed() {
                    w.confirm_overwrite = false;
                    w.error = None;
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    if let Some(dd) = &doc_dir {
                        if widgets::button_small(ui, Kind::Ghost, None, "Next to the network", true).on_hover_text(dd.display().to_string()).clicked() {
                            w.path_text = with_folder(&w.path_text, dd);
                            w.confirm_overwrite = false;
                        }
                    }
                    if let Some(ed) = &exports_dir {
                        if widgets::button_small(ui, Kind::Ghost, None, "Exports folder", true).on_hover_text(ed.display().to_string()).clicked() {
                            w.path_text = with_folder(&w.path_text, ed);
                            w.confirm_overwrite = false;
                        }
                    }
                    let label = if w.browse.is_some() { "Hide folders" } else { "Choose folder\u{2026}" };
                    if widgets::button_small(ui, Kind::Ghost, None, label, true).clicked() {
                        w.browse = if w.browse.is_some() { None } else { Some(FolderBrowse::open(start_folder(&w.path_text))) };
                    }
                });
                let chosen = w.browse.as_mut().and_then(|b| folder_browse_ui(ui, b));
                if let Some(dir) = chosen {
                    w.path_text = with_folder(&w.path_text, &dir);
                    w.confirm_overwrite = false;
                    w.browse = None;
                }
                ui.weak("A file with the run details (.run.json) is saved next to it. A missing folder is created.");
                if let Some(e) = &w.error {
                    let c = ui.visuals().error_fg_color;
                    ui.colored_label(c, e);
                }
                let exists = Path::new(w.path_text.trim()).exists();
                if exists && w.confirm_overwrite {
                    ui.label("This file already exists. Replace it?");
                }
                ui.horizontal(|ui| {
                    let label = if exists && w.confirm_overwrite { "Replace" } else { "Export" };
                    let kind = if exists && w.confirm_overwrite { Kind::Danger } else { Kind::Primary };
                    if widgets::button(ui, kind, None, label, !w.path_text.trim().is_empty()).clicked() || enter {
                        if exists && !w.confirm_overwrite {
                            w.confirm_overwrite = true;
                        } else {
                            write = true;
                        }
                    }
                    if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                        close = true;
                    }
                });
            });
        if write {
            let path = resolve_export_path(&w.path_text);
            w.path_text = path.display().to_string();
            match self.export_to(w.kind, &path) {
                Ok(d) => {
                    self.toast(format!("Exported {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
                    w.done = Some(d);
                }
                Err(e) => w.error = Some(e),
            }
        }
        if let Some(dir) = reveal {
            if let Err(e) = crate::guide::open_in_os(&dir) {
                self.toast(format!("Could not open the folder: {e}"));
            }
        }
        if let Some(c) = copied {
            self.toasts.push_back((c.into(), self.now_s + 3.0));
        }
        self.export_ui.window = if !open || close { None } else { Some(w) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::engine::EngineClient;
    use crate::recording::ProbeLayout;
    use crate::storage::Paths;
    use bionet_proto::{Command, Event};

    struct Null;
    impl EngineClient for Null {
        fn send(&mut self, _: Command) {}
        fn try_recv(&mut self) -> Option<Event> {
            None
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-export-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Demo network with a synthetic history: spikes in p1/p2 and a v trace of p2 neurons 0 and 3.
    fn app(dir: &Path) -> BioNetApp {
        let mut a = BioNetApp::new(Box::new(Null), Catalog::builtin());
        a.paths = Paths { config: Some(dir.join("cfg")), docs: Some(dir.join("docs")), profile: None };
        a.load_demo();
        a.model.seed = 7;
        a.doc.title = "Export Test".into();
        let sizes: Vec<(PopId, u32)> = a.model.pops.values().map(|p| (p.id, p.size)).collect();
        let dt = a.model.dt_ms;
        a.history.reset(dt, &sizes);
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![0, 3]));
        a.probe_layout = layout.clone();
        a.recording_origin = Some(crate::session::RecordingOrigin::capture(&a));
        for s in 1..=40u64 {
            let sp = vec![("p1".to_string(), if s % 3 == 0 { vec![1, 0] } else { vec![] }), ("p2".to_string(), if s % 5 == 0 { vec![2] } else { vec![] })];
            a.history.ingest_frame(s, &sp, &[("p2.v".into(), vec![-65.0 + s as f32 * 0.1, -70.25])], &layout);
        }
        a
    }

    fn doc_id(a: &BioNetApp, p: u32) -> String {
        a.model.pops[&PopId(p)].doc_id.clone().unwrap()
    }

    #[test]
    fn experiment_roundtrip_preserves_spikes_and_unequal_trace_windows() {
        let d = tmp("experiment-roundtrip");
        let mut a = app(&d);
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![0, 3, 5]));
        a.history.ingest_frame(41, &[], &[("p2.v".into(), vec![1.0, 2.0, 3.0])], &layout);
        a.history.spikes_dropped = 12;
        a.doc.recordings_dirty = true;
        let path = d.join("saved.experiment.json");
        a.save_experiment(&path).unwrap();
        assert!(!a.doc.recordings_dirty);
        let expected_spikes = a.history.spikes.len();
        let mut reopened = app(&d);
        reopened.open_path(&path);
        assert_eq!(reopened.history.latest_step, Some(41));
        assert_eq!(reopened.history.spikes.len(), expected_spikes);
        assert_eq!(reopened.history.spikes_dropped, 12);
        let pop = reopened.model.pops.values().find(|p| p.doc_id.as_deref() == Some("excitatory_e")).unwrap().id;
        let old = &reopened.history.traces[&crate::ids::NeuronRef { pop, index: 0 }];
        assert_eq!(old.values.len(), 41);
        assert_eq!(old.values.back(), Some(&1.0));
        let later = &reopened.history.traces[&crate::ids::NeuronRef { pop, index: 5 }];
        assert_eq!(later.steps.iter().copied().collect::<Vec<_>>(), vec![41]);
        assert_eq!(later.values.back(), Some(&3.0));
        assert!(!reopened.doc.recordings_dirty);
        let before = reopened.model.pops.len();
        std::fs::write(d.join("bad.experiment.json"), b"{}").unwrap();
        assert!(reopened.open_experiment(&d.join("bad.experiment.json")).is_err());
        assert_eq!(reopened.model.pops.len(), before);
        assert_eq!(reopened.history.latest_step, Some(41));
    }

    #[test]
    fn malformed_experiment_recordings_leave_current_data_untouched() {
        let d = tmp("malformed-experiment");
        let mut a = app(&d);
        let path = d.join("session.experiment.json");
        a.save_experiment(&path).unwrap();
        let original: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        for kind in ["time-range", "trace-order", "trace-width", "neuron-index"] {
            let mut malformed = original.clone();
            match kind {
                "time-range" => malformed["max_step_seen"] = serde_json::json!(0),
                "trace-order" => malformed["result"]["probes"][0]["steps"][1] = serde_json::json!(0),
                "trace-width" => malformed["result"]["probes"][0]["values"][0] = serde_json::json!([]),
                "neuron-index" => malformed["result"]["spikes"][0]["neurons"][0] = serde_json::json!(u32::MAX),
                _ => unreachable!(),
            }
            std::fs::write(&path, serde_json::to_vec(&malformed).unwrap()).unwrap();
            a.doc.recordings_dirty = true;
            assert!(a.open_experiment(&path).is_err(), "{kind}");
            assert_eq!(a.history.latest_step, Some(40), "{kind}");
            assert_eq!(a.history.spikes.len(), 34, "{kind}");
            assert!(a.doc.recordings_dirty, "{kind}");
        }
    }

    #[test]
    fn export_dialog_cancel_and_failed_writes_keep_recordings_unpreserved() {
        let d = tmp("preservation");
        let mut a = app(&d);
        a.doc.recordings_dirty = true;
        a.export(ExportKind::RunResult);
        assert!(a.doc.recordings_dirty);
        a.export_ui.window = None;
        assert!(a.doc.recordings_dirty);
        let blocker = d.join("file");
        std::fs::write(&blocker, b"blocked").unwrap();
        assert!(a.export_to(ExportKind::RunResult, &blocker.join("result.json")).is_err());
        assert!(a.doc.recordings_dirty);
        assert!(a.save_experiment(&blocker.join("experiment.json")).is_err());
        assert!(a.doc.recordings_dirty);
        a.export_to(ExportKind::SpikesCsv, &d.join("spikes.csv")).unwrap();
        assert!(a.doc.recordings_dirty, "spikes alone do not preserve traces");
        a.export_to(ExportKind::RunResult, &d.join("result.json")).unwrap();
        assert!(!a.doc.recordings_dirty);
    }

    #[test]
    fn spikes_csv_header_and_rows() {
        let d = tmp("spikes");
        let mut a = app(&d);
        let e = a.export_bytes(ExportKind::SpikesCsv, &d.join("x.spikes.csv"));
        let text = String::from_utf8(e.bytes).unwrap();
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("pop,neuron,step,t_ms"));
        let p1 = doc_id(&a, 1);
        assert_eq!(p1, "random_input");
        let dt = a.model.dt_ms;
        // p1 spikes at step 3 come sorted by neuron: 0 then 1
        assert_eq!(lines.next().unwrap(), format!("{p1},0,3,{}", 3.0 * dt));
        assert_eq!(lines.next().unwrap(), format!("{p1},1,3,{}", 3.0 * dt));
        assert_eq!(text.lines().count(), 1 + 13 * 2 + 8);
        assert!(text.contains(&format!("{},2,5,", doc_id(&a, 2))));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn traces_csv_header_and_rows() {
        let d = tmp("traces");
        let mut a = app(&d);
        let e = a.export_bytes(ExportKind::TracesCsv, &d.join("x.traces.csv"));
        let text = String::from_utf8(e.bytes).unwrap();
        let p2 = doc_id(&a, 2);
        let mut lines = text.lines();
        assert_eq!(lines.next().unwrap(), format!("step,t_ms,{p2}.v[0],{p2}.v[3]"));
        assert_eq!(lines.next().unwrap(), format!("1,{},{},-70.25", a.model.dt_ms, -65.0f32 + 0.1));
        assert_eq!(text.lines().count(), 41);
        assert!(e.note.is_none());
        // a neuron recorded only later (different probe set) is left out and counted
        let mut layout = ProbeLayout::new();
        layout.insert("p2.v".into(), (PopId(2), vec![0, 3, 5]));
        a.history.ingest_frame(41, &[], &[("p2.v".into(), vec![1.0, 2.0, 3.0])], &layout);
        let pops = vec![(PopId(2), p2.clone(), "v".to_string())];
        let (t, left) = trace_groups(&a.history, &pops);
        assert_eq!(t[0].neurons, vec![0, 3]);
        assert_eq!(left, 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sidecar_and_truncated_flag() {
        let d = tmp("sidecar");
        let mut a = app(&d);
        let path = d.join("out").join("x.spikes.csv");
        let done = a.export_to(ExportKind::SpikesCsv, &path).unwrap();
        assert_eq!(done.sidecar, d.join("out").join("x.spikes.run.json"));
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&done.sidecar).unwrap()).unwrap();
        assert_eq!(v["format"], RUN_META_FORMAT);
        assert_eq!(v["seed"], 7);
        assert_eq!(v["dt_ms"], a.model.dt_ms);
        assert_eq!(v["engine"], "unknown");
        assert_eq!(v["steps"], 40);
        assert!(v["document_hash"].as_str().unwrap().starts_with("sha256:"));
        assert_eq!(v["truncated"], false);
        // hit the spike cap
        let sizes: Vec<(PopId, u32)> = a.model.pops.values().map(|p| (p.id, p.size)).collect();
        a.history.spikes.extend((0..crate::recording::MAX_SPIKES).map(|_| crate::recording::SpikeRec { step: 1, pop: PopId(1), idx: 0 }));
        a.history.ingest_frame(41, &[("p1".into(), vec![0])], &[], &ProbeLayout::new());
        assert!(a.history.truncated());
        let done = a.export_to(ExportKind::SpikesCsv, &path).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&done.sidecar).unwrap()).unwrap();
        assert_eq!(v["truncated"], true);
        // 34 recorded + 1 new spike over the cap
        assert_eq!(v["spikes_dropped"], 35);
        a.history.reset(a.model.dt_ms, &sizes);
        assert!(!a.history.truncated());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn command_lines() {
        assert_eq!(run_command(Path::new("/d/net.input.json"), 10000), "bionet-cli run /d/net.input.json --steps 10000 --out /d/net.result.json");
        assert_eq!(
            sweep_command(Path::new("/my dir/s.sweep.json"), 4),
            "bionet-cli sweep \"/my dir/s.sweep.json\" --out \"/my dir/s.summary.json\" --csv \"/my dir/s.summary.csv\" --jobs 4"
        );
        assert!(sweep_command(Path::new("/d/s.sweep.json"), 0).ends_with("--jobs 1"));
        assert_eq!(run_command(Path::new("in.json"), 5), "bionet-cli run in.json --steps 5 --out in.result.json");
    }

    #[test]
    fn cli_hint_names_terminal_and_folder() {
        let all = cli_hint(Some(Path::new("/opt/BioNet")), &[PathBuf::from("/d/s.summary.json"), PathBuf::from("/d/s.summary.csv")]).join("\n");
        assert!(all.contains("terminal") && all.contains("/opt/BioNet") && all.contains(".\\bionet-cli"), "{all}");
        assert!(all.contains("It writes /d/s.summary.json and /d/s.summary.csv."), "{all}");
        let none = cli_hint(None, &[]).join("\n");
        assert!(none.contains("--mock") && !none.contains("Open a terminal in the BioNet folder"), "{none}");
    }

    #[test]
    fn export_paths_are_absolute_and_commands_use_them() {
        let p = resolve_export_path("  net.sweep.json ");
        assert!(p.is_absolute(), "{p:?}");
        let cmd = sweep_command(&p, 3);
        for out in command_outputs(ExportKind::SweepSpec, &p) {
            assert!(out.is_absolute());
            assert!(cmd.contains(&shell_arg(&out)), "{cmd}");
        }
        assert!(cmd.ends_with("--jobs 3"), "{cmd}");
        assert_eq!(command_outputs(ExportKind::RunInput, Path::new("/d/n.input.json")), vec![PathBuf::from("/d/n.result.json")]);
        assert!(command_outputs(ExportKind::SpikesCsv, Path::new("/d/n.spikes.csv")).is_empty());
    }

    #[test]
    fn folder_browser_lists_subfolders_and_keeps_the_file_name() {
        let d = tmp("browse");
        for sub in ["b", "a", ".hidden"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        std::fs::write(d.join("f.txt"), "x").unwrap();
        let mut b = FolderBrowse::open(d.clone());
        assert_eq!(b.subdirs, vec![d.join("a"), d.join("b")]);
        b.go(d.join("a"));
        assert_eq!(b.dir, d.join("a"));
        assert!(b.subdirs.is_empty());
        b.up();
        assert_eq!(b.dir, d);
        assert_eq!(with_folder("/x/y/net.spikes.csv", Path::new("/z")), Path::new("/z").join("net.spikes.csv").display().to_string());
        assert_eq!(start_folder(&d.join("missing").join("x.csv").display().to_string()), d);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sweep_csv_needs_a_sweep() {
        let d = tmp("sweepcsv");
        let mut a = app(&d);
        assert_eq!((ExportKind::SweepCsv.suffix(), ExportKind::SweepCsv.key()), ("sweep.csv", "sweep_csv"));
        a.export(ExportKind::SweepCsv);
        assert!(a.export_ui.window.is_none());
        assert!(a.toasts.back().unwrap().0.contains("press Run sweep in the Sweep tab"), "{:?}", a.toasts);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nothing_to_export_is_a_toast() {
        let mut a = BioNetApp::new(Box::new(Null), Catalog::builtin());
        a.load_demo();
        a.export(ExportKind::SpikesCsv);
        assert!(a.export_ui.window.is_none());
        assert!(a.toasts.back().unwrap().0.contains("Nothing recorded"));
        a.export(ExportKind::RunInput);
        assert_eq!(a.export_ui.window.as_ref().map(|w| w.kind), Some(ExportKind::RunInput));
        a.doc.path = Some(PathBuf::from("/n/my_net.bionet.json"));
        assert_eq!(a.default_export_path(ExportKind::SpikesCsv), PathBuf::from("/n/my_net.spikes.csv"));
    }

    #[cfg(feature = "julia")]
    mod host {
        use super::*;
        use bionet_host::export::{probes_from_csv, spikes_from_csv};
        use bionet_host::{PopSpikes, ProbeTrace, RunInput, RunResult, SweepSpec};

        #[test]
        fn csv_reads_back_with_bionet_host() {
            let d = tmp("host-csv");
            let mut a = app(&d);
            let spikes = String::from_utf8(a.export_bytes(ExportKind::SpikesCsv, &d.join("s.csv")).bytes).unwrap();
            let pops: Vec<(String, u32)> = a.model.pops.values().map(|p| (p.doc_id.clone().unwrap(), p.size)).collect();
            let got = spikes_from_csv(&spikes, &pops).unwrap();
            let r: RunResult = serde_json::from_slice(&a.export_bytes(ExportKind::RunResult, &d.join("r.json")).bytes).unwrap();
            assert_eq!(got, r.spikes);
            assert_eq!(bionet_host::export::spikes_to_csv(&r), spikes);
            let traces = String::from_utf8(a.export_bytes(ExportKind::TracesCsv, &d.join("t.csv")).bytes).unwrap();
            let pt: Vec<ProbeTrace> = probes_from_csv(&traces).unwrap();
            assert_eq!(pt, r.probes);
            assert_eq!(bionet_host::export::probes_to_csv(&r), traces);
            assert_eq!(pt[0].values.len(), 40);
            let _: &PopSpikes = &got[0];
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn run_result_hashes_match_host() {
            let d = tmp("host-hash");
            let mut a = app(&d);
            let r: RunResult = serde_json::from_slice(&a.export_bytes(ExportKind::RunResult, &d.join("r.json")).bytes).unwrap();
            let input: RunInput = serde_json::from_slice(&a.export_bytes(ExportKind::RunInput, &d.join("i.json")).bytes).unwrap();
            assert_eq!(r.input_hash, input.input_hash());
            let want = RunResult::compute_content_hash_full(&r.input_hash, r.seed, r.dt_ms, r.steps, &r.spikes, &r.probes);
            assert_eq!(r.content_hash, want);
            assert_eq!(r.total_spikes, 34);
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn run_input_validates_and_runs_with_mock_cli() {
            let d = tmp("host-cli");
            let mut a = app(&d);
            let _ = a.export_bytes(ExportKind::RunInput, &d.join("ids.json"));
            let e = doc_id(&a, 2);
            a.doc.extras.protocol.duration_ms = 20.0;
            a.doc.extras.protocol.steps.push(bionet_doc::ProtocolStep {
                at_ms: 5.0,
                action: bionet_doc::ProtocolAction::SetParam { node: e.clone(), name: "i_e".into(), value: 2.0 },
            });
            let path = d.join("net.input.json");
            let done = a.export_to(ExportKind::RunInput, &path).unwrap();
            let input: RunInput = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            input.validate().unwrap();
            assert_eq!(input.format, "bionet-run/1");
            let ids: Vec<&str> = input.network.pops.iter().map(|p| p.id.as_str()).collect();
            assert_eq!(ids, ["random_input", "excitatory_e", "inhibitory_i"]);
            assert!(input.network.projs.iter().all(|j| ids.contains(&j.pre.as_str()) && ids.contains(&j.post.as_str())));
            assert_eq!(input.protocol.len(), 1);
            assert_eq!(input.probes.len(), 1);
            assert_eq!(input.probes[0].neurons, vec![0, 3]);
            let cmd = done.command.unwrap();
            assert!(cmd.starts_with("bionet-cli run "), "{cmd}");
            // run the exact command (plus --mock --quiet) through the CLI logic
            let mut argv: Vec<String> = cmd.split(' ').map(String::from).collect();
            argv.extend(["--mock".to_string(), "--quiet".to_string()]);
            assert_eq!(bionet_host::cli::main_with_args(argv), bionet_host::cli::EXIT_OK);
            let out = d.join("net.result.json");
            let r: RunResult = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
            assert_eq!(r.input_hash, input.input_hash());
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn sweep_spec_deserializes_and_expands() {
            let d = tmp("host-sweep");
            let mut a = app(&d);
            // File > Export > Sweep spec writes the Sweep tab's spec
            let e = a.export_bytes(ExportKind::SweepSpec, &d.join("s.sweep.json"));
            assert!(e.note.is_none());
            assert_eq!(String::from_utf8(e.bytes.clone()).unwrap(), format!("{}\n", a.sweep_spec_text().unwrap()));
            let spec: SweepSpec = serde_json::from_slice(&e.bytes).unwrap();
            assert!(!bionet_host::sweep::expand(&spec).unwrap().is_empty());
            // the seed-repeat fallback
            let ids = a.export_ids();
            let out = a.sweep_spec_out(&ids, &a.default_sweep());
            let spec: SweepSpec = serde_json::from_str(&serde_json::to_string(&out).unwrap()).unwrap();
            assert_eq!(bionet_host::sweep::expand(&spec).unwrap().len(), 5);
            a.export_ui.sweep = Some(SweepExport {
                axes: vec![SweepAxisOut { target: "p2".into(), param: "i_e".into(), values: vec![0.0, 1.0, 2.0] }],
                duration_ms: 50.0,
                window_from_ms: 10.0,
                zip: false,
            });
            let spec: SweepSpec = serde_json::from_slice(&a.export_bytes(ExportKind::SweepSpec, &d.join("s.sweep.json")).bytes).unwrap();
            assert_eq!(spec.axes[0].target, doc_id(&a, 2));
            assert_eq!(bionet_host::sweep::expand(&spec).unwrap().len(), 3);
            let _ = std::fs::remove_dir_all(&d);
        }
    }
}
