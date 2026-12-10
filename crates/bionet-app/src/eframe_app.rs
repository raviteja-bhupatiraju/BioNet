//! eframe integration (feature `gui`).
use crate::app::BioNetApp;
use bionet_proto::Command;

pub struct EframeApp {
    pub inner: BioNetApp,
}

impl eframe::App for EframeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let cpu = frame.info().cpu_usage;
        self.inner.frame(ui, cpu);
    }

    fn on_exit(&mut self) {
        if !self.inner.dirty() {
            self.inner.discard_autosave();
        }
        self.inner.engine.send(Command::Shutdown);
    }
}
