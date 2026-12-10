//! Analysis instruments and plots for the book (lane L-instruments, docs/plans/l-instruments.md): f-I sweeps,
//! ISI histogram and CV, PSTH and population rate, phase plane with nullclines, vector field, trajectories and the
//! Jacobian readout, bifurcation scan, space-time and V(x) plots for cables, weight evolution, difference traces,
//! gating curves and CSV figure overlays.
//!
//! Layers: `spec` (D-F11 declarations) -> `compute` (pure, `Figure`) -> `plots::paint_figure` (themed painter).
//! In the app the bottom panel shows a tab strip: `Scope` (raster and voltage) plus one tab per instrument.
pub mod compute;
pub mod data;
pub mod figure;
pub mod overlay;
pub mod phase;
#[cfg(feature = "mock")]
pub mod shots;
pub mod spec;
pub mod sweep;

pub use compute::{compute, Env};
pub use data::{InstrumentData, PopData, PopModel, SweepData};
pub use figure::Figure;
pub use spec::Instrument;

use crate::catalog::Catalog;
use crate::icons::Icon;
use crate::ids::{NeuronRef, PopId};
use crate::model::NetworkModel;
use crate::plots::{paint_figure, plots_ui, FigureOut, HeatTex, PlotsCtx};
use crate::recording::SimHistory;
use crate::selection::{ProbeSet, Selection};
use crate::theme::{self, Bench};
use crate::widgets;
use egui::{pos2, vec2, Color32, Rect, Sense, Ui};
use overlay::RefStore;
use spec::SweepMeasure;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use sweep::{SweepJob, SweepRequest};

/// Height of the tab strip and of an instrument toolbar.
pub const STRIP_H: f32 = 26.0;
pub const TOOLBAR_H: f32 = 28.0;
/// Live figures are recomputed at most this often while the simulation runs.
pub const LIVE_REFRESH_S: f64 = 0.25;
/// Largest group a space-time instrument pins probes on.
pub const MAX_PIN: u32 = 4096;

/// One open instrument with its cached figure and its own sweep.
pub struct InstrumentPanel {
    pub spec: Instrument,
    /// Result of this panel's own sweep (live f-I curve).
    pub sweep: Option<SweepData>,
    pub job: Option<SweepJob>,
    pub uid: u64,
    fig: Option<Figure>,
    static_key: u64,
    data_key: u64,
    rev: u64,
    computed_at: f64,
    sweep_rev: u64,
    heat: HeatTex,
}

impl InstrumentPanel {
    pub fn new(spec: Instrument) -> Self {
        InstrumentPanel { spec, sweep: None, job: None, uid: 0, fig: None, static_key: 0, data_key: 0, rev: 0, computed_at: f64::NEG_INFINITY, sweep_rev: 0, heat: HeatTex::default() }
    }

    pub fn figure(&self) -> Option<&Figure> {
        self.fig.as_ref()
    }

    /// Install sweep data (from a lesson sweep or a finished job).
    pub fn set_sweep(&mut self, d: SweepData) {
        self.sweep = Some(d);
        self.sweep_rev += 1;
    }

    fn spec_hash(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        serde_json::to_string(&self.spec).unwrap_or_default().hash(&mut h);
        self.sweep_rev.hash(&mut h);
        h.finish()
    }

    /// Recompute when the spec, models or sweep changed, or when the data changed and the refresh interval passed.
    pub fn refresh(&mut self, env: &Env, models_key: u64, data_key: u64, now_s: f64, throttle: bool) {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.spec_hash().hash(&mut h);
        models_key.hash(&mut h);
        let sk = h.finish();
        let stale_data = data_key != self.data_key && uses_run_data(&self.spec);
        let due = !throttle || now_s - self.computed_at >= LIVE_REFRESH_S;
        if self.fig.is_none() || sk != self.static_key || (stale_data && due) {
            self.fig = Some(compute(&self.spec, env));
            self.static_key = sk;
            self.data_key = data_key;
            self.rev += 1;
            self.computed_at = now_s;
        }
    }

    /// Embedding entry for other panels (L-tutorial-ui): compute (cached by `data_rev`) and paint into `rect`.
    pub fn show(&mut self, ui: &mut Ui, rect: Rect, env: &Env, data_rev: u64) -> FigureOut {
        let models_key = models_hash(env.models);
        self.refresh(env, models_key, data_rev, ui.ctx().input(|i| i.time), false);
        let b = theme::bench(ui.ctx());
        let id = ui.scope_id().with(("instrument", self.uid));
        match &self.fig {
            Some(f) => paint_figure(ui, rect, f, self.rev, &b, id, &mut self.heat),
            None => FigureOut::default(),
        }
    }

    /// Apply a click on the figure (phase plane: add a trajectory start).
    pub fn on_click(&mut self, p: [f64; 2]) {
        if let Instrument::Phase { seeds, .. } = &mut self.spec {
            if seeds.len() >= 6 {
                seeds.remove(0);
            }
            seeds.push(p);
        }
    }
}

/// Kinds that read spikes or traces of a run (others are computed from equations only).
pub fn uses_run_data(s: &Instrument) -> bool {
    !matches!(s, Instrument::Phase { .. } | Instrument::Gating { .. } | Instrument::SweepCurve { .. }) && !matches!(s, Instrument::Bifurcation { param: Some(_), .. })
}

pub fn models_hash(models: &BTreeMap<String, PopModel>) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (k, m) in models {
        k.hash(&mut h);
        m.component.id.hash(&mut h);
        for (n, v) in &m.params {
            n.hash(&mut h);
            v.to_bits().hash(&mut h);
        }
    }
    h.finish()
}

/// Bottom-panel state: open instruments and the selected tab (0 = Scope).
pub struct InstrumentsState {
    pub tab: usize,
    pub panels: Vec<InstrumentPanel>,
    pub refs: RefStore,
    next_uid: u64,
    /// Probe pins this module added (removed again when no instrument needs them).
    pinned: BTreeMap<PopId, Vec<u32>>,
    pin_want: BTreeMap<PopId, Vec<u32>>,
}

impl Default for InstrumentsState {
    fn default() -> Self {
        InstrumentsState { tab: 0, panels: Vec::new(), refs: RefStore::new(overlay::locate_repo_root()), next_uid: 1, pinned: BTreeMap::new(), pin_want: BTreeMap::new() }
    }
}

impl InstrumentsState {
    pub fn open(&mut self, spec: Instrument) -> usize {
        let mut p = InstrumentPanel::new(spec);
        p.uid = self.next_uid;
        self.next_uid += 1;
        self.panels.push(p);
        self.tab = self.panels.len();
        self.tab
    }

    pub fn close(&mut self, k: usize) {
        if k < self.panels.len() {
            self.panels.remove(k);
        }
        self.tab = self.tab.min(self.panels.len());
    }

    pub fn active(&mut self) -> Option<&mut InstrumentPanel> {
        let t = self.tab;
        if t == 0 {
            None
        } else {
            self.panels.get_mut(t - 1)
        }
    }

    pub fn any_job(&self) -> bool {
        self.panels.iter().any(|p| p.job.is_some())
    }
}

/// What the bottom panel reads from the app.
pub struct InstrumentsLive<'a> {
    pub model: &'a NetworkModel,
    pub history: &'a SimHistory,
    pub catalog: &'a Catalog,
    pub selection: &'a Selection,
    pub running: bool,
    pub now_s: f64,
    pub engine_name: Option<&'a str>,
}

pub fn pop_by_name(model: &NetworkModel, name: &str) -> Option<PopId> {
    model.pops.iter().find(|(_, p)| p.name == name).map(|(i, _)| *i).or_else(|| PopId::from_engine(name).filter(|i| model.pops.contains_key(i)))
}

/// Whether group `id` suits an instrument of `kind`.
fn pop_fits(live: &InstrumentsLive, id: &PopId, kind: &str) -> bool {
    let Some(p) = live.model.pops.get(id) else { return false };
    let Some(c) = live.catalog.get(&p.component) else { return false };
    match kind {
        "phase" | "bifurcation" | "gating" => c.odes.len() >= 2,
        "histogram" | "rate" => true,
        "sweep_curve" => c.params.iter().any(|q| q.live),
        _ => !c.states.is_empty(),
    }
}

/// Why no group of the network suits an instrument of `kind` (None = at least one does). Shown on the greyed
/// Add-instrument entries and in the toast of Tools > Add instrument.
pub fn instrument_unfit_reason(live: &InstrumentsLive, kind: &str) -> Option<&'static str> {
    if live.model.pops.is_empty() {
        return Some("Add a group to the network first.");
    }
    if live.model.pops.keys().any(|id| pop_fits(live, id, kind)) {
        return None;
    }
    Some(match kind {
        "phase" | "bifurcation" | "gating" => "Needs a group whose model has two or more changing values, for example FitzHugh-Nagumo or Hodgkin-Huxley.",
        "sweep_curve" => "Needs a group with a parameter that can change during a run, for example a leaky integrate-and-fire group.",
        _ => "Needs a group whose model records a value over time.",
    })
}

/// The population new instruments bind to: the selected or focused group, else the first group that fits.
fn default_pop(live: &InstrumentsLive, kind: &str) -> Option<PopId> {
    let fits = |id: &PopId| pop_fits(live, id, kind);
    let pref = live.selection.single_pop().or(live.selection.focus.map(|n| n.pop));
    pref.filter(fits).or_else(|| live.model.pops.keys().copied().find(fits)).or_else(|| live.model.pops.keys().next().copied())
}

/// "Steady push (input current) (i_e)": the friendly label from the Docs panel plus the name, or the name alone
/// when the Docs panel has no friendly label for it.
pub fn param_label(component: &str, name: &str) -> String {
    let f = crate::docs_panel::friendly_param(component, name).to_string();
    if f.is_empty() || f == "Setting" || f == name {
        name.to_string()
    } else {
        format!("{f} ({name})")
    }
}

/// Spec for a new instrument of `kind` bound to the live model.
pub fn new_live_spec(live: &InstrumentsLive, kind: &str) -> Option<Instrument> {
    let proj = live.model.projs.keys().next().map(|j| j.engine_id());
    if kind == "weights" {
        // no made-up projection: without a link there is nothing to show
        return Instrument::default_for(kind, "", &[], proj.as_deref());
    }
    let pid = default_pop(live, kind)?;
    let p = live.model.pops.get(&pid)?;
    let comp = live.catalog.get(&p.component);
    let mut states: Vec<String> = comp.map(|c| c.states.iter().filter(|s| c.odes.iter().any(|o| o.state == s.name)).map(|s| s.name.clone()).collect()).unwrap_or_default();
    if matches!(kind, "trace" | "difference" | "space_time" | "profile") {
        // live traces record the first state of the component
        states = live.catalog.first_probe_state(&p.component).map(|s| vec![s.to_string()]).unwrap_or_default();
    }
    let mut spec = Instrument::default_for(kind, &p.name, &states, proj.as_deref())?;
    if let Instrument::SweepCurve { name, range, duration_ms, window_from_ms, .. } = &mut spec {
        let param = comp.and_then(|c| c.params.iter().find(|q| q.name == "i_e").or_else(|| c.params.iter().find(|q| q.live))).map(|q| q.name.clone());
        *range = Some(match param.as_deref() {
            Some("i_e") => spec::Range { from: 0.0, to: 1000.0, n: 21 },
            Some(n) => {
                let d = comp.and_then(|c| c.params.iter().find(|q| q.name == n));
                let (lo, hi) = d.and_then(|q| q.min.zip(q.max)).unwrap_or((0.0, 1.0));
                spec::Range { from: lo, to: hi, n: 21 }
            }
            None => spec::Range { from: 0.0, to: 1.0, n: 21 },
        });
        *name = param;
        *duration_ms = Some(1000.0);
        *window_from_ms = Some(100.0);
    }
    if let Instrument::Difference { a, b, .. } = &mut spec {
        if let Some(f) = live.selection.focus.filter(|f| f.pop == pid) {
            a.neuron = f.index;
            b.neuron = if f.index == 0 { 1.min(p.size.saturating_sub(1)) } else { 0 };
        }
    }
    Some(spec)
}

/// Inputs of one instrument built from the live app.
pub struct LiveInputs {
    pub data: InstrumentData,
    pub models: BTreeMap<String, PopModel>,
    pub colors: BTreeMap<String, Color32>,
    pub data_key: u64,
}

pub fn live_inputs(spec: &Instrument, live: &InstrumentsLive, pop_colors: &BTreeMap<PopId, Color32>) -> LiveInputs {
    let ids: Vec<PopId> = spec.pops().iter().filter_map(|n| pop_by_name(live.model, n)).collect();
    let mut models = BTreeMap::new();
    let mut colors = BTreeMap::new();
    for id in &ids {
        if let (Some(p), Some(m)) = (live.model.pops.get(id), PopModel::from_live(live.model, live.catalog, *id)) {
            models.insert(p.name.clone(), m);
            if let Some(c) = pop_colors.get(id) {
                colors.insert(p.name.clone(), *c);
            }
        }
    }
    let data = if uses_run_data(spec) && !ids.is_empty() { InstrumentData::from_live(live.model, live.history, live.catalog, &ids) } else { InstrumentData::new(live.history.dt_ms) };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    live.history.latest_step.hash(&mut h);
    live.history.spikes.len().hash(&mut h);
    live.history.traces.values().map(|t| t.steps.len()).sum::<usize>().hash(&mut h);
    LiveInputs { data, models, colors, data_key: h.finish() }
}

/// Keep probe pins for space-time and profile instruments (all neurons of their group) while no lesson runs.
pub fn sync_pins(st: &mut InstrumentsState, model: &NetworkModel, probes: &mut ProbeSet, lesson_active: bool) {
    let mut want: BTreeMap<PopId, Vec<u32>> = BTreeMap::new();
    if !lesson_active {
        for p in &st.panels {
            match &p.spec {
                Instrument::SpaceTime { pop, .. } | Instrument::Profile { pop, .. } => {
                    if let Some(id) = pop_by_name(model, pop) {
                        let n = model.pops[&id].size.min(MAX_PIN);
                        let v = want.entry(id).or_default();
                        v.extend(0..n);
                        v.sort_unstable();
                        v.dedup();
                    }
                }
                // a difference needs its two neurons recorded
                Instrument::Difference { a, b, .. } => {
                    for r in [a, b] {
                        if let Some(id) = pop_by_name(model, r.target()) {
                            if r.neuron < model.pops[&id].size {
                                let v = want.entry(id).or_default();
                                v.push(r.neuron);
                                v.sort_unstable();
                                v.dedup();
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if want == st.pin_want {
        return;
    }
    for (id, list) in &st.pinned {
        if let Some(v) = probes.pinned.get_mut(id) {
            v.retain(|i| !list.contains(i));
            if v.is_empty() {
                probes.pinned.remove(id);
            }
        }
    }
    let mut added: BTreeMap<PopId, Vec<u32>> = BTreeMap::new();
    for (id, list) in &want {
        let v = probes.pinned.entry(*id).or_default();
        for i in list {
            if !v.contains(i) {
                v.push(*i);
                added.entry(*id).or_default().push(*i);
            }
        }
        v.sort_unstable();
    }
    st.pinned = added;
    st.pin_want = want;
}

/// Pick a backend for a live sweep of the current network.
fn sweep_backend(live: &InstrumentsLive) -> Result<Box<dyn sweep::SweepBackend>, String> {
    let jobs = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 4);
    pick_sweep_backend(live.model, live.catalog, live.engine_name, jobs)
}

/// True when a sweep of `model` runs on the built-in practice engine: it can run every component, or it is the
/// active engine.
pub fn sweep_runs_on_practice(model: &NetworkModel, engine_name: Option<&str>) -> bool {
    cfg!(feature = "mock") && (crate::problems::runs_on_builtin(model) || engine_name == Some("bionet-ref"))
}

/// Display names of the components of `model` that only the full engine runs (sorted, no repeats).
pub fn full_engine_components(model: &NetworkModel, catalog: &Catalog) -> Vec<String> {
    let mut v: Vec<String> = model
        .pops
        .values()
        .map(|p| p.component.as_str())
        .chain(model.projs.values().map(|j| j.synapse.as_str()))
        .filter(|c| !crate::problems::REF_SUPPORTED.contains(c))
        .map(|c| catalog.get(c).map_or_else(|| c.to_string(), |ir| crate::palette::display_name(&ir.name)))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The message when no engine can run a sweep, naming what needs the full engine.
pub fn no_engine_text(parts: &[String]) -> String {
    match parts {
        [] => "This sweep cannot run: the full engine is not running, and this copy of BioNet has no built-in engine.".into(),
        [one] => format!("This sweep cannot run: {one} needs the full engine, which is not running. The built-in engine runs only the simplest components. Swap or remove that group, or see Help > Analyze workspace guide."),
        many => format!("This sweep cannot run: {} need the full engine, which is not running. The built-in engine runs only the simplest components. Swap or remove those groups, or see Help > Analyze workspace guide.", many.join(", ")),
    }
}

/// Backend for a sweep of `model`: the practice engine when `sweep_runs_on_practice`, else the full engine with
/// `jobs` parallel processes.
pub fn pick_sweep_backend(model: &NetworkModel, catalog: &Catalog, engine_name: Option<&str>, jobs: usize) -> Result<Box<dyn sweep::SweepBackend>, String> {
    #[cfg(feature = "mock")]
    if sweep_runs_on_practice(model, engine_name) {
        return Ok(Box::new(sweep::RefBackend));
    }
    #[cfg(feature = "julia")]
    if let Some(root) = crate::hostclient::locate_engine_root() {
        return Ok(Box::new(sweep::HostBackend { root, jobs: jobs.max(1) }));
    }
    let _ = (engine_name, jobs);
    Err(no_engine_text(&full_engine_components(model, catalog)))
}

/// Tools > Add instrument entries: (kind, menu label), the same list as the bottom panel's "Add instrument".
pub fn add_menu_entries() -> &'static [(&'static str, &'static str)] {
    &spec::MENU
}

/// A sweep request for the live model: set `param` of group `pop` to each of `values`, run `duration_ms`, and
/// measure group `measure` from `window_from_ms` on.
#[allow(clippy::too_many_arguments)]
pub fn sweep_request(model: &NetworkModel, catalog: &Catalog, pop: &str, param: &str, values: Vec<f64>, duration_ms: f64, window_from_ms: f64, measure: &str) -> Result<SweepRequest, String> {
    let id = pop_by_name(model, pop).ok_or_else(|| format!("No group \"{pop}\"."))?;
    let mid = pop_by_name(model, measure).ok_or_else(|| format!("No group \"{measure}\"."))?;
    if values.len() < 2 || values.len() > 200 {
        return Err("A sweep needs 2 to 200 points.".into());
    }
    let net = model.to_spec();
    let mut ids: Vec<String> = net.pops.iter().map(|p| p.component.clone()).chain(net.projs.iter().map(|j| j.synapse.clone())).collect();
    ids.sort();
    ids.dedup();
    let components = ids.iter().filter_map(|c| catalog.get(c).cloned()).collect();
    Ok(SweepRequest {
        network: net,
        components,
        target: id.engine_id(),
        param: param.to_string(),
        values,
        duration_ms,
        window_from_ms,
        measure: mid.engine_id(),
        measure_name: measure.to_string(),
        label: {
            let unit = catalog.get(&model.pops[&id].component).and_then(|c| c.params.iter().find(|q| q.name == param)).map(|q| q.unit_label.clone()).filter(|u| !u.is_empty() && u != "1");
            match unit {
                Some(u) => format!("{pop}.{param} ({u})"),
                None => format!("{pop}.{param}"),
            }
        },
    })
}

/// The live sweep request of a `sweep_curve` instrument.
pub fn live_sweep_request(spec: &Instrument, live: &InstrumentsLive) -> Result<SweepRequest, String> {
    let Instrument::SweepCurve { pop: Some(pop), name: Some(name), values, range, duration_ms, window_from_ms, .. } = spec else {
        return Err("Choose a group and a parameter to sweep.".into());
    };
    let vals = values.clone().or_else(|| range.map(|r| r.values())).ok_or("No sweep values.")?;
    sweep_request(live.model, live.catalog, pop, name, vals, duration_ms.unwrap_or(1000.0), window_from_ms.unwrap_or(100.0), pop)
}

fn combo(ui: &mut Ui, id: &str, current: &mut String, options: &[String], width: f32) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).selected_text(current.clone()).width(width).show_ui(ui, |ui| {
        for o in options {
            if ui.selectable_label(o == current, o).clicked() && o != current {
                *current = o.clone();
                changed = true;
            }
        }
    });
    changed
}

/// Combo that stores the name and shows the label (options: (name, label)).
fn combo_labeled(ui: &mut Ui, id: &str, current: &mut String, options: &[(String, String)], width: f32) -> bool {
    let mut changed = false;
    let shown = options.iter().find(|(n, _)| n == current).map_or_else(|| current.clone(), |(_, l)| l.clone());
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(width).show_ui(ui, |ui| {
        for (n, l) in options {
            if ui.selectable_label(n == current, l).clicked() && n != current {
                *current = n.clone();
                changed = true;
            }
        }
    });
    changed
}

fn set_pop(spec: &mut Instrument, name: &str) {
    match spec {
        Instrument::Phase { x, y, .. } => {
            x.pop = Some(name.into());
            y.pop = Some(name.into());
        }
        Instrument::SpaceTime { pop, .. } | Instrument::Profile { pop, .. } | Instrument::Bifurcation { pop, .. } | Instrument::Gating { pop, .. } => *pop = name.into(),
        Instrument::Histogram { pop, .. } | Instrument::SweepCurve { pop, .. } => *pop = Some(name.into()),
        Instrument::Rate { pops, .. } => *pops = vec![name.into()],
        Instrument::Trace { traces, .. } => {
            for t in traces.iter_mut().filter(|t| t.pop.is_some()) {
                t.pop = Some(name.into());
            }
        }
        Instrument::Difference { a, b, .. } => {
            a.pop = Some(name.into());
            b.pop = Some(name.into());
        }
        Instrument::Raster { pops, .. } => *pops = vec![name.into()],
    }
}

/// Toolbar of one instrument. Returns true when a sweep should start.
fn toolbar(ui: &mut Ui, panel: &mut InstrumentPanel, live: &InstrumentsLive) -> bool {
    let t = theme::tokens(ui.ctx());
    let mut start_sweep = false;
    let names: Vec<String> = live.model.pops.values().map(|p| p.name.clone()).collect();
    let uid = panel.uid;
    let first_pop = panel.spec.pops().into_iter().next();
    if let Some(mut cur) = first_pop.clone() {
        ui.label(theme::muted("Group", &t));
        if combo(ui, &format!("instr_pop_{uid}"), &mut cur, &names, 110.0) {
            set_pop(&mut panel.spec, &cur);
            // the axes must name states of the new component
            if let Some(id) = pop_by_name(live.model, &cur) {
                let comp = live.catalog.get(&live.model.pops[&id].component);
                let st: Vec<String> = comp.map(|c| c.states.iter().filter(|s| c.odes.iter().any(|o| o.state == s.name)).map(|s| s.name.clone()).collect()).unwrap_or_default();
                match &mut panel.spec {
                    Instrument::Phase { x, y, seeds, .. } => {
                        x.state = st.first().cloned().unwrap_or_default();
                        y.state = st.get(1).cloned().unwrap_or_else(|| x.state.clone());
                        seeds.clear();
                    }
                    Instrument::Bifurcation { state, y, param, range, .. } => {
                        *state = st.first().cloned().unwrap_or_default();
                        *y = st.get(1).cloned();
                        *param = None;
                        *range = None;
                    }
                    Instrument::SweepCurve { name, .. } => {
                        *name = comp.and_then(|c| c.params.iter().find(|q| q.name == "i_e").or_else(|| c.params.iter().find(|q| q.live))).map(|q| q.name.clone());
                    }
                    _ => {}
                }
            }
        }
    }
    let comp = first_pop.as_deref().and_then(|n| pop_by_name(live.model, n)).and_then(|id| live.catalog.get(&live.model.pops[&id].component));
    let ode_states: Vec<String> = comp.map(|c| c.states.iter().filter(|s| c.odes.iter().any(|o| o.state == s.name)).map(|s| s.name.clone()).collect()).unwrap_or_default();
    let live_params: Vec<(String, String)> = comp.map(|c| c.params.iter().filter(|p| p.live).map(|p| (p.name.clone(), param_label(&c.id, &p.name))).collect()).unwrap_or_default();
    let unit_sfx = |n: &str| comp.and_then(|c| c.params.iter().find(|q| q.name == n)).map(|q| q.unit_label.clone()).filter(|u| !u.is_empty() && u != "1").map(|u| format!(" {u}")).unwrap_or_default();
    match &mut panel.spec {
        Instrument::Phase { x, y, nullclines, vector_field, fixed_points, seeds, .. } => {
            ui.label(theme::muted("across", &t));
            combo(ui, &format!("instr_x_{uid}"), &mut x.state, &ode_states, 60.0);
            ui.label(theme::muted("up", &t));
            combo(ui, &format!("instr_y_{uid}"), &mut y.state, &ode_states, 60.0);
            ui.checkbox(nullclines, "Nullclines").on_hover_text("Lines where one of the two values stops changing.");
            ui.checkbox(vector_field, "Arrows").on_hover_text("Show where the state moves next (the vector field).");
            ui.checkbox(fixed_points, "Fixed points").on_hover_text("Mark the points where the model can rest.");
            if !seeds.is_empty() && widgets::button_small(ui, widgets::Kind::Ghost, None, "Clear paths", true).clicked() {
                seeds.clear();
            }
            ui.label(theme::muted("Click to start a path", &t));
        }
        Instrument::Histogram { bins, .. } => {
            ui.label(theme::muted("Bins", &t));
            widgets::segmented(ui, bins, &[(20, "20"), (40, "40"), (80, "80")]);
        }
        Instrument::Rate { bin_ms, .. } => {
            ui.label(theme::muted("Bin", &t));
            widgets::segmented(ui, bin_ms, &[(1.0, "1 ms"), (5.0, "5 ms"), (10.0, "10 ms"), (50.0, "50 ms")]);
        }
        Instrument::Difference { a, b, abs, .. } => {
            // neuron numbers stay inside the group (counting from 0)
            let max = first_pop.as_deref().and_then(|n| pop_by_name(live.model, n)).and_then(|id| live.model.pops.get(&id)).map_or(4095, |p| p.size.saturating_sub(1));
            a.neuron = a.neuron.min(max);
            b.neuron = b.neuron.min(max);
            ui.label(theme::muted("A #", &t));
            ui.add(egui::DragValue::new(&mut a.neuron).range(0..=max));
            ui.label(theme::muted("B #", &t));
            ui.add(egui::DragValue::new(&mut b.neuron).range(0..=max));
            ui.checkbox(abs, "|A - B|");
        }
        Instrument::Gating { tau, .. } => {
            ui.checkbox(tau, "Time constants");
        }
        Instrument::Bifurcation { param, range, .. } => {
            let mut p = param.clone().unwrap_or_default();
            ui.label(theme::muted("Scan", &t));
            if combo_labeled(ui, &format!("instr_bp_{uid}"), &mut p, &live_params, 150.0) {
                *param = Some(p.clone());
                *range = None;
            }
            let sfx = param.as_deref().map(unit_sfx).unwrap_or_default();
            if let Some(r) = range {
                ui.add(egui::DragValue::new(&mut r.from).speed(0.01).prefix("from ").suffix(sfx.clone()));
                ui.add(egui::DragValue::new(&mut r.to).speed(0.01).prefix("to ").suffix(sfx));
            } else if param.is_some() && widgets::button_small(ui, widgets::Kind::Ghost, None, "Set range", true).clicked() {
                let d = comp.and_then(|c| c.params.iter().find(|q| Some(&q.name) == param.as_ref()));
                let (lo, hi) = d.and_then(|q| q.min.zip(q.max)).unwrap_or((-1.0, 1.0));
                *range = Some(spec::Range { from: lo, to: hi, n: 41 });
            }
        }
        Instrument::SweepCurve { name, range, measure, .. } => {
            let mut p = name.clone().unwrap_or_default();
            ui.label(theme::muted("Vary", &t));
            if combo_labeled(ui, &format!("instr_sp_{uid}"), &mut p, &live_params, 150.0) {
                *name = Some(p);
            }
            let sfx = name.as_deref().map(unit_sfx).unwrap_or_default();
            if let Some(r) = range {
                ui.add(egui::DragValue::new(&mut r.from).speed(1.0).prefix("from ").suffix(sfx.clone()));
                ui.add(egui::DragValue::new(&mut r.to).speed(1.0).prefix("to ").suffix(sfx));
                ui.add(egui::DragValue::new(&mut r.n).range(2..=200).suffix(" points"));
            }
            ui.label(theme::muted("Measure", &t));
            egui::ComboBox::from_id_salt(format!("instr_sm_{uid}")).selected_text(measure.label()).width(190.0).show_ui(ui, |ui| {
                for m in [SweepMeasure::IsiRate, SweepMeasure::Rate, SweepMeasure::Count] {
                    ui.selectable_value(measure, m, m.label());
                }
            });
            match &panel.job {
                Some(j) => {
                    ui.label(theme::muted(format!("Running {}/{} on the {}", j.done, j.total, j.backend), &t));
                }
                None => {
                    if widgets::button_small(ui, widgets::Kind::Primary, Some(Icon::Play), "Run sweep", true).clicked() {
                        start_sweep = true;
                    }
                }
            }
        }
        Instrument::SpaceTime { state, .. } | Instrument::Profile { state, .. } => {
            ui.label(theme::muted(format!("{state} of every neuron (recorded while this panel is open)"), &t));
        }
        Instrument::Trace { .. } | Instrument::Raster { .. } => {}
    }
    let (what, tip) = spec::help(panel.spec.help_key());
    if !what.is_empty() {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let _ = widgets::icon_button_sized(ui, Icon::Help, &format!("What this shows: {what}\n\nTry this: {tip}"), true, false, 22.0, 12.0);
        });
    }
    start_sweep
}

/// The bottom panel: tab strip, then the Scope or one instrument. Returns a neuron the Scope asked to focus.
pub fn bottom_panel_ui(ui: &mut Ui, cx: &mut PlotsCtx, st: &mut InstrumentsState, live: &InstrumentsLive) -> Option<NeuronRef> {
    let area = ui.available_rect_before_wrap();
    let t = theme::tokens(ui.ctx());
    let b: Bench = cx.bench;
    // finished sweeps
    for p in &mut st.panels {
        if let Some(j) = p.job.as_mut() {
            if let Some(d) = j.poll() {
                p.job = None;
                p.set_sweep(d);
            }
        }
    }
    if st.any_job() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    // tab strip
    let strip = Rect::from_min_size(area.min, vec2(area.width(), STRIP_H));
    let mut hdr = ui.new_child(egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let mut close: Option<usize> = None;
    let mut add: Option<&'static str> = None;
    egui::containers::Sides::new().show(
        &mut hdr,
        |ui| {
            if st.panels.is_empty() {
                ui.label(egui::RichText::new("Scope").size(13.0).strong().color(t.text));
            } else if ui.selectable_label(st.tab == 0, theme::b("Scope")).clicked() {
                st.tab = 0;
            }
            for (k, p) in st.panels.iter().enumerate() {
                let sel = st.tab == k + 1;
                let what = spec::help(p.spec.help_key()).0;
                let r = ui.selectable_label(sel, p.spec.title());
                let r = if what.is_empty() { r } else { r.on_hover_text(what) };
                if r.clicked() {
                    st.tab = k + 1;
                }
                if sel && widgets::icon_button_sized(ui, Icon::Close, "Close this instrument", true, false, 20.0, 10.0).clicked() {
                    close = Some(k);
                }
            }
        },
        |ui| {
            if !cx.lab_tools {
                return;
            }
            ui.menu_button(theme::muted("Add a plot", &t), |ui| {
                for (kind, label) in spec::MENU {
                    let why = instrument_unfit_reason(live, kind);
                    let r = ui.add_enabled(why.is_none(), egui::Button::new(label)).on_hover_text(spec::help(kind).0);
                    let r = match why {
                        Some(w) => r.on_disabled_hover_text(w),
                        None => r,
                    };
                    if r.clicked() {
                        add = Some(kind);
                        ui.close();
                    }
                }
            });
        },
    );
    if let Some(k) = close {
        st.close(k);
    }
    if let Some(kind) = add {
        if let Some(s) = new_live_spec(live, kind) {
            st.open(s);
        }
    }
    let content = Rect::from_min_max(pos2(area.min.x, area.min.y + STRIP_H + 4.0), area.max);
    let mut focus = None;
    if st.tab == 0 {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content).layout(egui::Layout::top_down(egui::Align::Min)));
        focus = plots_ui(&mut child, cx);
    } else if let Some(k) = st.tab.checked_sub(1).filter(|k| *k < st.panels.len()) {
        let refs = &mut st.refs;
        let panel = &mut st.panels[k];
        let bar = Rect::from_min_size(content.min, vec2(content.width(), TOOLBAR_H));
        let mut tb = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if toolbar(&mut tb, panel, live) {
            match live_sweep_request(&panel.spec, live).and_then(|req| sweep_backend(live).map(|be| (be, req))) {
                Ok((be, req)) => panel.job = Some(SweepJob::start(be, req)),
                Err(e) => {
                    panel.set_sweep(SweepData { param: String::new(), points: vec![], errors: vec![(f64::NAN, e)] });
                }
            }
        }
        for path in refs.missing(panel.spec.overlays()).into_iter().map(|s| s.to_string()).collect::<Vec<_>>() {
            refs.load(&path);
        }
        let inputs = live_inputs(&panel.spec, live, cx.pop_colors);
        let sweep = panel.sweep.take();
        let env = Env { data: &inputs.data, models: &inputs.models, sweep: sweep.as_ref(), refs, pop_colors: &inputs.colors };
        panel.refresh(&env, models_hash(&inputs.models), inputs.data_key, live.now_s, live.running);
        panel.sweep = sweep;
        let card = Rect::from_min_max(pos2(content.min.x, bar.max.y + 4.0), content.max);
        let id = ui.scope_id().with(("instrument", panel.uid));
        if let Some(f) = &panel.fig {
            let out = paint_figure(ui, card, f, panel.rev, &b, id, &mut panel.heat);
            if let Some(p) = out.clicked {
                panel.on_click(p);
            }
        }
    }
    ui.allocate_rect(area, Sense::hover());
    focus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_follow_instruments() {
        let c = crate::library::load_catalog().0;
        let m = NetworkModel::demo(&c);
        let (id, name) = m.pops.iter().next().map(|(i, p)| (*i, p.name.clone())).unwrap();
        let mut st = InstrumentsState::default();
        let mut probes = ProbeSet::default();
        probes.pinned.insert(id, vec![0]);
        st.open(Instrument::SpaceTime { title: None, pop: name, state: "v".into() });
        sync_pins(&mut st, &m, &mut probes, false);
        assert_eq!(probes.pinned[&id].len(), m.pops[&id].size as usize);
        st.close(0);
        sync_pins(&mut st, &m, &mut probes, false);
        // the lesson's own pin survives; ours are gone
        assert_eq!(probes.pinned.get(&id), Some(&vec![0u32]));
        st.open(Instrument::Profile { title: None, pop: m.pops[&id].name.clone(), state: "v".into(), t_ms: vec![] });
        sync_pins(&mut st, &m, &mut probes, true);
        assert_eq!(probes.pinned.get(&id), Some(&vec![0u32]), "no pins while a lesson runs");
    }

    #[test]
    fn refresh_throttles_live_data() {
        let d = InstrumentData::new(0.1);
        let models = BTreeMap::new();
        let refs = RefStore::new(None);
        let colors = BTreeMap::new();
        let env = Env { data: &d, models: &models, sweep: None, refs: &refs, pop_colors: &colors };
        let mut p = InstrumentPanel::new(Instrument::Rate { title: None, pops: vec!["x".into()], bin_ms: 10.0 });
        p.refresh(&env, 0, 1, 0.0, true);
        assert_eq!(p.rev, 1);
        p.refresh(&env, 0, 2, 0.1, true);
        assert_eq!(p.rev, 1, "recomputed within the refresh interval");
        p.refresh(&env, 0, 2, 0.3, true);
        assert_eq!(p.rev, 2);
        p.refresh(&env, 0, 3, 0.31, false);
        assert_eq!(p.rev, 3, "paused: immediate");
        p.on_click([1.0, 2.0]);
    }

    #[test]
    fn sweep_engine_choice_and_message() {
        let c = crate::library::load_catalog().0;
        let mut m = NetworkModel::demo(&c);
        assert!(sweep_runs_on_practice(&m, None), "the demo uses only practice-engine components");
        m.add_pop(&c, "book.fhn", egui::pos2(0.0, 0.0)).unwrap();
        assert!(!sweep_runs_on_practice(&m, None));
        let parts = full_engine_components(&m, &c);
        assert_eq!(parts.len(), 1, "{parts:?}");
        let t = no_engine_text(&parts);
        assert!(t.contains(&parts[0]) && t.contains("needs the full engine") && !t.contains("Julia"), "{t}");
        assert!(no_engine_text(&["A".into(), "B".into()]).contains("A, B need the full engine"));
    }

    #[test]
    fn unfit_instruments_say_why() {
        let c = crate::library::load_catalog().0;
        let m = NetworkModel::demo(&c);
        let h = crate::recording::SimHistory::new(0.1);
        let sel = Selection::default();
        let live = InstrumentsLive { model: &m, history: &h, catalog: &c, selection: &sel, running: false, now_s: 0.0, engine_name: None };
        assert!(instrument_unfit_reason(&live, "phase").unwrap().contains("two or more changing values"));
        assert_eq!(instrument_unfit_reason(&live, "rate"), None);
        assert_eq!(instrument_unfit_reason(&live, "sweep_curve"), None);
        let empty = NetworkModel::default();
        let live = InstrumentsLive { model: &empty, ..live };
        assert_eq!(instrument_unfit_reason(&live, "rate"), Some("Add a group to the network first."));
    }
}
