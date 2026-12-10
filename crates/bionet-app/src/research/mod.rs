//! Research panel: Setup (DockTab::Run) / Sweep / Log dock tabs, protocol playback, status bar. Owner: WP-C.
//!
//! The tab bodies only see `ResearchState` (the `SidedockCtx::research` closure borrows nothing else of the app).
//! `research_tick` copies what they show into `ResearchState::view` before the UI runs, and the tabs push
//! `ResearchAction`s that the next `research_tick` applies to the app.
pub mod log;
pub mod protocol;
pub mod run;
pub mod status;
pub mod sweep_ui;

use crate::app::BioNetApp;
use crate::ids::PopId;
use crate::sidedock::DockTab;
use crate::transport::TransportCmd;

/// One population as the Research tabs show it.
#[derive(Clone, Debug, PartialEq)]
pub struct PopInfo {
    pub id: PopId,
    pub name: String,
    /// Protocol key: the document id, or `@p3` (engine id) until the population gets one.
    pub key: String,
    /// (name, current value, live = changeable while running)
    pub params: Vec<(String, f64, bool)>,
    /// (name, label shown to the student, unit) of every parameter, in the order of `params`.
    pub param_meta: Vec<(String, String, String)>,
}

impl PopInfo {
    /// "Steady push (input current) (i_e)" style label of a parameter (its name when there is no friendly label).
    pub fn label_of(&self, name: &str) -> String {
        self.param_meta.iter().find(|m| m.0 == name).map_or_else(|| name.to_string(), |m| m.1.clone())
    }
    /// Unit label of a parameter ("" when dimensionless or unknown).
    pub fn unit_of(&self, name: &str) -> String {
        self.param_meta.iter().find(|m| m.0 == name).map(|m| m.2.clone()).unwrap_or_default()
    }
}

/// Snapshot of the app taken by `research_tick` for the tab bodies.
#[derive(Clone, Debug, Default)]
pub struct ResearchView {
    pub seed: u64,
    pub dt_ms: f64,
    pub duration_ms: f64,
    pub title: String,
    pub description: String,
    pub protocol: Vec<protocol::ProtoRow>,
    pub pops: Vec<PopInfo>,
    pub t_ms: f64,
    pub can_command: bool,
    pub in_lesson: bool,
    pub needs_build: bool,
    /// (steps done, steps total) of a running "Run the whole experiment".
    pub playback: Option<(u64, u64)>,
    pub doc_path: Option<std::path::PathBuf>,
    /// A sweep of the live network runs on the practice engine (one point at a time).
    pub sweep_on_practice: bool,
}

/// What the tabs ask the app to do (applied by the next `research_tick`).
#[derive(Clone, Debug, PartialEq)]
pub enum ResearchAction {
    SetSeed(u64),
    SetDt(f64),
    SetDuration(f64),
    SetTitle(String),
    SetDescription(String),
    SetProtocol(Vec<protocol::ProtoRow>),
    RunToEnd,
    StopPlayback,
    StartSweep,
    ExportSweepCsv,
    ExportSweepSpec,
    OpenSweepInstrument,
    OpenFolder(std::path::PathBuf),
    AddNote(String),
}

/// All Research-panel state kept on the app (`app.research`).
#[derive(Default)]
pub struct ResearchState {
    pub view: ResearchView,
    pub pending: Vec<ResearchAction>,
    pub playback: Option<protocol::Playback>,
    pub sweep: sweep_ui::SweepForm,
    pub log: log::LogState,
    pub rtf: status::RtfMeter,
    /// Text the Log tab's note box holds.
    pub note_draft: String,
}

impl std::fmt::Debug for ResearchState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResearchState").field("view", &self.view).field("pending", &self.pending).field("log", &self.log.entries.len()).finish()
    }
}

impl BioNetApp {
    /// Called once per frame in `frame`, right after `lesson_tick`: applies tab actions, drives "Run the whole experiment",
    /// polls the sweep job, keeps the experiment log and refreshes the tabs' snapshot.
    pub(crate) fn research_tick(&mut self) {
        for a in std::mem::take(&mut self.research.pending) {
            self.apply_research(a);
        }
        self.pump_playback();
        self.sweep_form_defaults();
        self.poll_sweep();
        self.log_tick();
        let (now, t) = (self.now_s, self.history.t_ms());
        self.research.rtf.sample(now, t, self.transport.running || self.research.playback.is_some());
        self.refresh_research_view();
    }

    /// Called in `run_transport` after the lesson intercept; true = the command was handled here.
    /// While "Run the whole experiment" plays, Pause (and Space) stop it; any other transport command stops it and runs normally.
    pub(crate) fn research_transport_intercept(&mut self, cmd: TransportCmd) -> bool {
        if self.research.playback.is_none() {
            return false;
        }
        match cmd {
            TransportCmd::SpeedChanged => false,
            TransportCmd::Pause | TransportCmd::Toggle => {
                self.stop_playback("stopped");
                true
            }
            _ => {
                self.stop_playback("stopped");
                false
            }
        }
    }

    /// Simulation > run the whole experiment (Ctrl+F5): rebuild, then run exactly `duration / dt` steps, applying
    /// the protocol's parameter changes at their times.
    pub fn run_to_end(&mut self) {
        self.start_playback();
    }

    /// Open a Research dock tab (Setup, Sweep or Log): File > Document properties, Simulation > Seed and time step,
    /// Tools > Parameter sweep / Experiment log. Switches to the Research workspace, where those tabs live.
    pub fn open_research_tab(&mut self, tab: DockTab) {
        if self.workspace != crate::workspace::Workspace::Research {
            // not saved as the start workspace: the student only looked at it (Ctrl+2 goes back)
            self.enter_workspace(crate::workspace::Workspace::Research);
            self.toast("Opened the Analyze workspace. Ctrl+2 goes back to Sandbox.");
        }
        self.dock_tab = tab;
    }

    /// Tools > Add instrument (kinds from `instruments::spec::MENU`): opens it in the bottom panel, or says which
    /// group it needs.
    pub fn add_instrument(&mut self, kind: &'static str) {
        let (why, spec) = {
            let live = crate::instruments::InstrumentsLive {
                model: &self.model,
                history: &self.history,
                catalog: &self.catalog,
                selection: &self.selection,
                running: self.transport.running,
                now_s: self.now_s,
                engine_name: self.engine_name.as_deref(),
            };
            (crate::instruments::instrument_unfit_reason(&live, kind), crate::instruments::new_live_spec(&live, kind))
        };
        let label = crate::instruments::add_menu_entries().iter().find(|(k, _)| *k == kind).map_or(kind, |(_, l)| *l);
        match (why, spec) {
            (Some(w), _) => self.toast(format!("{label}: {w}")),
            (None, Some(s)) => {
                self.instruments.open(s);
            }
            (None, None) => self.toast(format!("{label}: add a group to the network first.")),
        }
    }

    fn apply_research(&mut self, a: ResearchAction) {
        match a {
            ResearchAction::SetSeed(s) => self.set_seed(s),
            ResearchAction::SetDt(dt) => self.set_dt(dt),
            ResearchAction::SetDuration(d) => {
                if d.is_finite() && d > 0.0 && d != self.doc.extras.protocol.duration_ms {
                    self.doc.extras.protocol.duration_ms = d;
                    self.undo.rev += 1;
                    self.research.log.note_change("Change duration");
                }
            }
            ResearchAction::SetTitle(t) => {
                if t != self.doc.title {
                    self.doc.extras.meta.title = t.clone();
                    self.doc.title = t;
                    self.undo.rev += 1;
                }
            }
            ResearchAction::SetDescription(d) => {
                if d != self.doc.extras.meta.description {
                    self.doc.extras.meta.description = d;
                    self.undo.rev += 1;
                }
            }
            ResearchAction::SetProtocol(rows) => {
                self.set_protocol(rows);
                self.research.log.note_change("Change timed changes");
            }
            ResearchAction::RunToEnd => self.run_to_end(),
            ResearchAction::StopPlayback => self.stop_playback("stopped"),
            ResearchAction::StartSweep => self.start_sweep(),
            ResearchAction::ExportSweepCsv => self.export_sweep_csv(),
            ResearchAction::ExportSweepSpec => self.export_sweep_spec(),
            ResearchAction::OpenSweepInstrument => self.open_sweep_instrument(),
            ResearchAction::OpenFolder(dir) => {
                if let Err(e) = crate::guide::open_in_os(&dir) {
                    self.toast(format!("Could not open the folder: {e}"));
                }
            }
            ResearchAction::AddNote(text) => self.add_log_note(&text),
        }
    }

    /// Set the seed (part of `structure_hash`, so the network needs a rebuild afterwards).
    pub fn set_seed(&mut self, seed: u64) {
        if seed != self.model.seed {
            // coalesce a drag of the seed field into one undo step (sealed on pointer release)
            self.undo.record("Change seed", Some(crate::undo::UndoKey::LessonControl("research".into(), "seed".into())), &self.model);
            self.model.seed = seed;
        }
    }

    /// Set the time step (ms); ignored unless finite and in (0, 10].
    pub fn set_dt(&mut self, dt: f64) {
        if dt.is_finite() && dt > 0.0 && dt <= 10.0 && dt != self.model.dt_ms {
            self.undo.record("Change time step", Some(crate::undo::UndoKey::Dt), &self.model);
            self.model.dt_ms = dt;
        }
    }

    fn refresh_research_view(&mut self) {
        let pops = self
            .model
            .pops
            .values()
            .map(|p| {
                let ir = self.catalog.get(&p.component);
                let live = |n: &str| ir.and_then(|c| c.params.iter().find(|d| d.name == n)).is_some_and(|d| d.live);
                PopInfo {
                    id: p.id,
                    name: p.name.clone(),
                    key: p.doc_id.clone().unwrap_or_else(|| format!("@{}", p.id.engine_id())),
                    params: p.params.iter().map(|(n, v)| (n.clone(), *v, live(n))).collect(),
                    param_meta: p
                        .params
                        .iter()
                        .map(|(n, _)| {
                            let unit = ir.and_then(|c| c.params.iter().find(|d| d.name == *n)).map(|d| d.unit_label.clone()).filter(|u| u != "1").unwrap_or_default();
                            (n.clone(), crate::instruments::param_label(&p.component, n), unit)
                        })
                        .collect(),
                }
            })
            .collect::<Vec<_>>();
        let needs_build = self.needs_build();
        let sweep_on_practice = crate::instruments::sweep_runs_on_practice(&self.model, self.engine_name.as_deref());
        let v = &mut self.research.view;
        v.seed = self.model.seed;
        v.dt_ms = self.model.dt_ms;
        v.duration_ms = self.doc.extras.protocol.duration_ms;
        v.title = self.doc.title.clone();
        v.description = self.doc.extras.meta.description.clone();
        v.protocol = protocol::rows_from_doc(&self.doc.extras.protocol);
        v.pops = pops;
        v.t_ms = self.history.t_ms();
        v.can_command = self.status.can_command();
        v.in_lesson = self.lesson.is_some();
        v.needs_build = needs_build;
        v.playback = self.research.playback.as_ref().map(|p| (self.history.latest_step.unwrap_or(0).min(p.target), p.target));
        v.doc_path = self.doc.path.clone();
        v.sweep_on_practice = sweep_on_practice;
    }
}

/// Body of the Setup / Sweep / Log dock tabs (called through `SidedockCtx::research`).
pub fn tab_ui(ui: &mut egui::Ui, state: &mut ResearchState, tab: DockTab) {
    let before = state.pending.len();
    // the dock scrolls the tab body
    match tab {
        DockTab::Sweep => sweep_ui::sweep_tab_ui(ui, state),
        DockTab::Log => log::log_tab_ui(ui, state),
        _ => run::run_tab_ui(ui, state),
    }
    if state.pending.len() != before || state.playback.is_some() || state.sweep.job.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests;
