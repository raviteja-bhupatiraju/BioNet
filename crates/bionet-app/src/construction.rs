//! Explicit network actions for keyboard and pointer users.
use crate::app::BioNetApp;
use crate::ids::{NeuronRef, PopId, SelItem};
use crate::interaction::Action;
use crate::snap::{PortRef, SnapTarget};
use bionet_core::ports::PortDir;

#[derive(Default, PartialEq, Eq)]
pub(crate) enum Task {
    #[default]
    Add,
    Select,
    Connect,
}

#[derive(Default)]
pub struct ConstructionState {
    pub open: bool,
    was_open: bool,
    task: Task,
    component: String,
    group: Option<PopId>,
    neuron: u32,
    from: Option<PortRef>,
    to: Option<PortRef>,
    message: Option<String>,
}

impl BioNetApp {
    pub(crate) fn choose_electrode_target(&mut self, component: String) {
        self.construction.component = component;
        self.construction.group = self.selection.single_pop();
        self.construction.message = None;
        self.open_construction_task(Task::Add);
    }

    pub(crate) fn open_construction_task(&mut self, task: Task) {
        self.construction.task = task;
        self.construction.message = None;
        self.construction.was_open = false;
        self.construction.open = true;
    }

    fn construction_supported(&self, component: &str) -> bool {
        self.content_engine() != Some("bionet-ref")
            || crate::problems::REF_SUPPORTED.contains(&component)
    }

    fn add_explicit(&mut self, component: &str) {
        if self.lesson_edit_locked() || !self.construction_supported(component) {
            self.construction.message = Some("Adding this part is unavailable right now: wait until the run is finished, or choose a part the engine supports.".into());
            return;
        }
        self.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter(
            component.into(),
        )]);
        self.construction.group = self.selection.single_pop();
        self.construction.message = Some(
            "Group added and selected. Edit it in Properties, or choose Connect to add a link."
                .into(),
        );
    }

    fn connect_explicit(&mut self, from: &PortRef, to: &PortRef) -> bool {
        if self.lesson_edit_locked() {
            self.construction.message = Some(
                "Wait until the run is finished, then connect."
                    .into(),
            );
            return false;
        }
        match crate::snap::evaluate(
            &self.catalog,
            &self.model,
            self.pairing(),
            &self.preferred_synapse,
            from,
            to,
        ) {
            SnapTarget::Invalid { reason, .. } => {
                self.construction.message = Some(reason);
                false
            }
            SnapTarget::Valid { to, synapse } => {
                if !self.construction_supported(&synapse) {
                    self.construction.message = Some(
                        "This synapse requires the full engine. Choose another pair of ports."
                            .into(),
                    );
                    return false;
                }
                self.finish_tidy();
                self.undo.record("Connect", None, &self.model);
                self.apply_ui_actions(&[Action::CreateProjection {
                    from: from.clone(),
                    to,
                    synapse,
                }]);
                self.show_dock_tab(crate::sidedock::DockTab::Inspector);
                self.construction.message = Some("Link created and selected. Open selected settings to change its strength, delay and connection pattern. Undo removes the link.".into());
                true
            }
        }
    }

    pub fn construction_ui(&mut self, ctx: &egui::Context) {
        if !self.construction.open {
            self.construction.was_open = false;
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.construction.open = false;
            self.construction.was_open = false;
            return;
        }
        let first_frame = !self.construction.was_open;
        self.construction.was_open = true;
        if first_frame && self.construction.task == Task::Connect {
            self.construction.from = None;
            self.construction.to = None;
        }
        let mut open = true;
        let mut close = false;
        egui::Window::new("Network actions")
            .id(egui::Id::unique("network_actions"))
            .open(&mut open)
            .collapsible(false)
            .default_width(440.0)
            .max_width((ctx.content_rect().width() - 32.0).max(240.0))
            .show(ctx, |ui| {
                ui.label("Tab / Shift+Tab moves focus. Enter activates. Escape closes.");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.construction.task, Task::Add, "Add component");
                    let select = ui.selectable_value(
                        &mut self.construction.task,
                        Task::Select,
                        "Select / probe",
                    );
                    if first_frame && self.construction.task == Task::Select {
                        select.request_focus();
                    }
                    let connect =
                        ui.selectable_value(&mut self.construction.task, Task::Connect, "Connect");
                    if connect.clicked() {
                        self.construction.from = None;
                        self.construction.to = None;
                        self.construction.message = None;
                    }
                    if first_frame && self.construction.task == Task::Connect {
                        connect.request_focus();
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 230.0).max(160.0))
                    .show(ui, |ui| {
                        match self.construction.task {
                            Task::Add => self.construction_add_ui(ui, first_frame),
                            Task::Select => self.construction_select_ui(ui),
                            Task::Connect => self.construction_connect_ui(ui),
                        }
                        if let Some(message) = &self.construction.message {
                            ui.separator();
                            ui.label(message);
                        }
                        ui.separator();
                        if ui
                            .add_enabled(
                                !self.selection.items.is_empty(),
                                egui::Button::new("Open selected settings"),
                            )
                            .clicked()
                        {
                            self.show_dock_tab(crate::sidedock::DockTab::Inspector);
                            close = true;
                        }
                        if ui.button("Close").clicked() {
                            close = true;
                        }
                    });
            });
        self.construction.open = open && !close;
        if !self.construction.open {
            self.construction.was_open = false;
        }
    }

    fn construction_add_ui(&mut self, ui: &mut egui::Ui, first_frame: bool) {
        let components: Vec<_> = self
            .catalog
            .all()
            .iter()
            .filter(|c| {
                matches!(
                    crate::palette::row_role(c),
                    crate::palette::RowRole::Group | crate::palette::RowRole::Electrode
                ) && crate::catalog::is_finished(&c.didactic)
                    && self.construction_supported(&c.id)
            })
            .map(|c| {
                (
                    c.id.clone(),
                    crate::palette::display_name(&c.name),
                    crate::palette::is_electrode(&c.name),
                )
            })
            .collect();
        if !components
            .iter()
            .any(|c| c.0 == self.construction.component)
        {
            self.construction.component =
                components.iter().find(|c| c.0 == "bionet.lif").or_else(|| components.first()).map(|c| c.0.clone()).unwrap_or_default();
        }
        let selected = components
            .iter()
            .find(|c| c.0 == self.construction.component);
        let name = selected.map_or("No supported components", |c| c.1.as_str());
        let previous_component = self.construction.component.clone();
        egui::ComboBox::from_label("Component")
            .selected_text(name)
            .show_ui(ui, |ui| {
                for (id, name, _) in &components {
                    ui.selectable_value(&mut self.construction.component, id.clone(), name);
                }
            });
        let electrode = components.iter().find(|c| c.0 == self.construction.component).is_some_and(|c| c.2);
        if electrode {
            if (first_frame || previous_component != self.construction.component
                || self.construction.group.is_none_or(|p| !self.model.pops.contains_key(&p)))
                && self.construction.group.is_none_or(|p| self.model.electrode_target(&self.catalog, p).is_err()) {
                self.construction.group = self.model.pops.keys().copied()
                    .find(|p| self.model.electrode_target(&self.catalog, *p).is_ok())
                    .or(self.construction.group);
            }
            self.construction_group_ui(ui);
            ui.label("Injects current into the selected target group. The source and link are added together.");
        } else {
            ui.label("Adds a group at the center of the canvas and selects it.");
        }
        if self.lesson_edit_locked() {
            ui.label("Wait until the run is finished, then add parts.");
        }
        let target_error = if electrode {
            match self.construction.group {
                Some(target) => self.model.electrode_target(&self.catalog, target).err(),
                None => Some("Add a neuron group with a current input before adding an electrode.".into()),
            }
        } else {
            None
        };
        if let Some(reason) = &target_error {
            ui.add(egui::Label::new(reason).wrap());
        }
        let enabled = !self.lesson_edit_locked()
            && !components.is_empty()
            && target_error.is_none();
        let add = ui.add_enabled(
            enabled,
            egui::Button::new(if electrode {
                "Inject into target"
            } else {
                "Add group"
            }),
        );
        if first_frame {
            add.request_focus();
        }
        if add.clicked() {
            let component = self.construction.component.clone();
            if electrode {
                if let Some(target) = self.construction.group {
                    self.finish_tidy();
                    let before = self.model.clone();
                    match self.model.add_electrode(&self.catalog, &component, target) {
                        Ok((_, link)) => {
                            self.undo.record("Add electrode", None, &before);
                            self.apply_ui_actions(&[Action::SelectOnly(SelItem::Proj(link))]);
                            self.construction.message = Some("Electrode added. Open selected settings to configure its current and timing.".into());
                        }
                        Err(reason) => self.construction.message = Some(reason),
                    }
                }
            } else {
                self.add_explicit(&component);
            }
        }
    }

    fn construction_group_ui(&mut self, ui: &mut egui::Ui) {
        if !self
            .construction
            .group
            .is_some_and(|p| self.model.pops.contains_key(&p))
        {
            self.construction.group = self
                .selection
                .single_pop()
                .or_else(|| self.model.pops.keys().next().copied());
        }
        let name = self
            .construction
            .group
            .and_then(|p| self.model.pops.get(&p))
            .map_or("Add a group first", |p| p.name.as_str());
        egui::ComboBox::from_label("Group")
            .selected_text(name)
            .show_ui(ui, |ui| {
                for (id, pop) in &self.model.pops {
                    ui.selectable_value(
                        &mut self.construction.group,
                        Some(*id),
                        format!("{} ({})", pop.name, id.engine_id()),
                    );
                }
            });
    }

    fn construction_select_ui(&mut self, ui: &mut egui::Ui) {
        self.construction_group_ui(ui);
        if let Some(group) = self.construction.group {
            if ui.button("Select group").clicked() {
                self.apply_ui_actions(&[Action::SelectOnly(SelItem::Pop(group))]);
                self.construction.message =
                    Some("Group selected. Open selected settings to edit it.".into());
            }
            if let Some(pop) = self.model.pops.get(&group) {
                let size = pop.size.max(1);
                let can_probe = self.catalog.first_probe_state(&pop.component).is_some();
                self.construction.neuron = self.construction.neuron.clamp(1, size);
                ui.horizontal(|ui| {
                    ui.label("Neuron number (starts at 1)");
                    ui.add(egui::DragValue::new(&mut self.construction.neuron).range(1..=size));
                });
                if !can_probe {
                    ui.label("This input has no neuron state to probe. Select a neuron group to record a trace.");
                }
                if ui
                    .add_enabled(can_probe, egui::Button::new("Select neuron and probe"))
                    .clicked()
                {
                    let neuron = NeuronRef {
                        pop: group,
                        index: self.construction.neuron - 1,
                    };
                    self.apply_ui_actions(&[Action::FocusNeuron(neuron)]);
                    self.sync_probes();
                    self.construction.message = Some("Neuron selected for recording. Run the simulation to see its trace in the scope.".into());
                }
            }
        }
        ui.separator();
        ui.label("Existing links");
        let links: Vec<_> = self
            .model
            .projs
            .values()
            .map(|p| {
                (
                    p.id,
                    format!(
                        "{} → {} ({})",
                        self.model
                            .pops
                            .get(&p.pre)
                            .map_or("Missing group", |g| g.name.as_str()),
                        self.model
                            .pops
                            .get(&p.post)
                            .map_or("Missing group", |g| g.name.as_str()),
                        p.id.engine_id()
                    ),
                )
            })
            .collect();
        for (id, label) in links {
            if ui
                .selectable_label(self.selection.contains(SelItem::Proj(id)), label)
                .clicked()
            {
                self.apply_ui_actions(&[Action::SelectOnly(SelItem::Proj(id))]);
            }
        }
    }

    fn construction_connect_ui(&mut self, ui: &mut egui::Ui) {
        for (label, dir) in [
            ("Output", PortDir::Out),
            ("Input", PortDir::In),
        ] {
            let mut selected = match dir {
                PortDir::Out => self.construction.from.clone(),
                PortDir::In => self.construction.to.clone(),
            };
            let ports: Vec<_> = self
                .model
                .pops
                .values()
                .flat_map(|p| {
                    self.catalog
                        .ports(&p.component, dir)
                        .into_iter()
                        .map(move |port| {
                            (
                                PortRef {
                                    pop: p.id,
                                    port: port.name.clone(),
                                    dir,
                                },
                                format!(
                                    "{} ({}) · {} · {}",
                                    p.name,
                                    p.id.engine_id(),
                                    port.name,
                                    crate::snap::port_type_words(port.ty)
                                ),
                                port.ty,
                            )
                        })
                })
                .collect();
            if !ports
                .iter()
                .any(|(port, _, _)| selected.as_ref() == Some(port))
            {
                selected = match dir {
                    PortDir::Out => {
                        let group = self.selection.single_pop();
                        ports.iter().find(|(p, _, ty)| Some(p.pop) == group && *ty == bionet_core::ports::PortType::Spikes)
                            .or_else(|| ports.iter().find(|(p, _, _)| Some(p.pop) == group))
                            .or_else(|| ports.iter().find(|(_, _, ty)| *ty == bionet_core::ports::PortType::Spikes))
                            .or_else(|| ports.first())
                    }
                    PortDir::In => {
                        let compatible = |to: &PortRef| self.construction.from.as_ref().is_some_and(|from| {
                            matches!(crate::snap::evaluate(&self.catalog, &self.model, self.pairing(), &self.preferred_synapse, from, to),
                                SnapTarget::Valid { synapse, .. } if self.construction_supported(&synapse))
                        });
                        ports.iter().find(|(to, _, _)| self.construction.from.as_ref().is_some_and(|from| from.pop != to.pop) && compatible(to))
                            .or_else(|| ports.iter().find(|(to, _, _)| compatible(to)))
                            .or_else(|| ports.first())
                    }
                }.map(|p| p.0.clone());
            }
            let name = ports
                .iter()
                .find(|(port, _, _)| selected.as_ref() == Some(port))
                .map_or("No ports available", |p| p.1.as_str());
            egui::ComboBox::from_label(label)
                .selected_text(name)
                .show_ui(ui, |ui| {
                    for (port, name, _) in &ports {
                        ui.selectable_value(&mut selected, Some(port.clone()), name);
                    }
                });
            match dir {
                PortDir::Out => {
                    if self.construction.from != selected {
                        self.construction.to = None;
                    }
                    self.construction.from = selected;
                }
                PortDir::In => self.construction.to = selected,
            }
        }
        let preferred_name = self
            .catalog
            .get(&self.preferred_synapse)
            .map(|c| crate::palette::display_name(&c.name))
            .unwrap_or_else(|| "Automatic".into());
        egui::ComboBox::from_label("Preferred synapse")
            .selected_text(preferred_name)
            .show_ui(ui, |ui| {
                for synapse in crate::palette::palette_groups(&self.catalog, false)
                    .into_iter()
                    .flat_map(|(_, rows)| rows)
                    .filter(|c| crate::palette::row_role(c) == crate::palette::RowRole::Synapse)
                {
                    if self.construction_supported(&synapse.id) {
                        ui.selectable_value(
                            &mut self.preferred_synapse,
                            synapse.id.clone(),
                            crate::palette::display_name(&synapse.name),
                        );
                    }
                }
            });
        if let (Some(from), Some(to)) =
            (self.construction.from.clone(), self.construction.to.clone())
        {
            let valid = match crate::snap::evaluate(
                &self.catalog,
                &self.model,
                self.pairing(),
                &self.preferred_synapse,
                &from,
                &to,
            ) {
                SnapTarget::Valid { synapse, .. } => {
                    let name = self
                        .catalog
                        .get(&synapse)
                        .map(|c| crate::palette::display_name(&c.name))
                        .unwrap_or_else(|| synapse.clone());
                    ui.label(format!("This link will use: {name}"));
                    if let Some(note) = crate::snap::substitution_note(
                        &self.catalog,
                        &self.preferred_synapse,
                        &synapse,
                    ) {
                        ui.label(note);
                    }
                    let supported = self.construction_supported(&synapse);
                    if !supported {
                        ui.label(
                            "This synapse requires the full engine. Choose another pair of ports.",
                        );
                    }
                    supported
                }
                SnapTarget::Invalid { reason, .. } => {
                    ui.label(reason);
                    false
                }
            };
            if self.lesson_edit_locked() {
                ui.label(
                    "Wait until the run is finished, then connect.",
                );
            }
            if ui
                .add_enabled(
                    valid && !self.lesson_edit_locked(),
                    egui::Button::new("Create connection"),
                )
                .clicked()
            {
                self.connect_explicit(&from, &to);
            }
        } else {
            ui.label("Add groups with output and input ports first.");
        }
    }
}
#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::headless::Headless;

    #[test]
    fn dialog_adds_group_with_enter_and_closes_with_escape() {
        let mut h = Headless::new();
        h.frames(3);
        let before = h.app.model.pops.len();
        h.app.construction.open = true;
        h.frames(3);
        h.key(egui::Key::Enter);
        assert_eq!(h.app.model.pops.len(), before + 1);
        h.key(egui::Key::Escape);
        assert!(!h.app.construction.open);
    }

    #[test]
    fn dialog_selects_and_probes_neuron_using_keyboard() {
        let mut h = Headless::new();
        h.app.add_explicit("bionet.lif");
        let group = h.app.selection.single_pop().unwrap();
        h.app.model.pops.get_mut(&group).unwrap().size = 100;
        h.frames(3);
        h.app.construction.open = true;
        h.app.construction.task = Task::Select;
        h.app.construction.neuron = 7;
        h.frames(3);
        for _ in 0..5 {
            h.key(egui::Key::Tab);
        }
        h.key(egui::Key::Enter);
        let neuron = NeuronRef {
            pop: group,
            index: 6,
        };
        assert_eq!(h.app.selection.focus, Some(neuron));
        assert_eq!(
            h.app
                .probes
                .desired(&h.app.model, &h.app.catalog)
                .get(&group),
            Some(&vec![6])
        );
    }

    #[test]
    fn dialog_creates_connection_using_keyboard() {
        let mut h = Headless::new();
        h.app.load_demo();
        h.frames(3);
        let before = h.app.model.projs.len();
        h.app.construction.open = true;
        h.app.construction.task = Task::Connect;
        h.frames(3);
        for _ in 0..4 {
            h.key(egui::Key::Tab);
        }
        h.key(egui::Key::Enter);
        assert_eq!(h.app.model.projs.len(), before + 1);
        assert!(h.app.selection.single_proj().is_some());
    }

    #[test]
    fn connection_defaults_follow_selection_and_preserve_explicit_self_link() {
        let mut h = Headless::new();
        h.app.load_demo();
        // E -> I already exists, and a second link between two groups is refused: free I as a target
        h.app.model.remove_proj(crate::ids::ProjId(2));
        h.app.selection.select_only(SelItem::Pop(PopId(2)));
        h.app.open_construction_task(Task::Connect);
        h.frames(3);
        assert_eq!(h.app.construction.from.as_ref().unwrap().pop, PopId(2));
        let from = h.app.construction.from.clone().unwrap();
        let to = h.app.construction.to.clone().unwrap();
        assert_ne!(from.pop, to.pop);
        assert!(matches!(crate::snap::evaluate(&h.app.catalog, &h.app.model, h.app.pairing(), &h.app.preferred_synapse, &from, &to), SnapTarget::Valid { .. }));
        h.app.construction.to = Some(PortRef { pop: from.pop, port: "i_syn".into(), dir: PortDir::In });
        h.frames(2);
        assert_eq!(h.app.construction.to.as_ref().unwrap().pop, from.pop);
        h.app.selection.select_only(SelItem::Pop(PopId(3)));
        h.app.open_construction_task(Task::Connect);
        h.frames(2);
        assert_eq!(h.app.construction.from.as_ref().unwrap().pop, PopId(3));
        h.key(egui::Key::Escape);
        h.app.selection.select_only(SelItem::Pop(PopId(1)));
        h.app.construction.open = true;
        h.frames(2);
        assert_eq!(h.app.construction.from.as_ref().unwrap().pop, PopId(1));
    }

    #[test]
    fn electrode_chooser_defaults_to_compatible_target() {
        let mut h = Headless::new();
        h.app.add_explicit("bionet.lif_curr");
        let compatible = h.app.selection.single_pop().unwrap();
        h.app.add_explicit("bionet.lif");
        h.frames(3);
        h.app.choose_electrode_target("book.stim_step".into());
        h.frames(3);
        assert_eq!(h.app.construction.group, Some(compatible));
        h.key(egui::Key::Enter);
        let link = h.app.selection.single_proj().expect("electrode link selected");
        assert_eq!(h.app.model.projs[&link].post, compatible);
    }

    #[test]
    fn invalid_electrode_target_explained_before_activation() {
        let mut h = Headless::new();
        h.app.add_explicit("bionet.lif");
        h.frames(3);
        h.app.choose_electrode_target("book.stim_step".into());
        h.frames(3);
        let visible = crate::shot::visible_texts(&h.last_shapes, h.screen);
        assert!(visible.iter().any(|(text, _)| text.contains("An electrode cannot drive")), "target explanation must be visible before clicking: {visible:?}");
        let (_, button) = visible.iter().find(|(text, _)| text == "Inject into target").unwrap();
        let before = h.app.undo.rev;
        h.click(button.center());
        assert_eq!(h.app.undo.rev, before);
        assert_eq!(h.app.model.pops.len(), 1);
        assert!(h.app.model.projs.is_empty());
        assert!(h.app.construction.message.is_none(), "disabled action must not execute and report a late error");
    }

    #[test]
    fn dialog_injects_electrode_into_chosen_overlapping_group() {
        let mut h = Headless::new();
        h.app.add_explicit("bionet.lif_curr");
        let target = h.app.selection.single_pop().unwrap();
        h.app.add_explicit("bionet.lif_curr");
        h.frames(3);
        h.app.construction.component = "book.stim_step".into();
        h.app.construction.group = Some(target);
        h.app.construction.open = true;
        h.frames(3);
        h.key(egui::Key::Enter);
        let link = h
            .app
            .selection
            .single_proj()
            .expect("electrode link selected");
        assert_eq!(h.app.model.projs[&link].post, target);
        assert_eq!(h.app.model.projs[&link].synapse, "book.stim_step");
        h.app.do_undo();
        assert_eq!(h.app.model.pops.len(), 2);
        assert!(h.app.model.projs.is_empty());
    }

    #[test]
    fn explicit_add_respects_reference_engine_support() {
        let mut h = Headless::new();
        h.app.engine_name = Some("bionet-ref".into());
        h.app.add_explicit("bionet.izhikevich");
        assert!(h.app.model.pops.is_empty());
        assert!(!h.app.undo.can_undo());
        h.app.add_explicit("bionet.lif");
        assert_eq!(h.app.model.pops.len(), 1);
        assert_eq!(
            h.app.model.pops.values().next().unwrap().component,
            "bionet.lif"
        );
    }

    #[test]
    fn explicit_add_selects_created_group() {
        let mut h = Headless::new();
        let before = h.app.model.pops.len();
        h.app.add_explicit("bionet.poisson");
        assert_eq!(h.app.model.pops.len(), before + 1);
        let pop = h.app.selection.single_pop().unwrap();
        assert_eq!(h.app.model.pops[&pop].component, "bionet.poisson");
    }

    #[test]
    fn explicit_connection_rejects_incompatible_port_without_mutation() {
        let mut h = Headless::new();
        h.app.load_demo();
        h.app.undo.clear();
        let mut components = h.app.catalog.all().to_vec();
        let lif = components
            .iter_mut()
            .find(|c| c.id == "bionet.lif")
            .unwrap();
        lif.ports.push(bionet_core::ir::PortDecl {
            name: "v".into(),
            dir: PortDir::Out,
            ty: bionet_core::ports::PortType::Voltage,
        });
        h.app.catalog = crate::catalog::Catalog::new(components);
        let before = h.app.model.structure_hash(&h.app.catalog);
        let from = PortRef {
            pop: PopId(2),
            port: "v".into(),
            dir: PortDir::Out,
        };
        let to = PortRef {
            pop: PopId(3),
            port: "i_syn".into(),
            dir: PortDir::In,
        };
        assert!(!h.app.connect_explicit(&from, &to));
        assert_eq!(h.app.model.structure_hash(&h.app.catalog), before);
        assert!(!h.app.undo.can_undo());
    }

    #[test]
    fn explicit_connection_selects_new_link_and_can_undo() {
        let mut h = Headless::new();
        h.app.load_demo();
        h.app.undo.clear();
        h.app.toggle_panel(crate::workspace::Panel::SidePanel);
        let before = h.app.model.projs.len();
        let from = PortRef {
            pop: PopId(1),
            port: "spikes".into(),
            dir: PortDir::Out,
        };
        let to = PortRef {
            pop: PopId(3),
            port: "i_syn".into(),
            dir: PortDir::In,
        };
        assert!(h.app.connect_explicit(&from, &to));
        assert!(h.app.panel_visible(crate::workspace::Panel::SidePanel), "connecting must reveal the selected link's properties");
        let selected = h.app.selection.single_proj().unwrap();
        assert_eq!(h.app.model.projs.len(), before + 1);
        assert_eq!(h.app.model.projs[&selected].synapse, "bionet.exp_cond");
        h.app.do_undo();
        assert_eq!(h.app.model.projs.len(), before);
    }
}
