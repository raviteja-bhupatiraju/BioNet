//! Transport state, speed mapping and the command rules for run / pause / step / seek / build.
use bionet_proto::Command;

/// Speed tooltip (A12).
pub const SPEED_TIP: &str = "Simulation speed: left is slow motion, right is as fast as possible.";

#[derive(Clone, Debug)]
pub struct TransportState {
    pub running: bool,
    /// 0..=1, default 0.75
    pub speed_slider: f32,
    pub step_count: u32,
    pub scrub_target: Option<u64>,
    pub follow: bool,
    pub inspected_step: Option<u64>,
    pub pending_rewind: Option<u64>,
    pub replacement: Option<RecordingReplacement>,
    pub replacement_approved: bool,
}

impl Default for TransportState {
    fn default() -> Self {
        TransportState { running: false, speed_slider: 0.75, step_count: 1, scrub_target: None, follow: true, inspected_step: None, pending_rewind: None, replacement: None, replacement_approved: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportCmd {
    Run,
    Pause,
    Toggle,
    Step,
    SpeedChanged,
    SeekTo(u64),
    InspectAt(u64),
    ConfirmRewind(u64),
    Build,
}

#[derive(Clone, Copy, Debug)]
pub enum RecordingReplacement {
    Transport(TransportCmd),
    Protocol,
}

/// Slider 0..1 to biological ms per wall ms; 1.0 (right end) means "as fast as possible" (0).
pub fn speed_from_slider(s: f32) -> f64 {
    if s >= 1.0 {
        0.0
    } else {
        10f64.powf(-3.0 + 4.0 * s as f64)
    }
}

pub fn speed_label(speed: f64) -> String {
    if speed == 0.0 {
        "max".into()
    } else if speed >= 1.0 {
        format!("{speed:.1}\u{d7}")
    } else {
        format!("1/{:.0}\u{d7}", 1.0 / speed)
    }
}

pub fn transport_commands(cmd: TransportCmd, st: &mut TransportState, needs_build: bool, build: impl FnOnce() -> Vec<Command>) -> Vec<Command> {
    let speed = speed_from_slider(st.speed_slider);
    let cmd = match cmd {
        TransportCmd::Toggle => {
            if st.running {
                TransportCmd::Pause
            } else {
                TransportCmd::Run
            }
        }
        c => c,
    };
    if matches!(cmd, TransportCmd::Build) || needs_build && matches!(cmd, TransportCmd::Run | TransportCmd::Step) {
        st.inspected_step = None;
        st.scrub_target = None;
        st.follow = true;
    }
    match cmd {
        TransportCmd::Run => {
            let mut v = if needs_build { build() } else { Vec::new() };
            v.push(Command::Run { speed });
            st.running = true;
            v
        }
        TransportCmd::Pause => {
            st.running = false;
            vec![Command::Pause]
        }
        TransportCmd::Step => {
            let mut v = if st.running { vec![Command::Pause] } else { Vec::new() };
            st.running = false;
            if needs_build { v.extend(build()); }
            v.push(Command::Step { steps: st.step_count });
            v
        }
        TransportCmd::SpeedChanged => {
            if st.running {
                vec![Command::Run { speed }]
            } else {
                vec![]
            }
        }
        TransportCmd::SeekTo(s) | TransportCmd::ConfirmRewind(s) => {
            // The engine pauses on Seek (julia-engine 10.4); the app truncates its history immediately.
            st.running = false;
            vec![Command::Seek { step: s }]
        }
        TransportCmd::InspectAt(s) => {
            st.inspected_step = Some(s);
            st.follow = false;
            vec![]
        }
        TransportCmd::Build => {
            st.running = false;
            build()
        }
        TransportCmd::Toggle => unreachable!(),
    }
}

/// Read-only data the bench bar shows.
#[derive(Clone, Debug, Default)]
pub struct TransportInfo {
    pub browsing: bool,
    pub status_label: String,
    pub enabled: bool,
    pub t_ms: f64,
    pub step: u64,
    /// Oldest step still in memory (the Rewind view's left end).
    pub min_step: u64,
    pub max_step: u64,
    pub dt_ms: f64,
    pub realtime: Option<f64>,
    pub dirty: bool,
    pub last_error: Option<(String, String)>,
    /// Tooltip of disabled transport buttons.
    pub disabled_tip: &'static str,
    /// Undo and Redo; None = hidden.
    pub edit: Option<EditInfo>,
    pub protocol: Option<ProtocolInfo>,
    pub can_rewind: bool,
    /// A test run plays up to this time (ms): the bar shows "640 ms / 2 s".
    pub run_to_ms: Option<f64>,
    /// Restart plays a test run of this length (ms) on the free bench; None = it rebuilds and runs on.
    pub restart_ms: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct ProtocolInfo {
    pub duration_ms: f64,
    pub timed_changes: usize,
    pub running: bool,
    pub enabled: bool,
}

/// What the toolbar's editing group may do.
#[derive(Clone, Debug, Default)]
pub struct EditInfo {
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_tip: String,
    pub redo_tip: String,
    pub can_tidy: bool,
    pub can_flip: bool,
}

/// The toolbar's editing buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCmd {
    Undo,
    Redo,
    Tidy,
    Flip,
}

impl crate::app::BioNetApp {
    pub(crate) fn recording_replacement_ui(&mut self, ctx: &egui::Context) {
        let Some(action) = self.transport.replacement else { return };
        if self.file_window.is_some() { return; }
        let mut confirm = !self.doc.recordings_dirty;
        let mut cancel = false;
        let mut save = false;
        if !confirm {
            let response = egui::Modal::new(egui::Id::unique("replace_recording")).show(ctx, |ui| {
                ui.set_max_width(420.0);
                ui.heading("Keep this recording before restarting?");
                ui.label("The next run starts at 0 ms and replaces the current spikes and traces. Saving just the network does not keep results.");
                ui.horizontal_wrapped(|ui| {
                    cancel = ui.button("Cancel").clicked();
                    save = ui.button("Save experiment / results...").clicked();
                    confirm = ui.button("Restart and replace recording").clicked();
                });
            });
            cancel |= response.should_close();
        }
        if cancel {
            self.transport.replacement = None;
        } else if save {
            self.apply_menu(crate::filemenu::MenuAction::SaveExperiment);
        } else if confirm {
            self.transport.replacement = None;
            self.transport.replacement_approved = true;
            match action {
                RecordingReplacement::Transport(cmd) => self.run_transport(cmd),
                RecordingReplacement::Protocol => self.run_to_end(),
            }
            self.transport.replacement_approved = false;
        }
    }

    pub(crate) fn rewind_confirmation_ui(&mut self, ctx: &egui::Context) {
        let Some(step) = self.transport.pending_rewind else { return };
        let mut confirm = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::unique("confirm_rewind")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.heading("Rewind simulation?");
            ui.label("This pauses the simulation and discards recordings after the chosen time. Reviewing data with the timeline keeps it all.");
            ui.label("To keep this run, cancel and choose File > Save experiment / results first.");
            ui.horizontal(|ui| {
                cancel = ui.button("Cancel - keep recordings").clicked();
                confirm = ui.button("Rewind and discard later data").clicked();
            });
        });
        if cancel || response.should_close() {
            self.transport.pending_rewind = None;
        } else if confirm {
            self.run_transport(TransportCmd::ConfirmRewind(step));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::model::NetworkModel;

    fn build_stub() -> Vec<Command> {
        vec![Command::Build(NetworkModel::demo(&Catalog::builtin()).to_spec())]
    }
    fn rel_eq(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1e-300)
    }

    #[test]
    fn speed_mapping() {
        assert!(rel_eq(speed_from_slider(0.0), 0.001));
        assert!(rel_eq(speed_from_slider(0.5), 0.1));
        assert!(rel_eq(speed_from_slider(0.75), 1.0));
        assert_eq!(speed_from_slider(1.0), 0.0);
    }

    #[test]
    fn labels() {
        assert_eq!(speed_label(0.0), "max");
        assert_eq!(speed_label(1.0), "1.0\u{d7}");
        assert_eq!(speed_label(0.1), "1/10\u{d7}");
        assert_eq!(speed_label(0.001), "1/1000\u{d7}");
        assert_eq!(speed_label(3.1623), "3.2\u{d7}");
    }

    #[test]
    fn run_needs_build() {
        let mut st = TransportState::default();
        let v = transport_commands(TransportCmd::Run, &mut st, true, build_stub);
        assert_eq!(v.len(), 2);
        assert!(matches!(v[0], Command::Build(_)));
        assert!(matches!(v[1], Command::Run { speed } if rel_eq(speed, 1.0)));
        assert!(st.running);
    }

    #[test]
    fn toggle_pauses() {
        let mut st = TransportState { running: true, ..Default::default() };
        let v = transport_commands(TransportCmd::Toggle, &mut st, false, build_stub);
        assert!(matches!(v.as_slice(), [Command::Pause]));
        assert!(!st.running);
    }

    #[test]
    fn step_while_running() {
        let mut st = TransportState { running: true, ..Default::default() };
        let v = transport_commands(TransportCmd::Step, &mut st, false, build_stub);
        assert!(matches!(v.as_slice(), [Command::Pause, Command::Step { steps: 1 }]));
        assert!(!st.running);
    }

    #[test]
    fn step_rebuilds_changed_network_and_returns_to_latest() {
        let mut st = TransportState { running: true, inspected_step: Some(50), follow: false, ..Default::default() };
        let v = transport_commands(TransportCmd::Step, &mut st, true, build_stub);
        assert!(matches!(v.as_slice(), [Command::Pause, Command::Build(_), Command::Step { steps: 1 }]));
        assert!(!st.running);
        assert!(st.follow);
        assert!(st.inspected_step.is_none());
    }

    #[test]
    fn speed_change_paused() {
        let mut st = TransportState::default();
        assert!(transport_commands(TransportCmd::SpeedChanged, &mut st, false, build_stub).is_empty());
    }

    #[test]
    fn seek_pauses() {
        let mut st = TransportState { running: true, ..Default::default() };
        let v = transport_commands(TransportCmd::SeekTo(50), &mut st, false, build_stub);
        assert!(matches!(v.as_slice(), [Command::Seek { step: 50 }]));
        assert!(!st.running);
    }
}
