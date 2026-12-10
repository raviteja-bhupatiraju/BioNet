//! Status bar content (Research workspace, optional in Lab): engine and version, compute device, the `Built` numbers,
//! seed, time step, measured real-time factor and a warning when the recorded history is full.
use crate::app::{BioNetApp, BuiltInfo};
use crate::recording::{MAX_SPIKES, MAX_TRACE_SAMPLES};
use crate::theme;
use std::collections::VecDeque;

/// Height of the status bar row.
pub const STATUS_BAR_H: f32 = 24.0;

/// Simulated ms per wall-clock ms over the last second.
#[derive(Clone, Debug, Default)]
pub struct RtfMeter {
    samples: VecDeque<(f64, f64)>,
    pub value: Option<f64>,
}

impl RtfMeter {
    pub fn sample(&mut self, now_s: f64, t_ms: f64, active: bool) {
        if !active {
            self.samples.clear();
            return;
        }
        if self.samples.back().is_some_and(|(_, t)| t_ms < *t) {
            self.samples.clear(); // rebuilt or rewound
        }
        self.samples.push_back((now_s, t_ms));
        while self.samples.len() > 2 && self.samples.front().is_some_and(|(s, _)| now_s - s > 1.0) {
            self.samples.pop_front();
        }
        if let (Some(a), Some(b)) = (self.samples.front(), self.samples.back()) {
            let wall_ms = (b.0 - a.0) * 1000.0;
            if wall_ms >= 200.0 {
                self.value = Some((b.1 - a.1) / wall_ms);
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatusInfo {
    pub engine: String,
    pub backend: String,
    pub built: Option<BuiltInfo>,
    pub seed: u64,
    pub dt_ms: f64,
    pub realtime: Option<f64>,
    pub history_full: Option<String>,
}

pub fn fmt_bytes(b: u64) -> String {
    const K: f64 = 1024.0;
    let f = b as f64;
    if f >= K * K * K {
        format!("{:.1} GB", f / (K * K * K))
    } else if f >= K * K {
        format!("{:.1} MB", f / (K * K))
    } else if f >= K {
        format!("{:.0} KB", f / K)
    } else {
        format!("{b} B")
    }
}

/// "12,345"
pub fn fmt_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn fmt_rtf(r: f64) -> String {
    if r >= 10.0 {
        format!("{r:.0}\u{d7} real time")
    } else if r >= 0.1 {
        format!("{r:.2}\u{d7} real time")
    } else {
        format!("{r:.4}\u{d7} real time")
    }
}

/// Start of the status-bar item that names the full engine's compute device; the bar adds its hover text to it.
pub const COMPUTE_DEVICE_PREFIX: &str = "Compute device";

/// Student-facing engine name, the same words as the engine pill (splash::BUILTIN_NAME / FULL_NAME); other names unchanged.
pub fn engine_display_name(n: &str) -> String {
    match n {
        "bionet-ref" => crate::splash::BUILTIN_NAME.into(),
        "bionet-julia" => crate::splash::FULL_NAME.into(),
        other => other.to_string(),
    }
}

impl StatusInfo {
    /// The bar's items, left to right.
    pub fn items(&self) -> Vec<String> {
        let mut v = vec![self.engine.clone(), self.backend.clone()];
        match self.built {
            Some(b) => v.push(format!("{} neurons \u{b7} {} synapses \u{b7} {}", fmt_count(b.neurons), fmt_count(b.synapses), fmt_bytes(b.bytes))),
            None => v.push("network not built yet".into()),
        }
        v.push(format!("seed {}", self.seed));
        v.push(format!("time step {} ms", super::run::fmt_num(self.dt_ms)));
        if let Some(r) = self.realtime {
            v.push(fmt_rtf(r));
        }
        v
    }
}

impl BioNetApp {
    pub fn status_info(&self) -> StatusInfo {
        let engine = match (&self.engine_name, &self.engine_version) {
            (Some(n), Some(v)) => format!("{} {v}", engine_display_name(n)),
            (Some(n), None) => engine_display_name(n),
            (None, _) => format!("Engine {}", self.status.label()),
        };
        let practice = self.engine_name.as_deref() == Some("bionet-ref");
        let backend = if practice {
            "CPU (built-in engine)".to_string()
        } else {
            match self.settings.backend {
                crate::settings::Backend::Auto => format!("{COMPUTE_DEVICE_PREFIX}: auto"),
                crate::settings::Backend::Cpu => format!("{COMPUTE_DEVICE_PREFIX}: CPU"),
                crate::settings::Backend::Gpu => format!("{COMPUTE_DEVICE_PREFIX}: GPU (graphics card)"),
            }
        };
        let h = &self.history;
        let traces_full = h.traces.values().any(|t| t.steps.len() >= MAX_TRACE_SAMPLES);
        // a Path lesson's live run fills the history as it should: no amber alarm there (DN16)
        let path_lesson = self.path_stage().is_some();
        let history_full = match (h.spikes.len() >= MAX_SPIKES && !path_lesson, traces_full && !path_lesson) {
            (true, true) => Some("History full: the oldest spikes and trace samples are being dropped".to_string()),
            (true, false) => Some(format!("History full: only the newest {} spikes are kept", fmt_count(MAX_SPIKES as u64))),
            (false, true) => Some(format!("History full: only the newest {} samples per trace are kept", fmt_count(MAX_TRACE_SAMPLES as u64))),
            (false, false) => None,
        };
        let running = self.transport.running || self.research.playback.is_some();
        StatusInfo {
            engine,
            backend,
            built: if self.status.is_built() { self.last_built } else { None },
            seed: self.model.seed,
            dt_ms: self.model.dt_ms,
            realtime: if running { self.research.rtf.value } else { None },
            history_full,
        }
    }

    /// Draw the status bar row (the caller puts it in a bottom panel of height `STATUS_BAR_H`).
    pub fn status_bar_ui(&self, ui: &mut egui::Ui) {
        status_bar_ui(ui, &self.status_info());
    }
}

pub fn status_bar_ui(ui: &mut egui::Ui, info: &StatusInfo) {
    ui.horizontal_centered(|ui| status_bar_contents(ui, info));
}

/// The bar's items into a horizontal `ui` (the workspace's status bar shell calls this).
pub fn status_bar_contents(ui: &mut egui::Ui, info: &StatusInfo) {
    let t = theme::tokens(ui.ctx());
    ui.spacing_mut().item_spacing.x = 14.0;
    for (k, s) in info.items().into_iter().enumerate() {
        let r = ui.label(theme::muted(s, &t).size(12.0));
        if k == 1 && info.backend.starts_with(COMPUTE_DEVICE_PREFIX) {
            r.on_hover_text("The processor the full engine computes on. Change it in Settings > Advanced (the gear at the top right); it applies the next time BioNet starts.");
        }
    }
    if let Some(w) = &info.history_full {
        ui.label(egui::RichText::new(w.clone()).size(12.0).color(t.warning)).on_hover_text("Export the data now, or rebuild to start a fresh recording.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(fmt_count(1234567), "1,234,567");
        assert_eq!(fmt_count(12), "12");
        assert_eq!(fmt_bytes(3 * 1024 * 1024), "3.0 MB");
        let mut m = RtfMeter::default();
        m.sample(0.0, 0.0, true);
        m.sample(0.5, 50.0, true);
        assert_eq!(m.value, Some(0.1));
        m.sample(0.6, 0.0, false);
        assert_eq!(m.value, Some(0.1), "kept while paused; the bar hides it");
    }

    #[test]
    fn plain_status_items() {
        assert_eq!(engine_display_name("bionet-julia"), "Full engine");
        assert_eq!(engine_display_name("bionet-ref"), "Built-in engine");
        assert_eq!(engine_display_name("mock"), "mock");
        let s = StatusInfo { engine: "Full engine 1".into(), backend: "Compute device: auto".into(), built: None, seed: 3, dt_ms: 0.1, realtime: None, history_full: None };
        assert_eq!(s.items(), vec!["Full engine 1", "Compute device: auto", "network not built yet", "seed 3", "time step 0.1 ms"]);
    }
}
