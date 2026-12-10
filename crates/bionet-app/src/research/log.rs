//! Experiment log (Log tab): one automatic entry per run, plus free-text notes. Kept in a `name.bionet-log.jsonl`
//! sidecar next to the document (one JSON object per line), so the document format does not change.
use super::{ResearchAction, ResearchState};
use crate::app::BioNetApp;
use crate::theme;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    /// Wall-clock time, "2026-11-14 09:30 UTC".
    pub time: String,
    pub unix_s: u64,
    /// "run", "run_to_end" or "note".
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// Edits since the previous run (undo labels).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<String>,
    /// (group, mean firing rate in Hz over the run)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rates_hz: Vec<(String, f64)>,
}

/// A run that started and has not stopped yet.
#[derive(Clone, Debug)]
pub struct OpenRun {
    pub kind: &'static str,
    pub from_ms: f64,
    pub seed: u64,
    pub dt_ms: f64,
    pub unix_s: u64,
    pub changes: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct LogState {
    pub entries: Vec<LogEntry>,
    pub open: Option<OpenRun>,
    /// Sidecar the entries are written to (None while the document has no file).
    pub path: Option<PathBuf>,
    doc_path: Option<PathBuf>,
    changes: Vec<String>,
    last_rev: u64,
    last_len: usize,
    last_label: Option<String>,
}

impl LogState {
    pub fn note_change(&mut self, label: &str) {
        if self.changes.last().map(String::as_str) != Some(label) {
            self.changes.push(label.to_string());
        }
    }
}

/// `x.bionet.json` -> `x.bionet-log.jsonl` (other names: `<stem>.bionet-log.jsonl`).
pub fn sidecar_path(doc: &Path) -> PathBuf {
    let name = doc.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let stem = name.strip_suffix(".bionet.json").map(str::to_string).unwrap_or_else(|| doc.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "network".into()));
    doc.with_file_name(format!("{stem}.bionet-log.jsonl"))
}

/// Entries of a sidecar; a missing file is empty, unreadable lines are skipped.
pub fn read_log(path: &Path) -> Vec<LogEntry> {
    std::fs::read_to_string(path).map(|s| s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default()
}

pub fn append_log(path: &Path, entries: &[LogEntry]) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    let mut s = String::new();
    for e in entries {
        s.push_str(&serde_json::to_string(e).map_err(std::io::Error::other)?);
        s.push('\n');
    }
    f.write_all(s.as_bytes())
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn format_time(unix_s: u64) -> String {
    let (y, m, d) = crate::filemenu::civil_from_days((unix_s / 86_400) as i64);
    let s = unix_s % 86_400;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", s / 3600, s / 60 % 60)
}

/// "just now", "5 min ago", "2 h ago", "1 day ago", "3 days ago" (the log stores UTC; this keeps the time zone out).
pub fn ago(now_s: u64, then_s: u64) -> String {
    let d = now_s.saturating_sub(then_s);
    match d {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", d / 60),
        3600..=86_399 => format!("{} h ago", d / 3600),
        _ if d / 86_400 == 1 => "1 day ago".into(),
        _ => format!("{} days ago", d / 86_400),
    }
}

/// "bionet-ref 1" -> "Built-in engine 1": the stored engine text with the student-facing engine name.
pub fn engine_entry_text(s: &str) -> String {
    match s.split_once(' ') {
        Some((n, v)) => format!("{} {v}", super::status::engine_display_name(n)),
        None => super::status::engine_display_name(s),
    }
}

/// Heading word of an entry kind.
pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "note" => "Note",
        "run_to_end" | "Run to end" => "Whole experiment",
        _ => "Run",
    }
}

/// The grey line under a run entry: time span, seed, time step and engine.
pub fn entry_detail_line(e: &LogEntry) -> Option<String> {
    let (a, b) = (e.from_ms?, e.to_ms?);
    let mut s = format!("{a:.0}\u{2013}{b:.0} ms simulated");
    if let Some(seed) = e.seed {
        s.push_str(&format!(" \u{b7} seed {seed}"));
    }
    if let Some(dt) = e.dt_ms {
        s.push_str(&format!(" \u{b7} time step {} ms", super::run::fmt_num(dt)));
    }
    if let Some(en) = &e.engine {
        s.push_str(&format!(" \u{b7} {}", engine_entry_text(en)));
    }
    Some(s)
}

impl BioNetApp {
    /// Bind the sidecar to the document, collect edit labels, open and close run entries.
    pub(crate) fn log_tick(&mut self) {
        if self.doc.path != self.research.log.doc_path {
            let lg = &mut self.research.log;
            let had_file = lg.doc_path.is_some();
            lg.doc_path = self.doc.path.clone();
            lg.path = lg.doc_path.as_deref().map(sidecar_path);
            match lg.path.clone() {
                // an unsaved document got its first file: keep its log and write it out
                Some(p) if !had_file && !lg.entries.is_empty() => {
                    let mut all = read_log(&p);
                    if append_log(&p, &lg.entries).is_ok() {
                        all.extend(std::mem::take(&mut lg.entries));
                        lg.entries = all;
                    }
                }
                Some(p) => lg.entries = read_log(&p),
                None => lg.entries.clear(),
            }
        }
        if self.undo.rev != self.research.log.last_rev {
            let (len, label) = (self.undo.undo_len(), self.undo.undo_label().map(str::to_string));
            let lg = &mut self.research.log;
            if len < lg.last_len {
                lg.note_change("Undo");
            } else if let Some(l) = label.as_deref().filter(|_| len > lg.last_len || label != lg.last_label) {
                lg.note_change(l);
            }
            lg.last_rev = self.undo.rev;
            lg.last_len = len;
            lg.last_label = label;
        }
        let active = self.transport.running || self.research.playback.is_some();
        match (active, self.research.log.open.is_some()) {
            (true, false) => self.log_begin("run", None),
            (false, true) => self.log_finish(),
            _ => {}
        }
    }

    /// Open a run entry (`from_ms`: None = the current time). Closes a still-open one first.
    pub(crate) fn log_begin(&mut self, kind: &'static str, from_ms: Option<f64>) {
        if self.research.log.open.is_some() {
            self.log_finish();
        }
        let changes = std::mem::take(&mut self.research.log.changes);
        self.research.log.open = Some(OpenRun { kind, from_ms: from_ms.unwrap_or_else(|| self.history.t_ms()), seed: self.model.seed, dt_ms: self.model.dt_ms, unix_s: unix_now(), changes });
    }

    pub(crate) fn log_finish(&mut self) {
        let Some(o) = self.research.log.open.take() else { return };
        let to = self.history.t_ms();
        if to - o.from_ms < o.dt_ms * 0.5 {
            // nothing ran: keep the edits for the next entry
            let mut ch = o.changes;
            ch.append(&mut self.research.log.changes);
            self.research.log.changes = ch;
            return;
        }
        let dt = self.history.dt_ms;
        let w = bionet_analysis::Window::new(o.from_ms, to + dt * 0.5);
        let rates_hz = self
            .model
            .pops
            .values()
            .map(|p| {
                let sp: Vec<(u32, f64)> = self.history.spikes.iter().filter(|s| s.pop == p.id).map(|s| (s.idx, s.step as f64 * dt)).filter(|(_, t)| *t > o.from_ms).collect();
                (p.name.clone(), (bionet_analysis::rate_hz(&sp, None, p.size as usize, w) * 1e4).round() / 1e4)
            })
            .collect();
        let engine = self.engine_name.as_ref().map(|n| match &self.engine_version {
            Some(v) => format!("{n} {v}"),
            None => n.clone(),
        });
        let e = LogEntry {
            time: format_time(o.unix_s),
            unix_s: o.unix_s,
            kind: o.kind.into(),
            text: String::new(),
            seed: Some(o.seed),
            dt_ms: Some(o.dt_ms),
            from_ms: Some(o.from_ms),
            to_ms: Some(to),
            engine,
            changes: o.changes,
            rates_hz,
        };
        self.push_log(e);
    }

    pub(crate) fn add_log_note(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let now = unix_now();
        let e = LogEntry { time: format_time(now), unix_s: now, kind: "note".into(), text: text.into(), seed: None, dt_ms: None, from_ms: None, to_ms: None, engine: None, changes: vec![], rates_hz: vec![] };
        self.push_log(e);
    }

    fn push_log(&mut self, e: LogEntry) {
        if let Some(p) = &self.research.log.path {
            if let Err(err) = append_log(p, std::slice::from_ref(&e)) {
                self.toast(format!("Could not write the experiment log: {err}"));
            }
        }
        self.research.log.entries.push(e);
    }
}

pub fn log_tab_ui(ui: &mut egui::Ui, st: &mut ResearchState) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(6.0);
    ui.label(theme::b("Experiment log").size(14.0));
    ui.label(theme::muted("Every run adds an entry: when, seed, time step, what you changed before it and the firing rates.", &t));
    match st.log.path.clone() {
        Some(p) => {
            ui.label(theme::muted(format!("Kept in {}", p.display()), &t));
            if crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, None, "Open folder", true).on_hover_text("Show the folder with the log file in your file manager").clicked() {
                if let Some(dir) = p.parent() {
                    st.pending.push(ResearchAction::OpenFolder(dir.to_path_buf()));
                }
            }
        }
        None => {
            ui.label(theme::muted("Save the network to keep this log in a file next to it.", &t));
        }
    }
    ui.add_space(4.0);
    ui.add(egui::TextEdit::multiline(&mut st.note_draft).desired_rows(2).desired_width(f32::INFINITY).hint_text("Write a note"));
    if crate::widgets::button_small(ui, crate::widgets::Kind::Secondary, None, "Add note", !st.note_draft.trim().is_empty()).clicked() {
        st.pending.push(ResearchAction::AddNote(std::mem::take(&mut st.note_draft)));
    }
    ui.add_space(6.0);
    if st.log.entries.is_empty() {
        ui.label(theme::muted("No entries yet. Run the network to add one.", &t));
    }
    let now = unix_now();
    for e in st.log.entries.iter().rev() {
        ui.separator();
        let what = kind_label(&e.kind);
        ui.label(theme::b(format!("{what} \u{b7} {} ({})", e.time, ago(now, e.unix_s))));
        if !e.text.is_empty() {
            ui.label(&e.text);
        }
        if let Some(s) = entry_detail_line(e) {
            ui.label(theme::muted(s, &t));
        }
        if !e.changes.is_empty() {
            ui.label(theme::muted(format!("Changed: {}", e.changes.join(", ")), &t));
        }
        if !e.rates_hz.is_empty() {
            let r: Vec<String> = e.rates_hz.iter().map(|(n, v)| format!("{n} {v:.1} Hz")).collect();
            ui.label(theme::muted(format!("Rates: {}", r.join(", ")), &t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_lines_are_plain() {
        assert_eq!(ago(1000, 1000), "just now");
        assert_eq!(ago(1000 + 120, 1000), "2 min ago");
        assert_eq!(ago(1000 + 7200, 1000), "2 h ago");
        assert_eq!(ago(1000 + 86_400, 1000), "1 day ago");
        assert_eq!(ago(1000 + 3 * 86_400, 1000), "3 days ago");
        assert_eq!(engine_entry_text("bionet-ref 1"), "Built-in engine 1");
        assert_eq!(engine_entry_text("bionet-julia"), "Full engine");
        let e = LogEntry { time: "t".into(), unix_s: 0, kind: "run".into(), text: String::new(), seed: Some(4), dt_ms: Some(0.1), from_ms: Some(0.0), to_ms: Some(50.0), engine: Some("bionet-ref 1".into()), changes: vec![], rates_hz: vec![] };
        assert_eq!(entry_detail_line(&e).as_deref(), Some("0\u{2013}50 ms simulated \u{b7} seed 4 \u{b7} time step 0.1 ms \u{b7} Built-in engine 1"));
        assert_eq!(kind_label("run_to_end"), "Whole experiment");
    }
}
