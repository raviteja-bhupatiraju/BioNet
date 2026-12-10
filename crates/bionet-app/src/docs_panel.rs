//! Docs tab: component didactics, parameter explanations and concept pages.
use crate::catalog::Catalog;
use crate::concepts::{concept, CONCEPTS};
use crate::icons::{self, Icon};
use crate::inspector::{format_sig, ui_scale, ui_unit};
use crate::theme;
use crate::widgets::{self, Kind as BtnKind};
use bionet_core::ir::{ComponentIr, Kind, ParamDecl};
use egui::{RichText, Ui};

#[derive(Clone, Debug, PartialEq)]
pub enum DocsTarget {
    Home,
    Component(String),
    Param { component: String, param: String },
    Concept(&'static str),
}

/// Plain-language name of a parameter for people: the Inspector, Docs, lesson sliders and goals (B4, C3). It comes
/// from the tables below; a parameter they do not know gets its own name with spaces. Never the word "Setting".
pub fn friendly_param(component: &str, name: &str) -> String {
    table_label(component, name).unwrap_or_else(|| humanize(name))
}

/// Like `friendly_param`, but a parameter the tables do not know (a user component) is named from its doc text.
pub fn param_label(component: &str, decl: &ParamDecl) -> String {
    table_label(component, &decl.name).or_else(|| doc_label(&decl.doc)).unwrap_or_else(|| humanize(&decl.name))
}

const IZHIKEVICH: [&str; 5] = ["izhikevich", "izhikevich2007", "izhikevich2007_gs", "izh2007_cond", "izh2007_cond_si"];

/// The label from the tables, if they know this parameter. `component` is an id; only its last part is used, so
/// a user copy (`user.izhikevich`) gets the labels of its original.
fn table_label(component: &str, name: &str) -> Option<String> {
    let c = component.rsplit('.').next().unwrap_or(component);
    special_label(c, name).map(str::to_string).or_else(|| cable_label(name)).or_else(|| common_label(name).map(str::to_string))
}

/// Parameters whose meaning depends on the component.
fn special_label(c: &str, name: &str) -> Option<&'static str> {
    let izh = IZHIKEVICH.contains(&c);
    Some(match (c, name) {
        (_, "a") if izh => "Recovery speed (a)",
        (_, "b") if izh => "Recovery sensitivity (b)",
        (_, "c") if izh => "Voltage after a spike (c)",
        (_, "d") if izh => "Recovery jump after a spike (d)",
        (_, "k") if izh => "Voltage gain (k)",
        ("izh2007_cond" | "izh2007_cond_si", "v_r") => "Resting voltage",
        ("izh2007_cond" | "izh2007_cond_si", "v_t") => "Threshold voltage",
        ("izhikevich" | "resonate_fire", "c_m") => "Input scaling (C)",
        ("adex", "a") => "Adaptation coupling (a)",
        ("adex", "b") => "Adaptation jump (b)",
        ("adex", "v_t") => "Spike onset voltage",
        ("fhn", "a") => "Nullcline shift (a)",
        ("fhn", "b") => "Nullcline slope (b)",
        ("fhn", "c") => "Time-scale ratio (c)",
        ("damped_spring", "a") => "Spring stiffness",
        ("damped_spring", "k") => "Friction",
        ("damped_spring", "x1_0") => "Start position",
        ("damped_spring", "x2_0") => "Start velocity",
        ("lotka_volterra", "a") => "Prey growth rate",
        ("lotka_volterra", "alpha") => "Predation rate",
        ("lotka_volterra", "c") => "Predator death rate",
        ("lotka_volterra", "gamma") => "Predator growth rate",
        ("lotka_volterra", "x1_0") => "Start number of prey",
        ("lotka_volterra", "x2_0") => "Start number of predators",
        ("lorenz", "sigma") => "Prandtl number (sigma)",
        ("lorenz", "r") => "Heating strength (r)",
        ("lorenz", "b") => "Geometry factor (b)",
        ("vanderpol", "c") => "Nonlinearity (c)",
        ("poisson_corr", "c") => "Shared-spike fraction",
        ("lif_noise", "sigma") => "Noise size",
        ("hebb_rate", "theta") => "Weakening threshold rate",
        ("ltp_early_late", "theta") => "Protein trigger level",
        ("cable_hh" | "cable_passive", "theta") => "Time-stepping weight (theta)",
        ("nmda_cond", "slope") => "Block steepness",
        ("stim_ramp", "slope") => "Ramp slope",
        ("stim_ramp", "w") => "Starting current",
        ("alpha_direct", "tau") => "Kernel time constant",
        ("stim_alpha", "tau") => "Time to peak",
        ("rate_unit", "tau_r") => "Rate follow time",
        ("regular_input", "rate") => "Firing rate",
        ("poisson_ref", "t_ref") => "Dead time after a spike",
        ("quantal_syn", "w") => "Size of one quantum",
        ("delta_curr", "w") => "Charge per spike",
        ("alpha_curr", "tau_syn") => "Time to peak",
        ("stp_tm", "w0") => "Maximum weight",
        ("nmda_cond", "w0") => "Weight",
        (s, "w") if s.starts_with("stim_") => "Amplitude",
        _ => return None,
    })
}

/// The cable components' per-segment (`seg{K}_...`) and per-injection (`inj{K}_...`) parameters.
fn cable_label(name: &str) -> Option<String> {
    let (seg, rest) = match name.strip_prefix("seg") {
        Some(r) => (true, r),
        None => (false, name.strip_prefix("inj")?),
    };
    let k: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if k.is_empty() {
        return None;
    }
    let field = rest[k.len()..].strip_prefix('_')?;
    if seg {
        let words = match field {
            "parent" => "parent segment",
            "attach" => "end it attaches to",
            "rev" => "index direction",
            "ncomp" => "number of compartments",
            "bc0" => "start boundary type",
            "bc1" => "end boundary type",
            "len_um" => "length",
            "radius_um" => "radius",
            "cm_scale" => "capacitance factor (myelin)",
            "gna_scale" => "sodium channel factor",
            "gk_scale" => "potassium channel factor",
            "gl_scale" => "leak factor",
            "vb0" => "start boundary voltage",
            "vb1" => "end boundary voltage",
            "vi0" => "start voltage offset, first",
            "vi1" => "start voltage offset, last",
            "iline" => "current per length",
            _ => return None,
        };
        Some(format!("Segment {k}: {words}"))
    } else {
        Some(match field {
            "amp" => format!("Input current (injection {k})"),
            "comp" => format!("Entry compartment (injection {k})"),
            "kind" => format!("Waveform (injection {k})"),
            "t0" => format!("Start time (injection {k})"),
            "tau" => format!("Duration or rise (injection {k})"),
            _ => return None,
        })
    }
}

/// Parameters that mean the same in every component.
fn common_label(name: &str) -> Option<&'static str> {
    Some(match name {
        "tau_m" => "Leak time",
        "c_m" => "Membrane size (capacitance)",
        "v_rest" => "Resting voltage",
        "v_reset" => "Voltage after a spike",
        "v_th" => "Firing threshold",
        "t_ref" => "Rest time after a spike",
        "i_e" => "Steady push (input current)",
        "rate" => "Random firing rate",
        "tau_syn" => "Synapse fade time",
        "e_rev" => "Synapse target voltage",
        "tau_plus" => "Learning window before",
        "tau_minus" => "Learning window after",
        "a_plus" => "Learning speed",
        "a_minus" => "Forgetting speed",
        "w_min" => "Lowest weight",
        "w_max" => "Highest weight",
        "sg_width" => "Surrogate width (learning only)",
        "weight" => "Link strength",
        "delay" => "Travel time",
        "seed" => "Random seed",
        "seed_mother" => "Shared random seed",
        "t_on" => "Start time",
        "t_off" => "Stop time",
        "t0" => "Start time",
        "t_start" => "Start time",
        "t_stop" => "Stop time",
        "t_spike" => "Spike time",
        "t_step" => "Time of the rate step",
        "t_ramp" => "Ramp start time",
        "t_switch" => "Switch time",
        "g_l" => "Leak conductance",
        "e_l" => "Leak reversal potential",
        "g_na" => "Sodium conductance",
        "g_k" => "Potassium conductance",
        "e_na" => "Sodium reversal potential",
        "e_k" => "Potassium reversal potential",
        "e_e" => "Excitatory reversal potential",
        "e_i" => "Inhibitory reversal potential",
        "v_peak" => "Spike peak",
        "tau_alpha" => "Time to peak",
        "tau_rise" => "Rise time",
        "tau_decay" => "Decay time",
        "tau" => "Time constant",
        "w" => "Weight",
        "w0" => "Starting weight",
        "x1_0" => "Start value of x1",
        "x2_0" => "Start value of x2",
        "x3_0" => "Start value of x3",
        "phase0" => "Starting phase",
        "v_detect" => "Spike detection level",
        "v_rearm" => "Re-arm level",
        "x_detect" => "Spike detection level",
        "x_rearm" => "Re-arm level",
        "phi" => "Temperature factor",
        "tau_ltp" => "Strengthening window",
        "tau_ltd" => "Weakening window",
        "a_ltp" => "Largest strengthening",
        "a_ltd" => "Largest weakening",
        "k_min" => "Lowest strength",
        "k_max" => "Highest strength",
        "soft" => "Soft bound (0 or 1)",
        "tau_r" => "Rate averaging time",
        "eta" => "Learning rate",
        "theta" => "Threshold",
        "tau_theta" => "Threshold averaging time",
        "theta0" => "Starting threshold",
        "r_target" => "Target firing rate",
        "sigma" => "Noise size",
        "freq" => "Frequency",
        "slope" => "Slope",
        "width" => "Pulse length",
        "period" => "Pulse interval",
        "n_pulses" => "Number of pulses",
        "dc" => "Offset current",
        "r0" => "Baseline rate",
        "r1" => "Rate swing",
        "r_step" => "Rate step",
        "burst_rate" => "Bursts per second",
        "intra_rate" => "Rate inside a burst",
        "n_spikes" => "Spikes per burst",
        "site" => "Compartment of the synapse",
        "kernel" => "Kernel shape",
        "n_sites" => "Release sites",
        "p_rel" => "Release probability",
        "u_se" => "Release fraction",
        "tau_rec" => "Recovery time",
        "tau_fac" => "Facilitation time",
        "tau_pre" => "Pairing window",
        "a_early" => "Early-LTP step",
        "e_max" => "Largest early change",
        "l_max" => "Largest late change",
        "tau_early" => "Early-LTP fade time",
        "tau_late" => "Late-LTP build time",
        "tau_p" => "Protein time constant",
        "mg" => "Magnesium level",
        "k_mg" => "Half-block magnesium level",
        "tau_a" => "Adaptation fade time",
        "b_a" => "Adaptation jump",
        "tau_w" => "Adaptation time constant",
        "delta_t" => "Spike sharpness",
        "delta_v" => "Soft threshold distance",
        "f0" => "Ringing frequency",
        "tau_d" => "Ringing fade time",
        "y_th" => "Spike threshold (y)",
        "i_half" => "Half-rate current",
        "i_width" => "Current range of the rise",
        "r_max" => "Top firing rate",
        "v_floor" => "Lowest voltage",
        "v_thresh" => "Threshold voltage",
        "v_cmd" => "Clamp voltage",
        "e_r" => "Resting and reset voltage",
        "temp" => "Temperature",
        "z" => "Ion charge (valence)",
        "c_in" => "Concentration inside",
        "c_out" => "Concentration outside",
        "V0" => "Starting voltage",
        "R" => "Resistance",
        "C" => "Capacitance",
        "E" => "Battery voltage",
        "I" => "Input current",
        "i_scale" => "Current for one unit of I",
        "ramp_rate" => "Ramp slope of I",
        "m" => "Mass",
        "m11" => "Effect of x1 on x1",
        "m12" => "Effect of x2 on x1",
        "m21" => "Effect of x1 on x2",
        "m22" => "Effect of x2 on x2",
        "b1" => "Constant push on x1",
        "b2" => "Constant push on x2",
        "nseg" => "Number of segments",
        "heat_mode" => "Heat-equation mode (0 or 1)",
        "scheme" => "Stepping order (0 or 1)",
        "active" => "Ion channels on (0 or 1)",
        "rL" => "Axial resistivity",
        "cm" => "Membrane capacitance",
        "gL" => "Leak conductance",
        "gna" => "Sodium conductance",
        "gk" => "Potassium conductance",
        "v_init" => "Starting voltage",
        "spike_thresh" => "Spike detection level",
        "spike_comp" => "Spike reporting compartment",
        "input_comp" => "Synaptic input compartment",
        _ => return None,
    })
}

/// A label from a doc sentence: up to the first ": ", "; ", ", ", " (" or ". ", at most 40 characters.
fn doc_label(doc: &str) -> Option<String> {
    let mut end = doc.len();
    for pat in [": ", "; ", ", ", " (", ". "] {
        if let Some(i) = doc.find(pat) {
            end = end.min(i);
        }
    }
    let mut s = doc[..end].trim().trim_end_matches('.').trim().to_string();
    if s.chars().count() > 40 {
        let cut: String = s.chars().take(40).collect();
        s = match cut.rfind(' ') {
            Some(i) => cut[..i].to_string(),
            None => cut,
        };
    }
    let mut c = s.chars();
    let first = c.next()?;
    Some(first.to_uppercase().collect::<String>() + c.as_str())
}

/// `my_param` -> "My param".
fn humanize(name: &str) -> String {
    let s = name.replace('_', " ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// First sentence (through the first ". ") and the rest.
pub fn split_misconception(m: &str) -> (&str, &str) {
    match m.find(". ") {
        Some(i) => (&m[..i + 1], m[i + 2..].trim_start()),
        None => (m, ""),
    }
}

fn back_link(ui: &mut Ui, nav: &mut Option<DocsTarget>) {
    if widgets::button_small(ui, BtnKind::Ghost, Some(Icon::ChevronLeft), "Component help", true).clicked() {
        *nav = Some(DocsTarget::Home);
    }
}

fn kind_section(ui: &mut Ui, catalog: &Catalog, heading: &str, kind: Kind, nav: &mut Option<DocsTarget>) {
    let list: Vec<&ComponentIr> = catalog.all().iter().filter(|c| c.kind == kind).collect();
    if list.is_empty() {
        return;
    }
    let t = theme::tokens(ui.ctx());
    ui.label(theme::overline(&heading.to_uppercase(), &t).color(t.kind_color(kind)));
    for ir in list {
        ui.horizontal_wrapped(|ui| {
            icons::comp_tile(ui, icons::comp_icon(&ir.id, ir.kind), ir.kind, 22.0);
            if ui.link(crate::palette::display_name(&ir.name)).clicked() {
                *nav = Some(DocsTarget::Component(ir.id.clone()));
            }
            ui.weak(&ir.didactic.one_sentence);
        });
    }
}

/// Text that wraps at the panel width.
fn para(ui: &mut Ui, text: impl Into<egui::WidgetText>) {
    ui.add(egui::Label::new(text).wrap());
}

fn component_page(ui: &mut Ui, ir: &ComponentIr, param: Option<&str>, nav: &mut Option<DocsTarget>) {
    // every line wraps at the panel width, so nothing runs off the right edge (B13)
    ui.set_max_width(ui.available_width());
    back_link(ui, nav);
    ui.horizontal(|ui| {
        icons::comp_tile(ui, icons::comp_icon(&ir.id, ir.kind), ir.kind, 28.0);
        ui.vertical(|ui| {
            ui.label(theme::b(crate::palette::display_name(&ir.name)).size(18.0));
            ui.weak(format!("How real: {}", ir.didactic.status)).on_hover_text(format!("Id: {}", ir.id));
        });
    });
    para(ui, RichText::new(&ir.didactic.one_sentence).italics());
    if let Some(decl) = param.and_then(|p| ir.params.iter().find(|d| d.name == p)) {
        widgets::card(ui, |ui| {
            let scale = ui_scale(decl);
            let unit = ui_unit(decl);
            para(ui, theme::b(format!("{} ({}, {})", param_label(&ir.id, decl), decl.name, unit)));
            para(ui, &decl.doc);
            if let (Some(lo), Some(hi)) = (decl.min, decl.max) {
                ui.label(format!("from {} to {} {}", format_sig(lo * scale, 4), format_sig(hi * scale, 4), unit));
            }
            if decl.live {
                ui.label("Takes effect immediately, even while the simulation runs.");
            } else {
                ui.label("Changing this restarts the simulation from 0 ms.");
            }
        });
    }
    ui.separator();
    ui.label(theme::b("What it does"));
    para(ui, &ir.didactic.paragraph);
    if !ir.params.is_empty() {
        ui.label(theme::b("Parameters"));
        let muted = theme::tokens(ui.ctx()).text_muted;
        for d in &ir.params {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::b(param_label(&ir.id, d)));
                ui.weak(format!("{} ({})", d.name, ui_unit(d)));
            });
            para(ui, RichText::new(&d.doc).color(muted));
            ui.add_space(2.0);
        }
    }
    egui::CollapsingHeader::new("The math").default_open(false).show(ui, |ui| {
        para(ui, RichText::new(&ir.didactic.derivation).monospace());
    });
    ui.label(theme::b("How real is it?"));
    para(ui, &ir.didactic.grounding);
    if !ir.didactic.misconceptions.is_empty() {
        ui.label(theme::b("Common mix-ups"));
        for m in &ir.didactic.misconceptions {
            let (first, rest) = split_misconception(m);
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(theme::tokens(ui.ctx()).warning, "Myth:");
                ui.label(first);
            });
            if !rest.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(theme::tokens(ui.ctx()).success, "Actually:");
                    ui.label(rest);
                });
            }
        }
    }
    if !ir.didactic.experiments.is_empty() {
        ui.label(theme::b("Try this"));
        for e in &ir.didactic.experiments {
            para(ui, format!("\u{2022} {e}"));
        }
    }
    egui::CollapsingHeader::new("References").default_open(false).show(ui, |ui| {
        for r in &ir.didactic.references {
            para(ui, format!("\u{2022} {r}"));
        }
    });
    ui.add_space(theme::SP_S);
    ui.weak(format!("Id: {} \u{b7} short name: {}", ir.id, ir.name));
}

pub fn docs_tab_ui(ui: &mut Ui, target: &DocsTarget, catalog: &Catalog) -> Option<DocsTarget> {
    let mut nav = None;
    match target {
        DocsTarget::Home => {
            ui.label(theme::b("Component help").size(18.0));
            ui.label(theme::b("Ideas"));
            for c in CONCEPTS {
                if ui.link(c.title).clicked() {
                    nav = Some(DocsTarget::Concept(c.id));
                }
            }
            ui.separator();
            ui.label(theme::b("Components"));
            kind_section(ui, catalog, "Neurons", Kind::Neuron, &mut nav);
            kind_section(ui, catalog, "Inputs", Kind::Input, &mut nav);
            kind_section(ui, catalog, "Synapses", Kind::Synapse, &mut nav);
            kind_section(ui, catalog, "Learning and plasticity", Kind::Plasticity, &mut nav);
        }
        DocsTarget::Component(id) => match catalog.get(id) {
            Some(ir) => component_page(ui, ir, None, &mut nav),
            None => {
                back_link(ui, &mut nav);
                ui.label(format!("There is no component called {id}. Go back to Docs to pick one."));
            }
        },
        DocsTarget::Param { component, param } => match catalog.get(component) {
            Some(ir) => component_page(ui, ir, Some(param), &mut nav),
            None => {
                back_link(ui, &mut nav);
                ui.label(format!("There is no component called {component}. Go back to Docs to pick one."));
            }
        },
        DocsTarget::Concept(id) => {
            back_link(ui, &mut nav);
            match concept(id) {
                Some(c) => {
                    ui.horizontal(|ui| {
                        let t = theme::tokens(ui.ctx());
                        let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 6.0, t.info_soft);
                        icons::paint(ui.painter(), r.center(), 18.0, Icon::Book, t.tab_docs);
                        ui.label(theme::b(c.title).size(18.0));
                    });
                    for p in c.body {
                        ui.label(*p);
                        ui.add_space(4.0);
                    }
                    if !c.related.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Related components:");
                            for r in c.related {
                                let name = catalog.get(r).map_or_else(|| r.to_string(), |ir| crate::palette::display_name(&ir.name));
                                if ui.link(name).clicked() {
                                    nav = Some(DocsTarget::Component(r.to_string()));
                                }
                            }
                        });
                    }
                }
                None => {
                    ui.label("This page does not exist.");
                }
            }
        }
    }
    nav
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::units::Dim;

    #[test]
    fn split_lif_misconception() {
        let (cat, _) = crate::library::load_catalog();
        let m = &cat.get("bionet.lif").unwrap().didactic.misconceptions[0];
        assert_eq!(
            split_misconception(m),
            (
                "A stronger input makes a bigger spike.",
                "In the LIF the spike has no amplitude at all, and in real neurons it is close to all-or-none; input strength shows up as firing rate."
            )
        );
    }

    /// B4 / C3: every parameter of every built-in and library component (cables included) has a table label, never
    /// the word "Setting", at most 44 characters.
    #[test]
    fn friendly_names_cover_builtins() {
        let (lib, _) = crate::library::load_catalog();
        for ir in lib.all().iter().chain(Catalog::builtin().all().iter()) {
            for p in &ir.params {
                let label = friendly_param(&ir.id, &p.name);
                assert_ne!(label, "Setting", "{}.{}", ir.id, p.name);
                assert!(table_label(&ir.id, &p.name).is_some(), "add a label for {}.{} (doc: {})", ir.id, p.name, p.doc);
                assert!(label.chars().count() <= 44, "{}.{}: {label}", ir.id, p.name);
                assert!(label.chars().next().is_some_and(|c| c.is_uppercase()), "{}.{}: {label}", ir.id, p.name);
            }
        }
    }

    fn lesson_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                lesson_files(&p, out);
            } else if p.file_name().is_some_and(|n| n == "lesson.json" || n == "practice.json") {
                out.push(p);
            }
        }
    }

    /// C3: every slider a lesson, lab or boss shows (`controls.visible` and `proj_visible`) has a table label.
    #[test]
    fn lesson_controls_have_labels() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let mut files = Vec::new();
        for d in ["tutorial", "lessons", "game"] {
            lesson_files(&root.join(d), &mut files);
        }
        assert!(files.len() > 50, "found only {} lesson files", files.len());
        let mut checked = 0usize;
        for f in &files {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
            let comp_of = |key: &str, field: &str, id: &str| -> Option<String> {
                let arr = v["network"][key].as_array()?;
                let p = arr.iter().find(|p| p["id"].as_str() == Some(id))?;
                p[field].as_str().map(str::to_string)
            };
            for s in v["steps"].as_array().into_iter().flatten() {
                for (list, idf, key, field) in [("visible", "pop", "pops", "component"), ("proj_visible", "proj", "projs", "synapse")] {
                    for c in s["controls"][list].as_array().into_iter().flatten() {
                        let (Some(id), Some(name)) = (c[idf].as_str(), c["name"].as_str()) else { continue };
                        let Some(comp) = comp_of(key, field, id) else { continue };
                        assert!(table_label(&comp, name).is_some(), "{}: {comp}.{name} has no label", f.display());
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 100, "only {checked} controls checked");
    }

    #[test]
    fn labels_for_known_cases() {
        assert_eq!(friendly_param("bionet.izhikevich", "c"), "Voltage after a spike (c)");
        assert_eq!(friendly_param("bionet.izhikevich", "c_m"), "Input scaling (C)");
        assert_eq!(friendly_param("bionet.lif", "c_m"), "Membrane size (capacitance)");
        assert_eq!(friendly_param("book.rc_circuit", "V0"), "Starting voltage");
        assert_eq!(friendly_param("bionet.cable_hh", "seg8_cm_scale"), "Segment 8: capacitance factor (myelin)");
        assert_eq!(friendly_param("bionet.cable_hh", "inj1_amp"), "Input current (injection 1)");
        assert_eq!(friendly_param("book.stim_step", "w"), "Amplitude");
        assert_eq!(friendly_param("user.thing", "my_param"), "My param");
        let d = ParamDecl { name: "q".into(), dim: Dim::NONE, unit_label: "".into(), default: 1.0, min: None, max: None, live: true, doc: "Quality factor: how sharp the peak is.".into() };
        assert_eq!(param_label("user.thing", &d), "Quality factor");
    }

    /// Integration pass: three labels where the generic table named the wrong quantity (docs/usability/param-labels.md).
    #[test]
    fn labels_follow_the_component_meaning() {
        assert_eq!(friendly_param("book.alpha_curr", "tau_syn"), "Time to peak");
        assert_eq!(friendly_param("book.stp_tm", "w0"), "Maximum weight");
        assert_eq!(friendly_param("book.nmda_cond", "w0"), "Weight");
        assert_eq!(friendly_param("bionet.exp_cond", "tau_syn"), "Synapse fade time");
        assert_eq!(friendly_param("book.bcm", "w0"), "Starting weight");
    }
}

#[cfg(all(test, feature = "mock"))]
mod layout_tests {
    /// B13: no text of the Docs page runs past the right edge of the window.
    #[test]
    fn docs_text_stays_inside_the_window() {
        let h = crate::shot::build_scene_themed("docs", crate::theme::ThemeChoice::Dark).unwrap();
        fn walk(s: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), egui::Rect::from_min_size(t.pos, t.galley.size()))),
                _ => {}
            }
        }
        let mut texts = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, &mut texts);
        }
        let canvas = h.app.canvas_rect;
        let dock: Vec<&(String, egui::Rect)> = texts.iter().filter(|(_, r)| r.min.x >= canvas.max.x && r.min.y >= canvas.min.y).collect(); // below the title bar (its clock readout sits at the right edge)
        assert!(dock.iter().any(|(t, _)| t == "What it does"), "the Docs page is not shown");
        for (t, r) in dock {
            assert!(r.max.x <= h.screen.max.x - 2.0, "{t:?} runs past the right edge: {r:?}");
        }
    }
}
