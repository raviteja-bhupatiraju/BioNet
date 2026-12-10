//! "Watch demo": a scripted replay of a step's cues on the real canvas.
use crate::app::BioNetApp;
use crate::ids::{NeuronRef, SelItem};
use crate::model::NetworkModel;
use crate::problems::Target;
use crate::selection::Selection;
use crate::shortcuts::AppCommand;
use crate::transport::TransportCmd;
use bionet_lesson::DemoAction;
use egui::vec2;

pub struct DemoRun {
    pub step: usize,
    pub start_s: f64,
    pub next: usize,
    pub caption: Option<String>,
    pub end_ms: f64,
    pub saved_model: NetworkModel,
    pub saved_selection: Selection,
}

impl BioNetApp {
    pub fn start_demo(&mut self) {
        let now = self.now_s;
        let Some(run) = self.lesson.as_ref() else { return };
        let step = &run.lesson.steps[run.current];
        if step.demo.is_empty() || run.capture.is_some() || run.demo.is_some() {
            return;
        }
        let end_ms = step.demo.last().map_or(0.0, |c| c.at_ms) + 1500.0;
        let d = DemoRun {
            step: run.current,
            start_s: now,
            next: 0,
            caption: None,
            end_ms,
            saved_model: self.model.clone(),
            saved_selection: self.selection.clone(),
        };
        if let Some(run) = self.lesson.as_mut() {
            run.demo = Some(d);
        }
    }

    pub fn stop_demo(&mut self) {
        let Some(d) = self.lesson.as_mut().and_then(|r| r.demo.take()) else { return };
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        if let Some(run) = self.lesson.as_mut() {
            run.capture = None;
        }
        self.model = d.saved_model;
        self.selection = d.saved_selection;
        self.probes.prune(&self.model);
        self.built_hash = None;
        let counters = self.counters.clone();
        if let Some(run) = self.lesson.as_mut() {
            run.obs_base = counters;
        }
    }

    pub fn demo_tick(&mut self) {
        let now = self.now_s;
        let Some(run) = self.lesson.as_ref() else { return };
        let Some(d) = run.demo.as_ref() else { return };
        let elapsed = (now - d.start_s) * 1000.0;
        let cues = &run.lesson.steps[d.step].demo;
        let mut fire = Vec::new();
        let mut next = d.next;
        while next < cues.len() && cues[next].at_ms <= elapsed {
            fire.push(cues[next].action.clone());
            next += 1;
        }
        let over = elapsed >= d.end_ms;
        if let Some(d) = self.lesson.as_mut().and_then(|r| r.demo.as_mut()) {
            d.next = next;
        }
        for a in fire {
            self.demo_action(a);
        }
        if over {
            self.stop_demo();
        }
    }

    fn demo_action(&mut self, a: DemoAction) {
        let pop_of = |s: &BioNetApp, p: &str| s.lesson.as_ref().and_then(|r| r.pop_map.get(p).copied());
        match a {
            DemoAction::Say { text } => {
                if let Some(d) = self.lesson.as_mut().and_then(|r| r.demo.as_mut()) {
                    d.caption = Some(text);
                }
            }
            DemoAction::Pan { dx, dy } => self.view.pan(vec2(dx as f32, dy as f32)),
            DemoAction::Zoom { factor } => self.view.zoom_at(self.canvas_rect.min, self.canvas_rect.center(), factor as f32),
            DemoAction::Fit => self.apply_command(AppCommand::FitView),
            DemoAction::Select { pop } => {
                if let Some(id) = pop_of(self, &pop) {
                    self.selection.select_only(SelItem::Pop(id));
                }
            }
            DemoAction::Probe { pop, neuron } => {
                if let Some(id) = pop_of(self, &pop) {
                    self.focus_neuron(NeuronRef { pop: id, index: neuron });
                }
            }
            DemoAction::Run => self.run_transport(TransportCmd::Run),
            DemoAction::Pause => self.run_transport(TransportCmd::Pause),
            DemoAction::Step => self.run_transport(TransportCmd::Step),
            DemoAction::Speed { slider } => {
                self.transport.speed_slider = slider as f32;
                self.run_transport(TransportCmd::SpeedChanged);
            }
            DemoAction::SetParam { pop, name, value } => {
                if let Some(id) = pop_of(self, &pop) {
                    self.model.set_param(id, &name, value);
                    let decl = self.model.pops.get(&id).and_then(|p| self.catalog.get(&p.component)).and_then(|ir| ir.params.iter().find(|d| d.name == name)).cloned();
                    if let Some(decl) = decl {
                        if let (_, crate::inspector::ParamOutcome::SendLive(cmd)) = crate::inspector::param_outcome(id, &decl, value, self.engine_has_model()) {
                            self.outbox.push(*cmd);
                        }
                    }
                }
            }
            DemoAction::RunExperiment => self.start_experiment(true),
            DemoAction::Highlight { pop } => {
                if let Some(id) = pop_of(self, &pop) {
                    self.highlight = Some((Target::Pop(id), self.now_s + 2.5));
                }
            }
        }
    }
}
