//! "Run the whole experiment" and protocol playback: exact `Step` chunks with the protocol's `SetParam`s in between, the same
//! slicing as `bionet_host::run_headless` (a change at `at_ms` is sent while the engine sits at
//! `step_at(at_ms, dt)`), plus the protocol table of the Setup tab.
use super::{PopInfo, ResearchAction, ResearchState};
use crate::app::BioNetApp;
use bionet_proto::Command;

/// Largest `Step` chunk "Run the whole experiment" sends; at most two chunks are in flight.
pub const CHUNK: u64 = 1000;

/// Step index of a time: `(at_ms / dt_ms).round()`, ties away from zero; negative or NaN -> 0
/// (identical to `bionet_host::step_at`, which is only linked with the `julia` feature).
pub fn step_at(at_ms: f64, dt_ms: f64) -> u64 {
    let k = (at_ms / dt_ms).round();
    if k.is_finite() && k > 0.0 {
        k as u64
    } else {
        0
    }
}

/// One row of the protocol table: at `at_ms`, set `name` of population `node` (document id, or `@p3` before the
/// population has one) to `value`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProtoRow {
    pub at_ms: f64,
    pub node: String,
    pub name: String,
    pub value: f64,
}

pub fn rows_from_doc(p: &bionet_doc::Protocol) -> Vec<ProtoRow> {
    p.steps
        .iter()
        .map(|s| match &s.action {
            bionet_doc::ProtocolAction::SetParam { node, name, value } => ProtoRow { at_ms: s.at_ms, node: node.clone(), name: name.clone(), value: *value },
        })
        .collect()
}

/// A running "Run the whole experiment".
#[derive(Clone, Debug)]
pub struct Playback {
    pub target: u64,
    /// Steps sent so far.
    pub sent: u64,
    /// (step, SetParam) sorted by step.
    pub schedule: Vec<(u64, Command)>,
    pub next: usize,
}

impl Playback {
    /// Commands to send now, given that the engine reports `done` steps: SetParams due at the current send
    /// position, then Step chunks that never cross the next change, with at most two chunks in flight.
    pub fn pump(&mut self, done: u64) -> Vec<Command> {
        let mut out = Vec::new();
        while self.sent < self.target && self.sent.saturating_sub(done) < 2 * CHUNK {
            while self.next < self.schedule.len() && self.schedule[self.next].0 <= self.sent {
                out.push(self.schedule[self.next].1.clone());
                self.next += 1;
            }
            let mut n = CHUNK.min(self.target - self.sent);
            if let Some((s, _)) = self.schedule.get(self.next) {
                n = n.min(s - self.sent);
            }
            out.push(Command::Step { steps: n as u32 });
            self.sent += n;
        }
        out
    }

    pub fn finished(&self, done: u64) -> bool {
        self.sent >= self.target && done >= self.target
    }
}

impl BioNetApp {
    /// Engine id of a protocol node: a population or projection document id, or `@p3`.
    fn protocol_target(&self, node: &str) -> Option<String> {
        if let Some(e) = node.strip_prefix('@') {
            return Some(e.to_string());
        }
        if let Some(p) = self.model.pops.values().find(|p| p.doc_id.as_deref() == Some(node)) {
            return Some(p.id.engine_id());
        }
        self.model.projs.values().find(|j| j.doc_id.as_deref() == Some(node)).map(|j| j.id.engine_id())
    }

    pub(crate) fn start_playback(&mut self) {
        if self.lesson.is_some() {
            self.toast("You cannot run the whole experiment during a lesson. Leave the lesson first.");
            return;
        }
        if !self.status.can_command() {
            self.toast("The engine is still starting. Try again in a moment.");
            return;
        }
        if self.model.pops.is_empty() {
            self.toast("Add a group to the network first, then run the experiment.");
            return;
        }
        if self.doc.recordings_dirty && !self.transport.replacement_approved {
            self.transport.replacement = Some(crate::transport::RecordingReplacement::Protocol);
            return;
        }
        let dt = self.model.dt_ms;
        let target = step_at(self.doc.extras.protocol.duration_ms, dt);
        if target == 0 {
            self.toast("Set a duration in the Setup tab first.");
            return;
        }
        let mut schedule = Vec::new();
        let mut skipped = 0;
        for r in rows_from_doc(&self.doc.extras.protocol) {
            match self.protocol_target(&r.node) {
                Some(pop) => schedule.push((step_at(r.at_ms, dt), Command::SetParam { pop, name: r.name, value: r.value })),
                None => skipped += 1,
            }
        }
        schedule.sort_by_key(|(s, _)| *s);
        if skipped > 0 {
            self.toast(format!("{skipped} timed change(s) name a group that is no longer in the network; they were skipped."));
        }
        if self.transport.running {
            self.outbox.push(Command::Pause);
            self.transport.running = false;
        }
        // always from a fresh build: the same start state as `bionet-cli run`
        // closes a running entry while its history is still there
        self.log_begin("run_to_end", Some(0.0));
        let build = self.do_build();
        self.outbox.extend(build);
        self.research.playback = Some(Playback { target, sent: 0, schedule, next: 0 });
        self.pump_playback();
    }

    pub(crate) fn pump_playback(&mut self) {
        let done = self.history.latest_step.unwrap_or(0);
        let Some(pb) = self.research.playback.as_mut() else { return };
        if matches!(self.status, crate::engine::EngineStatus::Failed(_)) {
            self.stop_playback("stopped: the engine failed");
            return;
        }
        let cmds = pb.pump(done);
        let fin = pb.finished(done);
        let target = pb.target;
        self.outbox.extend(cmds);
        if fin {
            self.research.playback = None;
            self.toast(format!("Experiment finished: {:.0} ms simulated", target as f64 * self.model.dt_ms));
        }
    }

    pub(crate) fn stop_playback(&mut self, why: &str) {
        if self.research.playback.take().is_some() {
            self.toast(format!("Experiment run {why}"));
        }
    }

    /// Store the protocol table; `@p3` keys get a document id for their population first.
    pub(crate) fn set_protocol(&mut self, rows: Vec<ProtoRow>) {
        let mut steps = Vec::with_capacity(rows.len());
        for r in rows {
            let node = match r.node.strip_prefix('@').and_then(crate::ids::PopId::from_engine) {
                Some(pid) => match self.ensure_pop_doc_id(pid) {
                    Some(id) => id,
                    None => continue,
                },
                None => r.node,
            };
            steps.push(bionet_doc::ProtocolStep { at_ms: r.at_ms.max(0.0), action: bionet_doc::ProtocolAction::SetParam { node, name: r.name, value: r.value } });
        }
        // the document format wants non-decreasing times
        steps.sort_by(|a, b| a.at_ms.total_cmp(&b.at_ms));
        if steps != self.doc.extras.protocol.steps {
            self.doc.extras.protocol.steps = steps;
            self.undo.rev += 1;
        }
    }

    /// The population's document id, allocating a unique one from its name when it has none yet.
    fn ensure_pop_doc_id(&mut self, pid: crate::ids::PopId) -> Option<String> {
        let taken: std::collections::BTreeSet<String> = self.model.pops.values().filter_map(|p| p.doc_id.clone()).chain(self.model.projs.values().filter_map(|j| j.doc_id.clone())).collect();
        let p = self.model.pops.get_mut(&pid)?;
        if let Some(d) = p.doc_id.clone().filter(|d| bionet_doc::is_valid_id(d)) {
            return Some(d);
        }
        let base = bionet_doc::slugify(&p.name, "pop");
        let mut id = base.clone();
        let mut n = 2;
        while taken.contains(&id) {
            id = format!("{base}_{n}");
            n += 1;
        }
        p.doc_id = Some(id.clone());
        Some(id)
    }
}

fn pop_label(pops: &[PopInfo], key: &str) -> String {
    pops.iter().find(|p| p.key == key).map_or_else(|| format!("{key} (missing)"), |p| p.name.clone())
}

/// The protocol table: one row per timed change, plus "Add change".
pub fn protocol_table_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = crate::theme::tokens(ui.ctx());
    let mut rows = st.view.protocol.clone();
    let mut changed = false;
    let mut remove = None;
    if rows.is_empty() {
        ui.label(crate::theme::muted("No timed changes. The run keeps every value as it is now.", &t));
    }
    egui::Grid::new("research_protocol").num_columns(5).spacing([6.0, 4.0]).show(ui, |ui| {
        if !rows.is_empty() {
            for h in ["At (ms)", "Group", "Parameter", "New value", ""] {
                ui.label(crate::theme::muted(h, &t));
            }
            ui.end_row();
        }
        for (k, r) in rows.iter_mut().enumerate() {
            changed |= ui.add(egui::DragValue::new(&mut r.at_ms).range(0.0..=f64::MAX).speed(1.0)).changed();
            let mut key = r.node.clone();
            egui::ComboBox::from_id_salt(("proto_pop", k)).selected_text(pop_label(&st.view.pops, &key)).width(90.0).show_ui(ui, |ui| {
                for p in &st.view.pops {
                    ui.selectable_value(&mut key, p.key.clone(), &p.name);
                }
            });
            if key != r.node {
                r.node = key;
                changed = true;
            }
            let pinfo = st.view.pops.iter().find(|p| p.key == r.node).cloned();
            let params: Vec<(String, f64, bool)> = pinfo.as_ref().map(|p| p.params.clone()).unwrap_or_default();
            let label_of = |n: &str| pinfo.as_ref().map_or_else(|| n.to_string(), |p| p.label_of(n));
            let mut name = r.name.clone();
            egui::ComboBox::from_id_salt(("proto_param", k)).selected_text(label_of(&name)).width(150.0).show_ui(ui, |ui| {
                for (n, _, live) in &params {
                    let lbl = if *live { label_of(n) } else { format!("{} (rebuild)", label_of(n)) };
                    ui.selectable_value(&mut name, n.clone(), lbl);
                }
            });
            if name != r.name {
                if let Some((_, v, _)) = params.iter().find(|(n, _, _)| *n == name) {
                    r.value = *v;
                }
                r.name = name;
                changed = true;
            }
            changed |= ui.add(egui::DragValue::new(&mut r.value).speed(0.1)).changed();
            if crate::widgets::icon_button_sized(ui, crate::icons::Icon::Close, "Remove this change", true, false, 20.0, 10.0).clicked() {
                remove = Some(k);
            }
            ui.end_row();
        }
    });
    if let Some(k) = remove {
        rows.remove(k);
        changed = true;
    }
    if let Some(p) = st.view.pops.first() {
        if crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, None, "+ Add change", true).clicked() {
            let (name, value) = p.params.iter().find(|(_, _, live)| *live).or(p.params.first()).map(|(n, v, _)| (n.clone(), *v)).unwrap_or_default();
            let at = rows.last().map_or(st.view.duration_ms / 2.0, |r| r.at_ms);
            rows.push(ProtoRow { at_ms: at, node: p.key.clone(), name, value });
            changed = true;
        }
    }
    if changed {
        st.view.protocol = rows.clone();
        st.pending.push(ResearchAction::SetProtocol(rows));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_sum_to_target_and_stop_at_changes() {
        let sp = |v| Command::SetParam { pop: "p1".into(), name: "i_e".into(), value: v };
        let mut pb = Playback { target: 2500, sent: 0, schedule: vec![(0, sp(1.0)), (1200, sp(2.0))], next: 0 };
        let mut all = Vec::new();
        let mut done = 0;
        while !pb.finished(done) {
            all.extend(pb.pump(done));
            done = pb.sent;
        }
        let mut pos = 0u64;
        let mut at = Vec::new();
        for c in &all {
            match c {
                Command::Step { steps } => pos += *steps as u64,
                Command::SetParam { value, .. } => at.push((pos, *value)),
                _ => {}
            }
        }
        assert_eq!(pos, 2500);
        assert_eq!(at, vec![(0, 1.0), (1200, 2.0)]);
        assert!(all.iter().all(|c| !matches!(c, Command::Step { steps } if *steps as u64 > CHUNK)));
    }

    #[test]
    fn step_at_matches_host_rounding() {
        assert_eq!(step_at(100.0, 0.1), 1000);
        assert_eq!(step_at(0.05, 0.1), 1);
        assert_eq!(step_at(-1.0, 0.1), 0);
        assert_eq!(step_at(f64::NAN, 0.1), 0);
    }
}
