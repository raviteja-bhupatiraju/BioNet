//! Component palette: drag sources for groups and electrodes, the synapse new links use, demo loader.
use crate::catalog::{is_finished, missing_didactic, Catalog};
use crate::geom::ViewTransform;
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets;
use bionet_core::ir::{ComponentIr, Kind};
use egui::{Color32, Id, Pos2, Rect, Stroke, Ui};

#[derive(Clone, Debug, PartialEq)]
pub struct PaletteDrag {
    pub component: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteEvent {
    CreateAtCenter(String),
    LoadDemo,
    PreferredSynapse(String),
    /// The shelf's Excite / Inhibit / Learn choice for new links.
    NewLinkKind(LinkKind),
    ShowDocs(String),
    OpenGallery,
    Inject(String),
}

/// Friendly display names of the library components (P2-11, B6), in palette order. Keyed on the component's short
/// name, never its id, so saved networks and lessons are not affected. The short name stays in the tooltip.
const DISPLAY_NAMES: &[(&str, &str)] = &[
    ("lif", "Neuron (leaky integrate-and-fire)"),
    ("poisson", "Random spikes"),
    ("exp_cond", "Standard synapse"),
    ("izhikevich", "Izhikevich neuron (many firing patterns)"),
    ("stim_step", "Current step (electrode)"),
    ("adaptive_lif", "Tiring neuron (adaptation)"),
    ("lif_noise", "Simple neuron with noise"),
    ("perfect_if", "Neuron without leak (perfect integrator)"),
    ("qif", "Neuron with a soft threshold (quadratic)"),
    ("adex", "Adaptive exponential neuron (AdEx)"),
    ("resonate_fire", "Ringing neuron (resonate-and-fire)"),
    ("lif_cond", "Simple neuron, excitatory and inhibitory inputs"),
    ("lif_curr", "Simple neuron for current synapses"),
    ("rate_unit", "Firing-rate neuron"),
    ("surrogate_lif", "Trainable spiking layer"),
    ("hh", "Ion-channel neuron (Hodgkin-Huxley)"),
    ("hh_vclamp", "Ion channels with voltage held fixed (clamp)"),
    ("fhn", "Two-variable spiking model (FitzHugh-Nagumo)"),
    ("izhikevich2007", "Izhikevich neuron in physical units"),
    ("izh2007_cond", "Izhikevich neuron, excitatory and inhibitory inputs"),
    ("cable_passive", "Passive dendrite (cable)"),
    ("cable_hh", "Spiking axon (active cable)"),
    ("regular_input", "Steady beat (regular spikes)"),
    ("single_spike", "One spike (at a time you choose)"),
    ("burst_input", "Burst source"),
    ("poisson_inhom", "Random spike source, changing rate"),
    ("poisson_ref", "Random spike source with rest time"),
    ("poisson_corr", "Random spike source, partly synchronised"),
    ("stim_dc", "Constant current (electrode)"),
    ("stim_pulse_train", "Current pulses (electrode)"),
    ("stim_ramp", "Current ramp (electrode)"),
    ("stim_sine", "Wavy current (electrode)"),
    ("stim_alpha", "Smooth current bump (electrode)"),
    ("exp_curr", "Current synapse"),
    ("exp_curr_inh", "Inhibitory current synapse"),
    ("alpha_cond", "Smooth synapse (rise and fall)"),
    ("alpha_cond_inh", "Smooth inhibitory synapse"),
    ("dual_exp_cond", "Synapse with adjustable rise and fade"),
    ("alpha_curr", "Smooth current synapse"),
    ("delta_curr", "Instant-kick synapse"),
    ("quantal_syn", "Unreliable synapse"),
    ("exp_cond_stdp", "Learning synapse (spike timing)"),
    ("alpha_cond_site", "Excitatory synapse on a dendrite spot"),
    ("alpha_cond_inh_site", "Inhibitory synapse on a dendrite spot"),
    ("stdp_mult_alpha", "Spike-timing learning rule"),
    ("stdp_inverted", "Reversed spike-timing rule"),
    ("hebb_rate", "Fire together, wire together (Hebbian rule)"),
    ("bcm", "Sliding-threshold learning rule (BCM)"),
    ("stp_tm", "Synapse that tires or warms up (short-term)"),
    ("ltp_early_late", "Short and long memory (early and late LTP)"),
    ("nmda_cond", "Coincidence-detecting synapse (NMDA)"),
    ("rc_circuit", "RC circuit (a membrane without spikes)"),
    ("nernst", "Ion battery (Nernst potential)"),
    ("damped_spring", "Damped spring"),
    ("linear_osc", "Simple oscillator"),
    ("vanderpol", "Self-sustained oscillator (Van der Pol)"),
    ("lotka_volterra", "Predator and prey"),
    ("lorenz", "Chaos (Lorenz system)"),
    ("hh_book", "Ion-channel neuron, exact published steps"),
    ("izhikevich2007_gs", "Izhikevich neuron, voltage updated first"),
    ("izh2007_cond_si", "Izhikevich with inputs, extra-stable version"),
    ("lif_analytic", "Simple neuron, exact formula"),
    ("lif_norm_exact", "Unit-free simple neuron, exact steps"),
    ("lif_norm_euler", "Unit-free simple neuron, simple steps"),
    ("exp_cond_gen", "Standard synapse, written out in equations"),
    ("exp_trace_euler", "Standard synapse, simple steps (less accurate)"),
    ("alpha_direct", "Smooth synapse, summed spike by spike"),
    ("stdp_mult_direct", "Spike-timing rule, summed pair by pair"),
];

/// The palette tooltip sentence of each component (app-side, so the `.bn` docs stay as they are; B6).
const PALETTE_BLURB: &[(&str, &str)] = &[
    ("lif", "Input charges it up, the charge slowly leaks away, and it fires a spike when its voltage reaches a threshold. The standard first neuron."),
    ("poisson", "A group of senders that each fire at random, at an average rate you set in spikes per second. Use it to drive your neurons."),
    ("exp_cond", "Each incoming spike briefly opens channels in the receiving neuron. A target voltage of 0 mV excites, -80 mV inhibits. It drives the Simple neuron; links into other neurons get a matching synapse automatically."),
    ("izhikevich", "A simple neuron with a built-in tiredness variable. Four numbers (a, b, c, d) switch it between regular, bursting and fast firing."),
    ("stim_step", "Injects a constant current between a start and a stop time, like an experimenter's electrode. Watch the neuron charge up and fire."),
    ("adaptive_lif", "Like the simple neuron, but every spike makes it a little tired, so under steady input it starts fast and slows down."),
    ("lif_noise", "Like the simple neuron, but its voltage jitters randomly, as real membranes do, so its spikes come irregularly."),
    ("perfect_if", "Adds up every bit of input and never forgets it; fires each time the total reaches threshold."),
    ("qif", "Below a tipping point the voltage falls back to rest; above it the voltage runs away into a spike on its own."),
    ("adex", "An exponential voltage rise with adaptation and a reset after each spike; a simplified firing model."),
    ("resonate_fire", "After a kick its voltage rings like a bell; it fires best when inputs arrive in step with its own rhythm."),
    ("lif_cond", "A simple neuron with separate excitatory and inhibitory inputs that each pull the voltage towards their own target."),
    ("lif_curr", "The simple neuron, built so that current synapses and electrodes can drive it (they add a current instead of opening channels)."),
    ("rate_unit", "Described only by how often it fires: its rate follows the input through an S-shaped curve. The closest cousin of an artificial-network unit."),
    ("surrogate_lif", "A layer of simple neurons that can be trained like an artificial network by pretending, during learning only, that each spike is smooth."),
    ("hh", "Sodium and potassium channels open and close with voltage and produce the full shape of a real spike."),
    ("hh_vclamp", "Holds the voltage steady so you can watch the sodium and potassium channels open and close on their own."),
    ("fhn", "A simplified spiking neuron: one fast voltage-like variable and one slow recovery variable. Rests for weak input, oscillates for strong input."),
    ("izhikevich2007", "The Izhikevich neuron written with real units (mV, pA), with presets for regular, bursting and chattering cortical cells."),
    ("izh2007_cond", "The Izhikevich neuron set up as a regular-spiking cortical cell with separate excitatory and inhibitory inputs."),
    ("cable_passive", "A chain of membrane pieces that spreads and smooths voltage along a dendrite or axon. No spikes, just spreading."),
    ("cable_hh", "A chain of ion-channel pieces along which spikes travel, collide and jump between gaps in the insulation."),
    ("regular_input", "Every sender fires at exactly the same steady rate, with no randomness."),
    ("single_spike", "Fires one spike at a time you choose, then stays silent. The cleanest way to see what one input does."),
    ("burst_input", "Fires short bursts (for example 4 spikes 5 ms apart), repeated a few times per second."),
    ("poisson_inhom", "Random spikes whose average rate rises and falls over time (sine wave, step, or both)."),
    ("poisson_ref", "Random spikes, but after each spike it stays silent for a short rest time, as a real neuron does."),
    ("poisson_corr", "Random senders that tend to fire together; one number sets how often they share a spike."),
    ("stim_dc", "Pushes the same current into a neuron for the whole run, like a steady electrode."),
    ("stim_pulse_train", "A train of identical square current pulses at a regular interval."),
    ("stim_ramp", "A current that grows steadily over time, to sweep a neuron slowly up to its firing threshold."),
    ("stim_sine", "A current that goes up and down as a sine wave, at the strength and frequency you set."),
    ("stim_alpha", "One smooth current pulse that rises quickly and fades slowly, shaped like a real synaptic current."),
    ("exp_curr", "Each spike adds a jump of current that fades away. Positive strength excites, negative inhibits."),
    ("exp_curr_inh", "Each spike subtracts a jump of current that fades away. Always inhibits."),
    ("alpha_cond", "Like the standard synapse, but each spike's effect rises smoothly to a peak before fading, as fast excitatory synapses do."),
    ("alpha_cond_inh", "A smooth rise-and-fall synapse on the neuron's inhibitory input; pulls the voltage down."),
    ("dual_exp_cond", "A channel-opening synapse whose rise time and fade time you can set separately."),
    ("alpha_curr", "Each spike produces a current that rises smoothly, peaks and fades."),
    ("delta_curr", "The simplest synapse: each spike makes the receiving voltage jump instantly by a fixed amount."),
    ("quantal_syn", "Like a real synapse, each spike releases a random number of transmitter packets, sometimes none."),
    ("exp_cond_stdp", "Strengthens when the sender fires just before the receiver, weakens when just after. Learning by spike timing (STDP)."),
    ("alpha_cond_site", "A smooth excitatory synapse placed at one chosen spot on a dendrite, to see what reaches the cell body."),
    ("alpha_cond_inh_site", "A smooth inhibitory synapse placed at one chosen spot, to compare inhibition near and far from the cell body."),
    ("stdp_mult_alpha", "An input that fires just before the cell gets stronger; one that fires just after gets weaker."),
    ("stdp_inverted", "Spike-timing learning turned around: an input that fires just before the cell gets weaker, one that fires just after gets stronger."),
    ("hebb_rate", "The connection grows with how fast the input fires times how fast the cell fires: cells that fire together wire together."),
    ("bcm", "Strengthens when the cell fires faster than a threshold, weakens when slower; the threshold rises when the cell has been busy."),
    ("stp_tm", "During a burst it either runs out of transmitter (gets weaker) or builds up (gets stronger), and recovers within about a second."),
    ("ltp_early_late", "A quick strengthening that fades, plus a lasting one that appears only after strong stimulation."),
    ("nmda_cond", "A slow synapse that only opens when the receiving cell is already excited, so it detects inputs that coincide."),
    ("rc_circuit", "A resistor and a capacitor: the voltage relaxes smoothly to a target. The electrical core of every neuron model."),
    ("nernst", "The voltage at which an ion's push to diffuse is exactly balanced by the electric pull. Computed from concentrations."),
    ("damped_spring", "A weight on a spring with friction; its swings die away. A warm-up for oscillating neurons."),
    ("linear_osc", "Two variables that drive each other in a circle: the simplest system that oscillates."),
    ("vanderpol", "Wherever it starts, it settles into the same repeating loop, like a neuron that fires rhythmically on its own."),
    ("lotka_volterra", "Two populations in a loop whose numbers rise and fall in a regular cycle."),
    ("lorenz", "Three simple equations whose future cannot be predicted from a slightly inexact start."),
    ("hh_book", "The ion-channel neuron stepped exactly like a published reference program, so you can check your own results against it."),
    ("izhikevich2007_gs", "The Izhikevich neuron stepped like a short simulation program: first the voltage, then the recovery variable."),
    ("izh2007_cond_si", "Like the Izhikevich neuron with excitatory and inhibitory inputs, but computed so that strong inputs can never make it blow up."),
    ("lif_analytic", "Does not simulate: evaluates the exact solution at every step. The reference answer for comparing methods."),
    ("lif_norm_exact", "An idealised simple neuron in units of 1 (time constant 1 s, threshold 0.632), stepped exactly."),
    ("lif_norm_euler", "The same idealised neuron stepped with the simplest method, to see how much accuracy is lost."),
    ("exp_cond_gen", "The standard synapse built from its equations instead of the engine's built-in version. Same behaviour."),
    ("exp_trace_euler", "The standard synapse computed with the simplest method, which fades too fast at large time steps."),
    ("alpha_direct", "The smooth synapse computed by adding one waveform for each recent spike."),
    ("stdp_mult_direct", "The spike-timing rule computed by listing recent spikes and adding up every before/after pair."),
];

/// One- or two-word names for new groups ("Simple neuron 3"; B7). Only neurons and inputs become groups.
const SHORT_LABELS: &[(&str, &str)] = &[
    ("lif", "Neuron"),
    ("poisson", "Random spikes"),
    ("izhikevich", "Izhikevich"),
    ("adaptive_lif", "Tiring neuron"),
    ("lif_noise", "Noisy neuron"),
    ("perfect_if", "Integrator"),
    ("qif", "Quadratic neuron"),
    ("adex", "AdEx neuron"),
    ("resonate_fire", "Ringing neuron"),
    ("lif_cond", "Two-input neuron"),
    ("lif_curr", "Current-input neuron"),
    ("rate_unit", "Rate neuron"),
    ("surrogate_lif", "Trainable layer"),
    ("hh", "Ion-channel neuron"),
    ("hh_vclamp", "Clamped membrane"),
    ("fhn", "FitzHugh-Nagumo"),
    ("izhikevich2007", "Izhikevich"),
    ("izh2007_cond", "Izhikevich"),
    ("cable_passive", "Dendrite"),
    ("cable_hh", "Axon"),
    ("regular_input", "Steady beat"),
    ("single_spike", "One spike"),
    ("burst_input", "Bursts"),
    ("poisson_inhom", "Changing input"),
    ("poisson_ref", "Random input"),
    ("poisson_corr", "Synced input"),
    ("rc_circuit", "RC circuit"),
    ("nernst", "Ion battery"),
    ("damped_spring", "Spring"),
    ("linear_osc", "Oscillator"),
    ("vanderpol", "Van der Pol"),
    ("lotka_volterra", "Predator-prey"),
    ("lorenz", "Lorenz"),
    ("hh_book", "Ion-channel neuron"),
    ("izhikevich2007_gs", "Izhikevich"),
    ("izh2007_cond_si", "Izhikevich"),
    ("lif_analytic", "Exact neuron"),
    ("lif_norm_exact", "Unit-free neuron"),
    ("lif_norm_euler", "Unit-free neuron"),
];

/// Friendly name of a component for people (`name` is the component's short name, e.g. `lif`). Unknown components
/// get their name with underscores as spaces and a capital first letter.
pub fn display_name(name: &str) -> String {
    if let Some((_, d)) = DISPLAY_NAMES.iter().find(|(n, _)| *n == name) {
        return d.to_string();
    }
    let s = name.replace('_', " ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// Short name of a new group of this component ("Simple neuron"); unknown components use their display name.
pub fn short_label(name: &str) -> String {
    SHORT_LABELS.iter().find(|(n, _)| *n == name).map(|(_, s)| s.to_string()).unwrap_or_else(|| display_name(name))
}

/// The palette tooltip sentence of a component; components without one use their one-sentence doc.
pub fn blurb(ir: &ComponentIr) -> &str {
    PALETTE_BLURB.iter().find(|(n, _)| *n == ir.name).map_or(ir.didactic.one_sentence.as_str(), |(_, b)| *b)
}

/// Short names of the current electrodes: synapse-kind components that ignore spikes and inject a current (B3).
pub const ELECTRODES: [&str; 6] = ["stim_step", "stim_dc", "stim_pulse_train", "stim_ramp", "stim_sine", "stim_alpha"];

pub fn is_electrode(name: &str) -> bool {
    ELECTRODES.contains(&name)
}

/// How a palette row behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowRole {
    /// Drag onto the canvas to add a group (neurons and inputs); double-click adds it at the centre.
    Group,
    /// Drag onto a neuron group to inject current.
    Electrode,
    /// A radio: new links use the checked one (synapses and learning rules).
    Synapse,
    /// Shown for its Docs page only.
    Inert,
}

pub fn row_role(ir: &ComponentIr) -> RowRole {
    if is_electrode(&ir.name) {
        return RowRole::Electrode;
    }
    match ir.kind {
        Kind::Neuron | Kind::Input => RowRole::Group,
        Kind::Synapse | Kind::Plasticity => RowRole::Synapse,
        _ => RowRole::Inert,
    }
}

/// Colour of a group heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Accent,
    Neuron,
    Input,
    Synapse,
    Other,
    Muted,
}

/// One heading of the palette and the short names listed under it, in order (B5).
pub struct PaletteGroup {
    pub heading: &'static str,
    pub subtitle: &'static str,
    pub tone: Tone,
    /// Starts closed behind "Show N components" (opened while a search matches).
    pub collapsed: bool,
    pub names: &'static [&'static str],
}

pub static PALETTE_ORDER: &[PaletteGroup] = &[
    PaletteGroup { heading: "START HERE", subtitle: "Add: drag a neuron or spike source onto the canvas. Inject: drop an electrode onto a group. Use for new connections: select a synapse.", tone: Tone::Accent, collapsed: false, names: &["lif", "poisson", "exp_cond", "izhikevich", "stim_step"] },
    PaletteGroup { heading: "NEURONS: SIMPLE", subtitle: "", tone: Tone::Neuron, collapsed: true, names: &["adaptive_lif", "lif_noise", "perfect_if", "qif", "adex", "resonate_fire", "lif_cond", "lif_curr", "rate_unit", "surrogate_lif"] },
    PaletteGroup { heading: "NEURONS: DETAILED", subtitle: "", tone: Tone::Neuron, collapsed: true, names: &["hh", "hh_vclamp", "fhn", "izhikevich2007", "izh2007_cond"] },
    PaletteGroup { heading: "DENDRITES AND AXONS", subtitle: "", tone: Tone::Neuron, collapsed: true, names: &["cable_passive", "cable_hh"] },
    PaletteGroup { heading: "INPUTS", subtitle: "Add: drag a spike source onto the canvas.", tone: Tone::Input, collapsed: true, names: &["regular_input", "single_spike", "burst_input", "poisson_inhom", "poisson_ref", "poisson_corr"] },
    PaletteGroup { heading: "CURRENT INJECTION", subtitle: "Inject: drop an electrode onto a neuron group.", tone: Tone::Input, collapsed: true, names: &["stim_dc", "stim_pulse_train", "stim_ramp", "stim_sine", "stim_alpha"] },
    PaletteGroup { heading: "SYNAPSES", subtitle: "Use for new connections: select a synapse, then connect two groups. Existing links stay unchanged.", tone: Tone::Synapse, collapsed: true, names: &["exp_curr", "exp_curr_inh", "alpha_cond", "alpha_cond_inh", "dual_exp_cond", "alpha_curr", "delta_curr", "quantal_syn", "exp_cond_stdp", "alpha_cond_site", "alpha_cond_inh_site"] },
    PaletteGroup { heading: "LEARNING AND PLASTICITY", subtitle: "Use for new connections: select a learning synapse, then connect to an excitatory input.", tone: Tone::Other, collapsed: true, names: &["stdp_mult_alpha", "stdp_inverted", "hebb_rate", "bcm", "stp_tm", "ltp_early_late", "nmda_cond"] },
    PaletteGroup { heading: "WARM-UPS (NOT NEURONS)", subtitle: "Simple systems that show the math behind neurons.", tone: Tone::Muted, collapsed: true, names: &["rc_circuit", "nernst", "damped_spring", "linear_osc", "vanderpol", "lotka_volterra", "lorenz"] },
    PaletteGroup { heading: "FOR CHECKING RESULTS", subtitle: "Exact step-by-step copies of published programs, for comparing methods and checking numbers.", tone: Tone::Muted, collapsed: true, names: &["hh_book", "izhikevich2007_gs", "izh2007_cond_si", "lif_analytic", "lif_norm_exact", "lif_norm_euler", "exp_cond_gen", "exp_trace_euler", "alpha_direct", "stdp_mult_direct"] },
];

/// Where unlisted (user) components go: the end of their kind's group (B5).
const G_SIMPLE: usize = 1;
const G_INPUTS: usize = 4;
const G_CURRENT: usize = 5;
const G_SYNAPSES: usize = 6;
const G_LEARNING: usize = 7;

static OTHER_GROUP: PaletteGroup = PaletteGroup { heading: "OTHER", subtitle: "", tone: Tone::Muted, collapsed: false, names: &[] };

/// Every component of `catalog` exactly once, grouped and ordered as the palette shows it. Listed components follow
/// `PALETTE_ORDER`; the others go to the end of their kind's group (an `OTHER` group for kinds without one). On the
/// practice engine (`ref_active`) the components it can run come first in each group (stable).
pub fn palette_groups(catalog: &Catalog, ref_active: bool) -> Vec<(&'static PaletteGroup, Vec<&ComponentIr>)> {
    let mut placed: Vec<&str> = Vec::new();
    let mut out: Vec<(&'static PaletteGroup, Vec<&ComponentIr>)> = Vec::new();
    for g in PALETTE_ORDER.iter() {
        let mut rows = Vec::new();
        for n in g.names {
            if let Some(c) = catalog.all().iter().find(|c| c.name == *n && !placed.contains(&c.id.as_str())) {
                placed.push(&c.id);
                rows.push(c);
            }
        }
        out.push((g, rows));
    }
    let mut other = Vec::new();
    for c in catalog.all() {
        if placed.contains(&c.id.as_str()) {
            continue;
        }
        let home = match row_role(c) {
            RowRole::Electrode => Some(G_CURRENT),
            RowRole::Group if c.kind == Kind::Input => Some(G_INPUTS),
            RowRole::Group => Some(G_SIMPLE),
            RowRole::Synapse if c.kind == Kind::Plasticity => Some(G_LEARNING),
            RowRole::Synapse => Some(G_SYNAPSES),
            RowRole::Inert => None,
        };
        match home {
            Some(k) => out[k].1.push(c),
            None => other.push(c),
        }
    }
    if !other.is_empty() {
        out.push((&OTHER_GROUP, other));
    }
    if ref_active {
        for (_, rows) in &mut out {
            rows.sort_by_key(|c| !crate::problems::REF_SUPPORTED.contains(&c.id.as_str()));
        }
    }
    out
}

/// The synapses a new link may fall back to, in palette order: synapse kind only, never an electrode.
pub fn link_synapse_order(catalog: &Catalog) -> Vec<&ComponentIr> {
    palette_groups(catalog, false).into_iter().flat_map(|(_, rows)| rows).filter(|c| c.kind == Kind::Synapse && !is_electrode(&c.name)).collect()
}

/// World position for a component dropped at `drop_screen`.
pub fn drop_to_create(component: &str, drop_screen: Pos2, view: &ViewTransform, origin: Pos2) -> (String, Pos2) {
    (component.to_string(), view.s2w(origin, drop_screen))
}

const NEEDS_FULL_ENGINE: &str = "Needs the full engine. The built-in engine, running now, runs only the Simple neuron, the Random spike source and the two standard synapses.";
const ELECTRODE_HOW: &str = "Drop it onto a neuron group: BioNet adds a one-neuron source and a link, and the link's Strength is the current. It cannot drive the Simple neuron; give that one a Steady push instead.";

fn tone_color(tone: Tone, t: &theme::Tokens) -> Color32 {
    match tone {
        Tone::Accent => t.accent,
        Tone::Neuron => t.kind_color(Kind::Neuron),
        Tone::Input => t.kind_color(Kind::Input),
        Tone::Synapse => t.kind_synapse,
        Tone::Other => t.kind_other,
        Tone::Muted => t.text_muted,
    }
}

/// Memory id of a palette row's measured height (keyed on the spacing too, so a style change re-measures).
fn row_h_id(ui: &Ui, key: &str) -> Id {
    Id::unique(("palette_row_h", key, ui.spacing().interact_size.y.to_bits()))
}

/// Rows scrolled out of view only take their last measured height: the palette lists every component, and painting
/// the hidden rows cost most of its frame time. Never while a drag is in flight. True when the row was skipped.
fn skip_hidden_row(ui: &mut Ui, key: &str) -> bool {
    let Some(h) = ui.data(|d| d.get_temp::<f32>(row_h_id(ui, key))) else { return false };
    let size = egui::vec2(ui.available_width(), h);
    if ui.is_rect_visible(Rect::from_min_size(ui.cursor().min, size)) || egui::DragAndDrop::has_any_payload(ui.ctx()) {
        return false;
    }
    ui.allocate_space(size);
    true
}

fn remember_row_h(ui: &Ui, key: &str, h: f32) {
    let id = row_h_id(ui, key);
    ui.data_mut(|d| d.insert_temp(id, h));
}

/// Tooltip of a row: the blurb, how to use an electrode, and the short name.
fn row_tip(ir: &ComponentIr) -> String {
    let mut s = format!("{}\n{}", display_name(&ir.name), blurb(ir));
    if row_role(ir) == RowRole::Electrode {
        s.push('\n');
        s.push_str(ELECTRODE_HOW);
    }
    s.push_str(&format!("\nShort name: {}", ir.name));
    s
}

/// One drag row (groups and electrodes). The name wraps to at most four lines. Returns (row response of the drag
/// source, help clicked).
fn row(ui: &mut Ui, ir: &ComponentIr, greyed: bool, drag: bool, tip: &dyn Fn() -> String, help: &mut bool) -> Option<egui::Response> {
    let t = theme::tokens(ui.ctx());
    if skip_hidden_row(ui, &ir.id) {
        return None;
    }
    let mut resp_out = None;
    let hr = ui.horizontal(|ui| {
        let w = (ui.available_width() - 22.0 - ui.spacing().item_spacing.x - 2.0).max(60.0);
        let icon = crate::icons::comp_icon(&ir.id, ir.kind);
        let draw = |ui: &mut Ui| {
            let label_w = (w - 38.0).max(10.0);
            let mut job = egui::text::LayoutJob::single_section(display_name(&ir.name), egui::TextFormat::simple(egui::FontId::proportional(14.0), if greyed { t.text_faint } else { t.text }));
            job.wrap = egui::text::TextWrapping { max_width: label_w, max_rows: 4, break_anywhere: false, overflow_character: Some('\u{2026}') };
            let g = ui.painter().layout_job(job);
            let h = (g.size().y + 10.0).max(30.0);
            ui.set_min_size(egui::vec2(w, h));
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), if drag { egui::Sense::click_and_drag() } else { egui::Sense::click() });
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, display_name(&ir.name)));
            let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
            let selected = ui.data(|d| d.get_temp::<String>(Id::unique("toolbox_selection"))).as_deref() == Some(&ir.id);
            if selected {
                ui.painter().rect_filled(rect, 2.0, t.accent_soft);
            } else if hovered && !greyed {
                ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), t.kind_soft(ir.kind));
            }
            if resp.has_focus() {
                widgets::focus_ring(ui.painter(), rect, &t);
            }
            let tile = Rect::from_center_size(egui::pos2(rect.min.x + 4.0 + 11.0, rect.center().y), egui::vec2(22.0, 22.0));
            icons::paint_comp_tile(ui.painter(), tile, icon, ir.kind, &t, greyed);
            ui.painter().galley(egui::pos2(tile.max.x + 8.0, rect.center().y - g.size().y / 2.0), g, t.text);
            resp
        };
        if drag {
            let r = ui.push_id(("palette", &ir.id), draw).inner;
            r.dnd_set_drag_payload(PaletteDrag { component: ir.id.clone() });
            resp_out = Some(r.on_hover_text(tip()));
        } else {
            let r = ui.scope(draw).inner;
            resp_out = Some(r.on_hover_text(tip()));
        }
        if widgets::icon_button_sized(ui, Icon::Help, "What is this?", true, false, 22.0, 12.0).clicked() {
            *help = true;
        }
    });
    remember_row_h(ui, &ir.id, hr.response.rect.height());
    resp_out
}

/// One radio row (synapses and learning rules): a painted radio dot and a name that wraps to four lines.
fn synapse_row(ui: &mut Ui, syn: &ComponentIr, preferred: &str, unsupported: bool, events: &mut Vec<PaletteEvent>) {
    let t = theme::tokens(ui.ctx());
    let key = format!("syn:{}", syn.id);
    if skip_hidden_row(ui, &key) {
        return;
    }
    let checked = syn.id == preferred;
    let hr = ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
        icons::paint_comp_tile(ui.painter(), r, icons::comp_icon(&syn.id, syn.kind), syn.kind, &t, false);
        let w = (ui.available_width() - 22.0 - ui.spacing().item_spacing.x - 2.0).max(60.0);
        let mut job = egui::text::LayoutJob::single_section(display_name(&syn.name), egui::TextFormat::simple(egui::FontId::proportional(14.0), t.text));
        job.wrap = egui::text::TextWrapping { max_width: (w - 24.0).max(10.0), max_rows: 4, break_anywhere: false, overflow_character: Some('\u{2026}') };
        let g = ui.painter().layout_job(job);
        let h = (g.size().y + 8.0).max(24.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
        let selected = ui.data(|d| d.get_temp::<String>(Id::unique("toolbox_selection"))).as_deref() == Some(&syn.id);
        if selected {
            ui.painter().rect_filled(rect, 2.0, t.accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), t.kind_soft(syn.kind));
        }
        let c = egui::pos2(rect.min.x + 9.0, rect.center().y);
        ui.painter().circle_stroke(c, 6.0, Stroke::new(1.5, if checked { t.accent } else { t.text_muted }));
        if checked {
            ui.painter().circle_filled(c, 3.5, t.accent);
        }
        ui.painter().galley(egui::pos2(rect.min.x + 22.0, rect.center().y - g.size().y / 2.0), g, t.text);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, display_name(&syn.name)));
        if resp.has_focus() {
            widgets::focus_ring(ui.painter(), rect, &t);
        }
        let resp = resp.on_hover_text(if unsupported { NEEDS_FULL_ENGINE.to_string() } else { format!("{}\n{}\nUse for new links; existing links stay unchanged.\nShort name: {}", display_name(&syn.name), blurb(syn), syn.name) });
        if resp.clicked() {
            ui.data_mut(|d| d.insert_temp(Id::unique("toolbox_selection"), syn.id.clone()));
        }
        if resp.double_clicked() && !unsupported && is_finished(&syn.didactic) {
            events.push(PaletteEvent::PreferredSynapse(syn.id.clone()));
        }
        if widgets::icon_button_sized(ui, Icon::Help, "What is this?", true, false, 22.0, 12.0).clicked() {
            events.push(PaletteEvent::ShowDocs(syn.id.clone()));
        }
    });
    remember_row_h(ui, &key, hr.response.rect.height());
}

fn palette_row(ui: &mut Ui, ir: &ComponentIr, preferred: &str, unsupported: bool, events: &mut Vec<PaletteEvent>) {
    let mut help = false;
    match row_role(ir) {
        RowRole::Synapse => synapse_row(ui, ir, preferred, unsupported, events),
        RowRole::Inert => {
            ui.horizontal(|ui| {
                ui.add_enabled(false, egui::Label::new(display_name(&ir.name))).on_disabled_hover_text(row_tip(ir));
                if widgets::icon_button_sized(ui, Icon::Help, "What is this?", true, false, 22.0, 12.0).clicked() {
                    help = true;
                }
            });
        }
        role => {
            let electrode = role == RowRole::Electrode;
            if !is_finished(&ir.didactic) {
                let missing = || missing_didactic(&ir.didactic).join(", ");
                if row(ui, ir, true, false, &|| format!("Unfinished: {}", missing()), &mut help).is_some_and(|r| r.clicked()) {
                    ui.data_mut(|d| d.insert_temp(Id::unique("toolbox_selection"), ir.id.clone()));
                }
            } else if unsupported {
                if row(ui, ir, true, false, &|| NEEDS_FULL_ENGINE.to_string(), &mut help).is_some_and(|r| r.clicked()) {
                    ui.data_mut(|d| d.insert_temp(Id::unique("toolbox_selection"), ir.id.clone()));
                }
            } else if let Some(resp) = row(ui, ir, false, true, &|| row_tip(ir), &mut help) {
                if resp.clicked() {
                    ui.data_mut(|d| d.insert_temp(Id::unique("toolbox_selection"), ir.id.clone()));
                }
                if resp.double_clicked() {
                    events.push(if electrode { PaletteEvent::Inject(ir.id.clone()) } else { PaletteEvent::CreateAtCenter(ir.id.clone()) });
                }
            }
        }
    }
    if help {
        events.push(PaletteEvent::ShowDocs(ir.id.clone()));
    }
}

/// The palette's search: every word of `query` appears in the friendly name, the short name, the id, the
/// one-sentence description or the palette blurb (case does not matter). An empty query matches everything.
pub fn matches_search(ir: &ComponentIr, query: &str) -> bool {
    let hay = format!("{} {} {} {} {}", display_name(&ir.name), ir.name, ir.id, ir.didactic.one_sentence, blurb(ir)).to_lowercase();
    query.split_whitespace().all(|w| hay.contains(&w.to_lowercase()))
}

/// A friendly part on the shelf (D12): a plain name, the component it adds, a one-line tooltip and the plain words
/// search finds it by.
pub struct ShelfPart {
    pub label: &'static str,
    pub component: &'static str,
    pub tip: &'static str,
    pub words: &'static [&'static str],
    glyph: Glyph,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Cell,
    TiringCell,
    Rain,
    Beat,
    OneSpike,
}

pub static SHELF_PARTS: [ShelfPart; 5] = [
    ShelfPart { label: "Neuron", component: "bionet.lif", tip: "One brain cell. It fills with charge and fires a spike at the firing line.", words: &["neuron", "cell", "fire", "leaky"], glyph: Glyph::Cell },
    ShelfPart { label: "Tiring neuron", component: "bionet.adaptive_lif", tip: "A neuron that slows down when it fires a lot.", words: &["tired", "tiring", "tires", "slows down", "adapt", "adaptation", "take turns", "fatigue"], glyph: Glyph::TiringCell },
    ShelfPart { label: "Random spikes", component: "bionet.poisson", tip: "Spikes at random moments, like rain. Use it to drive your neurons.", words: &["random", "rain", "noise", "input", "drive", "poisson"], glyph: Glyph::Rain },
    ShelfPart { label: "Steady beat", component: "bionet.regular_input", tip: "Spikes at a steady beat you set.", words: &["beat", "rhythm", "drum", "metronome", "steady", "clock", "regular", "tick"], glyph: Glyph::Beat },
    ShelfPart { label: "One spike", component: "bionet.single_spike", tip: "One spike exactly when you say, then silence.", words: &["one spike", "single", "at a time", "timed", "tap", "once", "exactly when"], glyph: Glyph::OneSpike },
];

/// The shelf's name of a part or link component ("Neuron", "Excite or Inhibit link"), if the shelf offers it.
pub fn shelf_name(component: &str) -> Option<&'static str> {
    match component {
        "bionet.exp_cond" => Some("Excite or Inhibit link"),
        "bionet.exp_cond_stdp" => Some("Learn link"),
        c => SHELF_PARTS.iter().find(|p| p.component == c).map(|p| p.label),
    }
}

/// What a new link drawn on the canvas does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkKind {
    #[default]
    Excite,
    Inhibit,
    Learn,
}

pub struct ShelfLink {
    pub kind: LinkKind,
    pub label: &'static str,
    pub tip: &'static str,
    pub synapse: &'static str,
    pub words: &'static [&'static str],
}

pub static SHELF_LINKS: [ShelfLink; 3] = [
    ShelfLink { kind: LinkKind::Excite, label: "Excite", tip: "Makes the next cell more likely to fire.", synapse: "bionet.exp_cond", words: &["excite", "excitatory", "link", "connect", "wire", "push"] },
    ShelfLink { kind: LinkKind::Inhibit, label: "Inhibit", tip: "A brake: makes the next cell less likely to fire.", synapse: "bionet.exp_cond", words: &["inhibit", "inhibitory", "inhibition", "brake", "calm", "stop", "quiet", "silence", "take turns"] },
    ShelfLink { kind: LinkKind::Learn, label: "Learn", tip: "A link that grows stronger when it helps the next cell fire.", synapse: "bionet.exp_cond_stdp", words: &["learn", "learning", "stdp", "plastic", "memory", "grow", "train"] },
];

/// The kind new links get: Learn when the learning synapse is chosen, else the shelf's Excite / Inhibit choice.
pub fn link_kind_of(preferred_synapse: &str, inhibit: bool) -> LinkKind {
    match (preferred_synapse == "bionet.exp_cond_stdp", inhibit) {
        (true, _) => LinkKind::Learn,
        (false, true) => LinkKind::Inhibit,
        (false, false) => LinkKind::Excite,
    }
}

/// The synapse a kind of link uses.
pub fn link_synapse(kind: LinkKind) -> &'static str {
    SHELF_LINKS.iter().find(|l| l.kind == kind).map_or("bionet.exp_cond", |l| l.synapse)
}

/// What the shelf needs from the app.
pub struct ShelfCtx<'a> {
    pub catalog: &'a Catalog,
    pub preferred_synapse: &'a str,
    /// What new links are (the shelf's LINKS choice).
    pub link_kind: LinkKind,
    pub locked: bool,
    pub ref_active: bool,
    /// A lesson's allowed parts (component ids); the others are greyed (D4).
    pub allow: Option<&'a [String]>,
    /// Research: no examples button.
    pub compact: bool,
}

impl ShelfCtx<'_> {
    fn allows(&self, component: &str) -> bool {
        self.allow.is_none_or(|a| a.iter().any(|c| c == component))
    }
}

const NOT_NEEDED: &str = "Not needed in this lesson.";

/// How well `query` matches a name and its plain words: exact name > exact word > phrase inside > all words.
fn phrase_score(label: &str, words: &[&str], query: &str) -> Option<u32> {
    let q = query.trim().to_lowercase();
    let label = label.to_lowercase();
    if q.is_empty() {
        return None;
    }
    if label == q {
        return Some(100);
    }
    if words.contains(&q.as_str()) {
        return Some(90);
    }
    if label.contains(&q) {
        return Some(80);
    }
    if words.iter().any(|w| w.contains(q.as_str()) || q.contains(w)) {
        return Some(70);
    }
    let hay = format!("{label} {}", words.join(" "));
    q.split_whitespace().all(|w| hay.contains(w)).then_some(50)
}

/// One search result.
#[derive(Clone, Copy)]
pub enum Found<'a> {
    Part(&'static ShelfPart),
    Link(&'static ShelfLink),
    Component(&'a ComponentIr),
}

/// The shelf's search (D12): shelf parts and links by their plain words first, then the full library by name, then by
/// description. Best first.
pub fn search_shelf<'a>(catalog: &'a Catalog, query: &str) -> Vec<Found<'a>> {
    let mut hits: Vec<(u32, Found<'a>)> = Vec::new();
    for p in &SHELF_PARTS {
        if let Some(s) = phrase_score(p.label, p.words, query) {
            hits.push((s, Found::Part(p)));
        }
    }
    for l in &SHELF_LINKS {
        if let Some(s) = phrase_score(l.label, l.words, query) {
            hits.push((s.saturating_sub(1), Found::Link(l)));
        }
    }
    let q = query.trim().to_lowercase();
    for c in catalog.all() {
        if SHELF_PARTS.iter().any(|p| p.component == c.id) || !matches_search(c, &q) {
            continue;
        }
        let in_name = display_name(&c.name).to_lowercase().contains(&q) || c.name.contains(&q);
        hits.push((if in_name { 30 } else { 10 }, Found::Component(c)));
    }
    hits.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    // a clear shelf match hides library models that only share common words in their descriptions
    let floor = if hits.first().is_some_and(|(s, _)| *s >= 70) { 30 } else { 0 };
    hits.into_iter().filter(|(s, _)| *s >= floor).map(|(_, f)| f).collect()
}

/// The shelf (D12): five friendly parts, three kinds of link, plain-word search and "More parts" (the full library).
/// `search`: the search box text (kept by the app).
pub fn palette_ui(ui: &mut Ui, cx: &ShelfCtx, search: &mut String) -> Vec<PaletteEvent> {
    let mut events = Vec::new();
    let t = theme::tokens(ui.ctx());
    ui.label(theme::b("Parts").size(16.0));
    if cx.locked {
        ui.label(theme::muted("Finish or leave the lesson to build your own network.", &t));
        return events;
    }
    ui.horizontal(|ui| {
        let w = ui.available_width() - if search.is_empty() { 0.0 } else { 26.0 };
        ui.add(egui::TextEdit::singleline(search).hint_text("Search parts (try \u{201c}brake\u{201d})").desired_width(w.max(60.0)));
        if !search.is_empty() && widgets::icon_button_sized(ui, Icon::Close, "Clear the search", true, false, 22.0, 12.0).clicked() {
            search.clear();
        }
    });
    ui.add_space(theme::SP_S);
    let q = search.trim().to_string();
    // the footer sits under a hairline below the list, and its button keeps 12 px below it, so it is never cut at the
    // column's bottom edge and never reads as one of the list's tiles (DN designer #12)
    let list_height = (ui.available_height() - if cx.compact { 4.0 } else { 56.0 }).max(80.0);
    egui::ScrollArea::vertical().id_salt("shelf_list").max_height(list_height).auto_shrink([false, false]).show(ui, |ui| {
        if q.is_empty() {
            part_tiles(ui, cx, &mut events);
            ui.add_space(theme::SP_L);
            links_ui(ui, cx, &mut events);
            ui.add_space(theme::SP_L);
            more_parts(ui, cx, &mut events);
        } else {
            search_results(ui, cx, &q, &mut events);
        }
    });
    if !cx.compact {
        ui.separator();
        if ui.small_button("Browse examples...").clicked() {
            events.push(PaletteEvent::OpenGallery);
        }
    }
    events
}

/// Height of the step's compact shelf (`shelf_strip`) in a column `width` wide.
pub fn strip_height(cx: &ShelfCtx, width: f32) -> f32 {
    let rows = strip_rows(strip_parts(cx).len(), width).len() as f32;
    let links = SHELF_LINKS.iter().any(|l| strip_link(cx, l));
    STRIP_LABEL_H + rows * (STRIP_TILE_H + theme::SP_S) + if links { STRIP_LINK_H + theme::SP_S } else { 0.0 } + theme::SP_S
}

fn strip_parts<'a>(cx: &ShelfCtx) -> Vec<&'a ShelfPart> {
    SHELF_PARTS.iter().filter(|p| cx.allows(p.component)).collect()
}

/// How many tiles go in each row: as many as fit at `STRIP_TILE_MIN_W`, the rows as even as possible.
fn strip_rows(n: usize, width: f32) -> Vec<usize> {
    let per = (((width + theme::SP_S) / (STRIP_TILE_MIN_W + theme::SP_S)).floor() as usize).max(1);
    let rows = n.div_ceil(per).max(1);
    (0..rows).map(|r| n / rows + usize::from(r < n % rows)).collect()
}

const STRIP_TILE_MIN_W: f32 = 84.0;
const STRIP_LABEL_H: f32 = 20.0;
const STRIP_TILE_H: f32 = 62.0;
const STRIP_LINK_H: f32 = 40.0;

/// The step's parts fit the compact shelf: every allowed part is a shelf part or a link (D6, ruling 4).
pub fn strip_fits(cx: &ShelfCtx) -> bool {
    cx.allow.is_some_and(|a| a.iter().all(|c| SHELF_PARTS.iter().any(|p| p.component == c) || SHELF_LINKS.iter().any(|l| l.synapse == c)))
}

fn strip_link(cx: &ShelfCtx, l: &ShelfLink) -> bool {
    cx.allows(l.synapse) && cx.catalog.get(l.synapse).is_some()
}

/// A build step's shelf: one row with only the parts the step uses (the ones a ghost waits for carry the accent),
/// and the kinds of link it allows. Click or drag a tile as on the full shelf.
pub fn shelf_strip(ui: &mut Ui, cx: &ShelfCtx, needed: &[String]) -> Vec<PaletteEvent> {
    let mut events = Vec::new();
    let t = theme::tokens(ui.ctx());
    ui.add_sized([ui.available_width(), STRIP_LABEL_H], egui::Label::new(theme::muted("PARTS FOR THIS STEP", &t).size(12.0).strong()));
    if cx.locked {
        ui.label(theme::muted("Wait until the run is finished.", &t));
        return events;
    }
    let parts = strip_parts(cx);
    let gap = theme::SP_S;
    let mut rest = parts.as_slice();
    for per in strip_rows(parts.len(), ui.available_width()) {
        let (row, more) = rest.split_at(per.min(rest.len()));
        rest = more;
        let w = ((ui.available_width() - gap * (per as f32 - 1.0)) / per as f32).floor().clamp(48.0, 140.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for part in row {
                let r = part_tile(ui, cx, part, egui::vec2(w, STRIP_TILE_H), &mut events);
                if needed.iter().any(|c| c == part.component) {
                    ui.painter().rect_stroke(r.rect, egui::CornerRadius::same(theme::R_MD), Stroke::new(2.0, t.accent), egui::StrokeKind::Inside);
                }
            }
        });
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
    let links: Vec<&ShelfLink> = SHELF_LINKS.iter().filter(|l| strip_link(cx, l)).collect();
    if !links.is_empty() {
        let n = links.len() as f32;
        let w = ((ui.available_width() - gap * (n - 1.0)) / n).floor().clamp(48.0, 120.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for l in links {
                link_chip(ui, cx, l, l.kind == cx.link_kind, egui::vec2(w, STRIP_LINK_H), &mut events);
            }
        });
    }
    events
}

/// The five parts as tiles, two per row: click or drag one onto the canvas.
fn part_tiles(ui: &mut Ui, cx: &ShelfCtx, events: &mut Vec<PaletteEvent>) {
    let gap = theme::SP_M;
    let w = ((ui.available_width() - gap) / 2.0).floor().max(60.0);
    for pair in SHELF_PARTS.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for part in pair {
                part_tile(ui, cx, part, egui::vec2(w, 70.0), events);
            }
        });
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
}

fn part_kind(cx: &ShelfCtx, part: &ShelfPart) -> Kind {
    cx.catalog.get(part.component).map_or(Kind::Neuron, |c| c.kind)
}

fn part_tile(ui: &mut Ui, cx: &ShelfCtx, part: &ShelfPart, size: egui::Vec2, events: &mut Vec<PaletteEvent>) -> egui::Response {
    let t = theme::tokens(ui.ctx());
    let kind = part_kind(cx, part);
    let available = cx.catalog.get(part.component).is_some();
    let enabled = available && cx.allows(part.component);
    let sense = if enabled { egui::Sense::click_and_drag() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, part.label));
    let hovered = enabled && resp.hovered();
    let fill = if hovered { t.kind_soft(kind) } else { t.bg_raised };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), fill);
    ui.painter().rect_stroke(rect, egui::CornerRadius::same(theme::R_MD), Stroke::new(1.0, if hovered { t.kind_color(kind) } else { t.line }), egui::StrokeKind::Inside);
    if resp.has_focus() {
        widgets::focus_ring(ui.painter(), rect, &t);
    }
    let color = if enabled { t.kind_color(kind) } else { t.text_faint };
    let glyph = Rect::from_center_size(egui::pos2(rect.center().x, rect.min.y + 24.0), egui::vec2(46.0, 26.0));
    paint_glyph(ui.painter(), glyph, part.glyph, color);
    ui.painter().text(egui::pos2(rect.center().x, rect.max.y - 9.0), egui::Align2::CENTER_BOTTOM, part.label, egui::FontId::proportional(if size.x < 110.0 { 12.0 } else { 13.5 }), if enabled { t.text } else { t.text_faint });
    let tip = if !available {
        "This part is missing from the library.".to_string()
    } else if !enabled {
        NOT_NEEDED.to_string()
    } else {
        format!("{}\n{}\nClick to add it, or drag it onto the canvas.", part.label, part.tip)
    };
    let resp = resp.on_hover_text(tip);
    if enabled {
        resp.dnd_set_drag_payload(PaletteDrag { component: part.component.to_string() });
        if resp.clicked() {
            events.push(PaletteEvent::CreateAtCenter(part.component.to_string()));
        }
    }
    resp
}

/// A small picture of each part: a cell with dendrites and an axon, or a spike train.
fn paint_glyph(p: &egui::Painter, r: Rect, glyph: Glyph, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    let c = r.center();
    let ticks = |xs: &[f32], h: f32| {
        p.line_segment([egui::pos2(r.min.x, r.max.y - 2.0), egui::pos2(r.max.x, r.max.y - 2.0)], Stroke::new(1.0, crate::colors::with_alpha(color, 120)));
        for x in xs {
            let x = r.min.x + x * r.width();
            p.line_segment([egui::pos2(x, r.max.y - 2.0), egui::pos2(x, r.max.y - 2.0 - h)], stroke);
        }
    };
    match glyph {
        Glyph::Cell | Glyph::TiringCell => {
            let body = egui::pos2(c.x - 3.0, c.y);
            for dy in [-7.0, 0.0, 7.0] {
                p.line_segment([egui::pos2(r.min.x + 2.0, c.y + dy * 1.2), egui::pos2(body.x - 6.0, body.y + dy * 0.4)], stroke);
            }
            p.line_segment([egui::pos2(body.x + 8.0, body.y), egui::pos2(r.max.x - 3.0, body.y)], stroke);
            p.circle_filled(egui::pos2(r.max.x - 3.0, body.y), 2.0, color);
            p.circle_filled(body, 8.5, crate::colors::with_alpha(color, 90));
            p.circle_stroke(body, 8.5, stroke);
            if glyph == Glyph::TiringCell {
                for (k, x) in [12.0, 16.0, 22.0].iter().enumerate() {
                    let h = 6.0 - 1.5 * k as f32;
                    p.line_segment([egui::pos2(body.x + x, body.y - 3.0), egui::pos2(body.x + x, body.y - 3.0 - h)], stroke);
                }
            }
        }
        Glyph::Rain => ticks(&[0.08, 0.17, 0.41, 0.48, 0.66, 0.9], 16.0),
        Glyph::Beat => ticks(&[0.1, 0.3, 0.5, 0.7, 0.9], 16.0),
        Glyph::OneSpike => ticks(&[0.5], 20.0),
    }
}

/// The three kinds of link: one of them is chosen for new links; links are drawn dot to dot on the canvas.
fn links_ui(ui: &mut Ui, cx: &ShelfCtx, events: &mut Vec<PaletteEvent>) {
    let t = theme::tokens(ui.ctx());
    ui.label(theme::muted("LINKS", &t).size(12.0).strong());
    ui.add(egui::Label::new(theme::muted("Drag from the dot on the right of one part to the dot on the left of another. New links:", &t).size(12.5)).wrap());
    ui.add_space(theme::SP_XS);
    let current = cx.link_kind;
    let gap = theme::SP_S;
    let w = ((ui.available_width() - 2.0 * gap) / 3.0).floor().max(50.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for l in &SHELF_LINKS {
            link_chip(ui, cx, l, l.kind == current, egui::vec2(w, 48.0), events);
        }
    });
}

/// The canvas colour of a kind of link.
pub fn link_color(kind: LinkKind, b: &theme::Bench) -> Color32 {
    if kind == LinkKind::Inhibit {
        b.link_inh
    } else {
        b.link_exc
    }
}

/// A link's picture from `a` to `z`: an arrow (excite), a bar (inhibit, the brake) or a dashed arrow (learn).
pub fn paint_link_glyph(p: &egui::Painter, a: Pos2, z: Pos2, kind: LinkKind, color: Color32) {
    let stroke = Stroke::new(2.0, color);
    let end = z - egui::vec2(if kind == LinkKind::Inhibit { 1.0 } else { 6.0 }, 0.0);
    if kind == LinkKind::Learn {
        for seg in crate::paint::dashed_polyline(&[a, end], 4.0, 3.0) {
            p.line_segment(seg, stroke);
        }
    } else {
        p.line_segment([a, end], stroke);
    }
    if kind == LinkKind::Inhibit {
        p.line_segment([z + egui::vec2(-1.0, -6.0), z + egui::vec2(-1.0, 6.0)], Stroke::new(3.0, color));
    } else {
        p.add(egui::Shape::convex_polygon(vec![z, z + egui::vec2(-8.0, -4.5), z + egui::vec2(-8.0, 4.5)], color, Stroke::NONE));
    }
}

fn link_chip(ui: &mut Ui, cx: &ShelfCtx, l: &ShelfLink, selected: bool, size: egui::Vec2, events: &mut Vec<PaletteEvent>) {
    let t = theme::tokens(ui.ctx());
    let b = theme::bench(ui.ctx());
    let enabled = cx.allows(l.synapse) && cx.catalog.get(l.synapse).is_some();
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, selected, l.label));
    // the chosen link kind is shown in neutral ink: the accent is for the one next action (D5)
    let fill = if selected { t.bg_active } else if resp.hovered() && enabled { t.bg_hover } else { t.bg_raised };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), fill);
    ui.painter().rect_stroke(rect, egui::CornerRadius::same(theme::R_MD), Stroke::new(if selected { 1.5 } else { 1.0 }, if selected { t.text } else { t.line }), egui::StrokeKind::Inside);
    let color = if enabled { link_color(l.kind, &b) } else { t.text_faint };
    let y = rect.min.y + 15.0;
    let half = (rect.width() / 2.0 - 10.0).min(40.0);
    paint_link_glyph(ui.painter(), egui::pos2(rect.center().x - half, y), egui::pos2(rect.center().x + half, y), l.kind, color);
    ui.painter().text(egui::pos2(rect.center().x, rect.max.y - 7.0), egui::Align2::CENTER_BOTTOM, l.label, egui::FontId::proportional(13.0), if enabled { t.text } else { t.text_faint });
    let resp = resp.on_hover_text(if enabled { format!("{}\n{}", l.label, l.tip) } else { NOT_NEEDED.to_string() });
    if enabled && resp.clicked() {
        events.push(PaletteEvent::NewLinkKind(l.kind));
    }
}


/// "More parts": today's full library, grouped, behind one closed header (hidden while a lesson limits the parts).
fn more_parts(ui: &mut Ui, cx: &ShelfCtx, events: &mut Vec<PaletteEvent>) {
    if cx.allow.is_some() {
        return;
    }
    let t = theme::tokens(ui.ctx());
    let n = cx.catalog.all().len();
    egui::CollapsingHeader::new(theme::b(format!("More parts ({n})"))).id_salt("more_parts").default_open(false).show(ui, |ui| {
        ui.add(egui::Label::new(theme::muted("Every model in the library. Drag or double-click one to add it.", &t).size(12.0)).wrap());
        let unsupported = |id: &str| cx.ref_active && !crate::problems::REF_SUPPORTED.contains(&id);
        for (group, rows) in palette_groups(cx.catalog, cx.ref_active) {
            if rows.is_empty() {
                continue;
            }
            let heading = if group.heading == "START HERE" { "Common components".to_string() } else { display_name(&group.heading.to_lowercase()) };
            egui::CollapsingHeader::new(egui::RichText::new(format!("{heading} ({})", rows.len())).color(tone_color(group.tone, &t)))
                .id_salt(("palette_group", group.heading))
                .default_open(false)
                .show(ui, |ui| {
                    for ir in &rows {
                        palette_row(ui, ir, cx.preferred_synapse, unsupported(&ir.id), events);
                    }
                });
        }
        selected_footer(ui, cx, events);
    });
}

/// Under the library: the row chosen last and its action (add it, use it for new links, or its help).
fn selected_footer(ui: &mut Ui, cx: &ShelfCtx, events: &mut Vec<PaletteEvent>) {
    let t = theme::tokens(ui.ctx());
    let Some(ir) = ui.data(|d| d.get_temp::<String>(Id::unique("toolbox_selection"))).and_then(|id| cx.catalog.get(&id)) else { return };
    let unsupported = cx.ref_active && !crate::problems::REF_SUPPORTED.contains(&ir.id.as_str());
    ui.separator();
    ui.label(theme::b(short_label(&ir.name))).on_hover_text(display_name(&ir.name));
    let role = row_role(ir);
    let supported = !unsupported && is_finished(&ir.didactic);
    let (label, instruction) = match role {
        RowRole::Group => ("Add to canvas", "Adds a group and opens its Details."),
        RowRole::Electrode => ("Add electrode...", "Choose the neuron group that will receive this current."),
        RowRole::Synapse => ("Use for new links", "Sets the type for new links. Existing links stay unchanged."),
        RowRole::Inert => ("Component help", "This component is available for reference."),
    };
    ui.add(egui::Label::new(theme::muted(if unsupported { NEEDS_FULL_ENGINE } else { instruction }, &t).size(12.0)).wrap());
    ui.horizontal_wrapped(|ui| {
        if widgets::button_small(ui, widgets::Kind::Secondary, None, label, supported || role == RowRole::Inert).clicked() {
            events.push(match role {
                RowRole::Group => PaletteEvent::CreateAtCenter(ir.id.clone()),
                RowRole::Electrode => PaletteEvent::Inject(ir.id.clone()),
                RowRole::Synapse => PaletteEvent::PreferredSynapse(ir.id.clone()),
                RowRole::Inert => PaletteEvent::ShowDocs(ir.id.clone()),
            });
        }
        if role != RowRole::Inert && ui.button("Help").clicked() {
            events.push(PaletteEvent::ShowDocs(ir.id.clone()));
        }
    });
}

/// Search results, best first: shelf parts and links as wide tiles, then library components.
fn search_results(ui: &mut Ui, cx: &ShelfCtx, q: &str, events: &mut Vec<PaletteEvent>) {
    let t = theme::tokens(ui.ctx());
    let found = search_shelf(cx.catalog, q);
    if found.is_empty() {
        ui.label(theme::muted(format!("Nothing matches \u{201c}{q}\u{201d}."), &t));
        return;
    }
    let unsupported = |id: &str| cx.ref_active && !crate::problems::REF_SUPPORTED.contains(&id);
    let w = ui.available_width();
    for f in found {
        match f {
            Found::Part(part) => {
                part_tile(ui, cx, part, egui::vec2(w, 62.0), events);
            }
            Found::Link(l) => {
                let selected = cx.link_kind == l.kind;
                link_chip(ui, cx, l, selected, egui::vec2(w, 44.0), events);
            }
            Found::Component(ir) if cx.allow.is_none() => palette_row(ui, ir, cx.preferred_synapse, unsupported(&ir.id), events),
            Found::Component(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    #[cfg(feature = "mock")]
    #[test]
    fn adding_and_help_reveal_their_panel() {
        use crate::headless::Headless;
        use crate::sidedock::DockTab;
        use crate::workspace::Panel;
        let mut h = Headless::new();
        h.frames(5);
        // Lab tools: adding shows Details (a learner's Details opens only on a click, F15)
        h.app.set_lab_tools(true);
        h.app.toggle_panel(Panel::SidePanel);
        h.app.dock_tab = DockTab::Docs;
        h.app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        assert!(h.app.selection.single_pop().is_some());
        assert!(h.app.panel_visible(Panel::SidePanel));
        assert_eq!(h.app.dock_tab, DockTab::Inspector);
        h.app.toggle_panel(Panel::SidePanel);
        h.app.apply_palette(vec![PaletteEvent::ShowDocs("bionet.lif".into())]);
        assert!(h.app.panel_visible(Panel::SidePanel));
        assert_eq!(h.app.dock_tab, DockTab::Docs);
    }

    fn ids<'a>(rows: &[&'a ComponentIr]) -> Vec<&'a str> {
        rows.iter().map(|c| c.id.as_str()).collect()
    }

    #[test]
    fn friendly_names_for_every_library_component() {
        let (cat, _) = crate::library::load_catalog();
        for ir in cat.all() {
            let d = display_name(&ir.name);
            assert!(!d.contains('_'), "{} -> {d}", ir.name);
            assert!(d.chars().next().is_some_and(|c| c.is_uppercase()), "{} -> {d}", ir.name);
            assert!(DISPLAY_NAMES.iter().any(|(n, _)| *n == ir.name), "add a display name for {}", ir.name);
        }
        assert_eq!(display_name("lif"), "Neuron (leaky integrate-and-fire)");
        assert_eq!(display_name("hh"), "Ion-channel neuron (Hodgkin-Huxley)");
        assert_eq!(display_name("new_thing"), "New thing");
    }

    /// B6 / E 2.A: no name or tooltip points at the book, and no undefined "LIF".
    #[test]
    fn names_and_blurbs_are_student_words() {
        assert_eq!(DISPLAY_NAMES.len(), 68);
        for (n, d) in DISPLAY_NAMES {
            assert!(!d.to_lowercase().contains("book") && !d.contains("LIF"), "{n}: {d}");
            assert!(PALETTE_BLURB.iter().any(|(k, _)| k == n), "add a blurb for {n}");
            assert_eq!(DISPLAY_NAMES.iter().filter(|(_, e)| e == d).count(), 1, "duplicate display name {d}");
        }
        for (n, b) in PALETTE_BLURB {
            assert!(!b.to_lowercase().contains("book"), "{n}: {b}");
            assert!(DISPLAY_NAMES.iter().any(|(k, _)| k == n), "blurb without a name: {n}");
        }
    }

    #[test]
    fn short_labels_for_groups() {
        let (cat, _) = crate::library::load_catalog();
        for ir in cat.all().iter().filter(|c| matches!(c.kind, Kind::Neuron | Kind::Input)) {
            let s = SHORT_LABELS.iter().find(|(n, _)| *n == ir.name).unwrap_or_else(|| panic!("add a short label for {}", ir.name));
            assert!(s.1.chars().count() <= 20, "{}: {}", ir.name, s.1);
        }
        assert_eq!(short_label("lif"), "Neuron");
        assert_eq!(short_label("my_lif"), "My lif");
    }

    #[test]
    fn start_here_first() {
        let (cat, _) = crate::library::load_catalog();
        let groups = palette_groups(&cat, false);
        assert_eq!(groups[0].0.heading, "START HERE");
        assert_eq!(ids(&groups[0].1), vec!["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.izhikevich", "book.stim_step"]);
    }

    #[test]
    fn every_component_has_a_group() {
        let (cat, _) = crate::library::load_catalog();
        let groups = palette_groups(&cat, false);
        let all: Vec<&str> = groups.iter().flat_map(|(_, r)| r.iter().map(|c| c.id.as_str())).collect();
        assert_eq!(all.len(), cat.all().len());
        let mut sorted = all.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len(), "a component is listed twice");
        assert!(groups.iter().all(|(g, _)| g.heading != "OTHER"), "the built-in library needs no OTHER group");
        let listed: usize = PALETTE_ORDER.iter().map(|g| g.names.len()).sum();
        assert_eq!(listed, 68);
        for g in PALETTE_ORDER.iter() {
            for n in g.names {
                assert!(cat.all().iter().any(|c| c.name == *n), "{} lists unknown {n}", g.heading);
            }
        }
    }

    #[test]
    fn electrodes_not_in_synapse_radios() {
        let (cat, _) = crate::library::load_catalog();
        for (g, rows) in palette_groups(&cat, false) {
            for c in rows {
                if is_electrode(&c.name) {
                    assert_eq!(row_role(c), RowRole::Electrode, "{}", c.id);
                    assert!(matches!(g.heading, "START HERE" | "CURRENT INJECTION"), "{} under {}", c.id, g.heading);
                }
            }
        }
        assert_eq!(ELECTRODES.iter().filter(|n| cat.all().iter().any(|c| c.name == **n)).count(), 6);
    }

    /// B14: learning rules are radio rows (which always have a "?" button), never dead grey labels.
    #[test]
    fn learning_rows_are_radios_with_help() {
        let (cat, _) = crate::library::load_catalog();
        let groups = palette_groups(&cat, false);
        let (_, rows) = groups.iter().find(|(g, _)| g.heading == "LEARNING AND PLASTICITY").unwrap();
        assert_eq!(rows.len(), 7);
        assert!(rows.iter().all(|c| row_role(c) == RowRole::Synapse));
    }

    #[test]
    fn practice_engine_sorts_runnable_first() {
        let (cat, _) = crate::library::load_catalog();
        let groups = palette_groups(&cat, true);
        let (_, syn) = groups.iter().find(|(g, _)| g.heading == "SYNAPSES").unwrap();
        // runnable on the built-in engine first (exp_curr runs there since the engine lane added it)
        assert!(syn.iter().take_while(|c| crate::problems::REF_SUPPORTED.contains(&c.id.as_str())).any(|c| c.id == "bionet.exp_cond_stdp"));
        assert!(crate::problems::REF_SUPPORTED.contains(&syn[0].id.as_str()));
        assert_eq!(ids(&groups[0].1), vec!["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.izhikevich", "book.stim_step"]);
    }

    #[test]
    fn unknown_components_go_to_their_kind() {
        let (cat, _) = crate::library::load_catalog();
        let mut comps = cat.all().to_vec();
        let mut mine = cat.get("bionet.lif").unwrap().clone();
        mine.id = "user.lif".into();
        mine.name = "my_lif".into();
        let mut odd = mine.clone();
        odd.id = "user.adapter".into();
        odd.name = "my_adapter".into();
        odd.kind = Kind::Adapter;
        comps.push(mine);
        comps.push(odd);
        let c2 = Catalog::new(comps);
        let groups = palette_groups(&c2, false);
        let (_, simple) = groups.iter().find(|(g, _)| g.heading == "NEURONS: SIMPLE").unwrap();
        assert_eq!(simple.last().unwrap().id, "user.lif");
        let (g, rows) = groups.last().unwrap();
        assert_eq!((g.heading, ids(rows)), ("OTHER", vec!["user.adapter"]));
    }

    #[test]
    fn link_fallback_order() {
        let (cat, _) = crate::library::load_catalog();
        let order = link_synapse_order(&cat);
        assert_eq!(order[0].id, "bionet.exp_cond");
        assert_eq!(order[1].id, "bionet.exp_curr");
        assert!(order.iter().all(|c| c.kind == Kind::Synapse && !is_electrode(&c.name)));
    }

    /// Rows out of view are skipped from the second frame on, and the list keeps exactly the same height.
    #[test]
    fn hidden_rows_keep_layout() {
        let (cat, _) = crate::library::load_catalog();
        let ctx = egui::Context::default();
        let mut ends = Vec::new();
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 2000.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                ui.set_clip_rect(Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 100.0)));
                let mut help = false;
                for ir in cat.all() {
                    row(ui, ir, false, true, &|| ir.name.clone(), &mut help);
                }
                ends.push(ui.cursor().min.y);
            });
            out.textures_delta.clear();
        }
        assert!(cat.all().len() * 30 > 200, "enough rows to scroll");
        assert_eq!(ends[0], ends[1]);
        assert_eq!(ends[1], ends[2]);
    }

    fn first(cat: &Catalog, q: &str) -> String {
        match search_shelf(cat, q).first() {
            Some(Found::Part(p)) => p.label.to_string(),
            Some(Found::Link(l)) => l.label.to_string(),
            Some(Found::Component(c)) => c.id.clone(),
            None => String::new(),
        }
    }

    /// Plain words find the shelf parts first (Critic acceptance test 10: the timed input is the first result).
    #[test]
    fn search_ranks_plain_words() {
        let (cat, _) = crate::library::load_catalog();
        for (q, want) in [("one spike", "One spike"), ("at a time", "One spike"), ("brake", "Inhibit"), ("rhythm", "Steady beat"), ("tired", "Tiring neuron"), ("neuron", "Neuron"), ("rain", "Random spikes"), ("learn", "Learn"), ("hodgkin", "bionet.hh")] {
            assert_eq!(first(&cat, q), want, "{q}");
        }
        let turns: Vec<String> = search_shelf(&cat, "take turns").iter().take(2).map(|f| match f {
            Found::Part(p) => p.label.to_string(),
            Found::Link(l) => l.label.to_string(),
            Found::Component(c) => c.id.clone(),
        }).collect();
        assert_eq!(turns, vec!["Tiring neuron", "Inhibit"]);
        assert!(search_shelf(&cat, "zzzz").is_empty());
        assert!(search_shelf(&cat, "at a time").iter().all(|f| !matches!(f, Found::Component(c) if !display_name(&c.name).to_lowercase().contains("at a time"))), "no description-only noise under a clear shelf match");
    }

    #[test]
    fn shelf_parts_exist_and_lessons_can_limit_them() {
        let (cat, _) = crate::library::load_catalog();
        for p in &SHELF_PARTS {
            assert!(cat.get(p.component).is_some(), "{}", p.component);
        }
        let allow = vec!["bionet.lif".to_string(), "bionet.exp_cond".to_string()];
        let cx = ShelfCtx { catalog: &cat, preferred_synapse: "bionet.exp_cond", link_kind: LinkKind::Excite, locked: false, ref_active: true, allow: Some(&allow), compact: false };
        assert!(cx.allows("bionet.lif") && !cx.allows("bionet.poisson"));
        let free = ShelfCtx { allow: None, ..cx };
        assert!(free.allows("bionet.poisson"));
    }

    #[test]
    fn search_filters_components() {
        let (cat, _) = crate::library::load_catalog();
        let lif = cat.get("bionet.lif").expect("lif");
        assert!(matches_search(lif, ""));
        assert!(matches_search(lif, "leaky"));
        assert!(matches_search(lif, "INTEGRATE leaky"));
        assert!(!matches_search(lif, "hodgkin"));
        let n = cat.all().iter().filter(|c| matches_search(c, "hodgkin")).count();
        assert!(n >= 2 && n < cat.all().len(), "{n}");
    }

    #[test]
    fn drop_world_pos() {
        let view = ViewTransform { offset: vec2(100.0, 50.0), zoom: 2.0 };
        let (c, w) = drop_to_create("bionet.lif", pos2(210.0, 110.0), &view, pos2(10.0, 10.0));
        assert_eq!(c, "bionet.lif");
        assert_eq!(w, pos2(50.0, 25.0));
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::headless::Headless;

    fn click_label(h: &mut Headless, label: &str) {
        let rect = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter()
            .find(|(text, _)| text == label).unwrap_or_else(|| panic!("{label:?} must be visible")).1;
        h.click(rect.center());
        h.frames(3);
    }

    /// Clicks a label on the shelf (left of the canvas; the bench has other "Learn"s).
    fn click_shelf(h: &mut Headless, label: &str) {
        let left = h.app.canvas_rect.left();
        let rect = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter()
            .rfind(|(text, r)| text == label && r.center().x < left).unwrap_or_else(|| panic!("{label:?} must be on the shelf")).1;
        h.click(rect.center());
        h.frames(3);
    }

    #[test]
    fn shelf_click_adds_a_one_cell_neuron() {
        let mut h = Headless::new();
        h.frames(8);
        click_shelf(&mut h, "Neuron");
        let first = h.app.selection.single_pop().unwrap();
        assert_eq!((h.app.model.pops[&first].component.as_str(), h.app.model.pops[&first].size), ("bionet.lif", 1));
        click_shelf(&mut h, "Random spikes");
        let second = h.app.selection.single_pop().unwrap();
        assert_ne!(first, second);
        assert_eq!(h.app.model.pops[&second].size, crate::defaults::RANDOM_SPIKES_SIZE);
        assert_eq!(h.app.model.param(second, "rate"), Some(crate::defaults::RANDOM_SPIKES_RATE));
        assert!(!h.app.model.body(first).unwrap().intersects(h.app.model.body(second).unwrap()), "new groups must remain separately visible");
        h.app.do_undo();
        assert_eq!(h.app.model.pops.len(), 1);
    }

    #[test]
    fn shelf_works_in_a_small_window() {
        let mut h = Headless::new();
        h.set_width(900.0);
        h.set_height(600.0);
        h.frames(8);
        // narrow windows fold the shelf into the "Parts" rail; opened, it lies over the canvas
        assert!(crate::shot::collect_texts(&h.last_shapes).iter().any(|t| t == "Parts"));
        h.app.ws.rail_open = true;
        h.frames(4);
        click_label(&mut h, "One spike");
        assert_eq!(h.app.model.pops.len(), 1);
    }

    #[test]
    fn shelf_drag_adds_a_part() {
        let mut h = Headless::new();
        h.frames(8);
        let source = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(text, _)| text == "Steady beat").unwrap().1.center();
        let target = h.app.canvas_rect.right_bottom() - egui::vec2(80.0, 80.0);
        h.press(source);
        h.hover(source + egui::vec2(15.0, 0.0));
        h.hover(target);
        h.release(target);
        assert_eq!(h.app.model.pops.len(), 1);
        let pop = h.app.selection.single_pop().unwrap();
        assert_eq!(h.app.model.pops[&pop].component, "bionet.regular_input");
    }

    #[test]
    fn shelf_link_choice_sets_new_links() {
        let mut h = Headless::new();
        h.frames(8);
        click_shelf(&mut h, "Inhibit");
        assert_eq!(h.app.new_link_kind(), super::LinkKind::Inhibit);
        assert_eq!(h.app.preferred_synapse, "bionet.exp_cond");
        click_shelf(&mut h, "Learn");
        assert_eq!(h.app.preferred_synapse, "bionet.exp_cond_stdp");
        assert_eq!(h.app.new_link_kind(), super::LinkKind::Learn);
        click_shelf(&mut h, "Excite");
        assert_eq!(h.app.new_link_kind(), super::LinkKind::Excite);
        assert!(h.app.model.projs.is_empty(), "choosing a link kind must not connect anything");
        // F16: a new network, a lesson or an example starts with Excite again
        click_shelf(&mut h, "Inhibit");
        h.app.new_network();
        assert_eq!(h.app.new_link_kind(), super::LinkKind::Excite);
        click_shelf(&mut h, "Inhibit");
        h.app.start_lesson(0).unwrap();
        assert_eq!(h.app.new_link_kind(), super::LinkKind::Excite);
    }

    #[test]
    fn more_parts_opens_the_full_library() {
        let mut h = Headless::new();
        h.set_height(1400.0);
        h.frames(8);
        let n = h.app.catalog.all().len();
        click_label(&mut h, &format!("More parts ({n})"));
        click_label(&mut h, "Common components (5)");
        click_label(&mut h, "Izhikevich neuron (many firing patterns)");
        click_label(&mut h, "Add to canvas");
        let pop = h.app.selection.single_pop().unwrap();
        assert_eq!(h.app.model.pops[&pop].component, "bionet.izhikevich");
    }

    #[test]
    fn rejected_electrode_drop_does_not_create_an_undo_entry() {
        let mut h = Headless::new();
        h.frames(8);
        h.app.load_demo();
        h.frames(5);
        h.app.undo.clear();
        let revision = h.app.undo.rev;
        let target = h.app.canvas_rect.right_bottom() - egui::vec2(20.0, 20.0);
        h.press(target);
        egui::DragAndDrop::set_payload(&h.ctx, super::PaletteDrag { component: "book.stim_step".into() });
        h.release(target);
        assert_eq!(h.app.model.pops.len(), 3);
        assert!(!h.app.undo.can_undo());
        assert_eq!(h.app.undo.rev, revision);
    }

    /// Search shows the matching shelf parts and library models, and the library's checking versions only when asked.
    #[test]
    fn search_reveals_library_models() {
        let mut h = Headless::new();
        h.set_height(3000.0);
        h.frames(8);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t == "Ion-channel neuron (Hodgkin-Huxley)"), "the library starts closed");
        h.app.ws.palette_search = "hodgkin".to_string();
        h.frames(8);
        let searched = crate::shot::collect_texts(&h.last_shapes);
        assert!(searched.iter().any(|t| t == "Ion-channel neuron (Hodgkin-Huxley)"), "search reveals matching advanced neurons: {searched:?}");
    }

    /// Integration pass: no palette name ends in an ellipsis at the default palette width (names wrap to three lines).
    #[test]
    fn palette_names_are_not_cut() {
        let mut h = Headless::new();
        h.set_height(6000.0);
        h.app.ws.palette_search = "neuron".to_string();
        h.frames(8);
        let names: Vec<&str> = super::DISPLAY_NAMES.iter().map(|(_, d)| *d).collect();
        let mut cut = Vec::new();
        for c in &h.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                if t.galley.elided && names.contains(&t.galley.text()) {
                    cut.push(t.galley.text().to_string());
                }
            }
        }
        assert!(cut.is_empty(), "palette names cut: {cut:?}");
    }
}
