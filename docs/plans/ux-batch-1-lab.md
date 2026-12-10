# UX batch 1: the Lab (palette, inspector, docs, links, problems, plot empty states)

Executor: follow this file top to bottom. Every design decision is made here; do not improvise. If something in this
plan does not compile or a test named here fails for a reason this plan does not foresee, fix the smallest thing that
keeps the plan's intent, and write what you did in your final report.

Sources: `docs/usability/review-B-lab.md` (all of it), the rows of `review-E-language.md` section 2 whose file is
owned here, and `review-C-lessons.md` C3. Every file:line below was re-checked against the tree on 2026-11-15.

## 0. Ground rules

- **Files you may edit** (all under `crates/bionet-app/src/`): `palette.rs`, `docs_panel.rs`, `inspector.rs`,
  `problems.rs`, `links.rs`, `snap.rs`, `model.rs`, `hit.rs`, `canvas.rs`, `plots.rs` (only the parts named in
  section 4.10), plus exactly these lines in shared or foreign test files: `shot.rs` lines 375, 390, 395;
  `polish_shots.rs` line 469; `research/tests.rs` line 124 (a cross-batch pin, see 4.11). Nothing else.
- Never change a component id (`bionet.*`, `book.*`), a lesson id, a step id, a pinned number, a grading value or an
  option order. Only display text, the palette layout, and the behaviour described below change.
- Rust is built and tested only on `dn1` (commands in section 5). Never start the GUI. Shots are rendered headless.
- Shell: the dn1 login shell is fish, so always send scripts as `ssh dn1 'bash -s' <<'EOF' ... EOF`.

## 1. What the reviews got wrong or what is already done (dropped or changed)

| Finding | Status | Why |
|---|---|---|
| B2, last bullet (restrict P007 to non-negative synapses) | **already done** | `problems.rs:275` already tests `bionet_doc::compile::NONNEG_WEIGHT_SYNAPSES` (exp_cond, exp_cond_stdp). Only the P007 text changes (E G6). A test that pins it is added. |
| B3 "hidden silent source + electrode glyph" | **changed** | A hidden group needs a model flag, save format and hit-test changes in files this batch does not own. The drop creates a visible one-neuron group named `Electrode source` and an all-to-all link instead. |
| B3/B5 "drop the current step on the LIF neuron" | **review is wrong** | `engine-julia/src/build.jl:265-289`: the built-in synapses (`bionet.exp_cond`, `bionet.exp_cond_stdp`) may only target `bionet.lif`, and every generated synapse (all electrodes, `exp_curr`, `alpha_*`, ...) may only target other neurons. So an electrode can never drive the Simple neuron. The electrode drop refuses that with a helpful message, START HERE puts the Current step last (after Izhikevich), and the link synapse chooser now follows this pairing rule (it used to pick `exp_cond` for any current input, which the full engine refuses at build). |
| B5 appendix group "BOOK-CHECK VERSIONS" and names with "book" | **changed** | Book references are forbidden. The group is `FOR CHECKING RESULTS`; the ten names are rewritten (table 2.1). |
| B7 "Detail level 4 of 6" | **changed** | The rung range is 1..5 and its meaning is not verified. The inspector and Docs show `How real: {status}` (the component's own status words) with the id in the hover; Docs also shows the id in a footer. |
| B12 colour legend line in the SPIKES header | **dropped** | The plots header belongs to the plots painter (not this batch), and the header has no room (polish legend tests). Group names now say Excitatory/Inhibitory instead. Handed to batch 3. |
| B14 "if any can serve as a link synapse, list them as radios" | **confirmed** | Plasticity components are link synapses (CONTRACT A4, `crates/bionet-doc/src/validate.rs:233`, 20 example links). They become radio rows. |
| B13 root cause | **found** | The 3-column `Grid` in Docs widens the whole Ui past the panel; every later label then wraps at that wider width. Replaced by a two-line list. |
| E A1-A5, G19, G20 (palette names) | **superseded** | Review B's appendix names are used (de-booked, table 2.1). |
| E 2.E renames of the existing LIF labels ("Leak time" -> "Membrane time constant", ...) | **declined** | Review C11 (batch 4 lesson hints) and the game HUD stills use the current labels, and review B lists those rows as working. Only the `Setting` fallback is replaced. |
| E C9 (default group name = display name) | **changed** | B7's short label is used ("Simple neuron 3"); full display names are too long for card headers. |
| B4 test "label at most 32 characters" | **changed** | Cable labels need up to 39 characters; the limit is 44. |

## 2. Change table

Risk: L = text only, M = small behaviour change, H = behaviour change with new code paths.

| Id | Closes | File (current lines) | Old | New | Risk | Test |
|---|---|---|---|---|---|---|
| P1 | B5, B6, B14, B3 (palette part), E A1-A5, B21, C10, G19, G20, C3 | `palette.rs` whole file | flat NEURONS / INPUTS / SYNAPSES / OTHER lists, book names, `one_sentence` tooltips, electrodes as radios, plasticity as dead grey text | full new file in 4.1: 10 groups, START HERE first, collapsed FOR CHECKING RESULTS, new names and tooltips, electrodes as drag rows, plasticity as radio rows, runnable rows first on the practice engine, two-line names | H | 6.1 |
| D1 | B4, C3, B7 (Docs), B13, E B31, C1, C2, C3, G14, G18 | `docs_panel.rs` whole file | `friendly_param` returns `"Setting"` for 68% of parameters; raw names; 3-column grid clips | full new file in 4.2 | M | 6.2 |
| S1 | B11, B3 (snap part), B14 (radios work) | `snap.rs` whole file | developer messages, silent substitute, any synapse for any target | full new file in 4.3 | H | 6.3 |
| L1 | B1, B2 (hover), B12 (colour truth) | `links.rs:16-57, 103-108`, tests | backward links collapse onto the forward line; hover says nS for every synapse; only e_rev decides inhibition | section 4.4 | H | 6.4 |
| H1 | B1 (fit) | `hit.rs:5, 35-49`, tests | links routed without body info; fit ignores links | section 4.5 | M | 6.5 |
| M1 | B7, B12, B2, B3, E F16, G12 | `model.rs:6-8, 98, 111-134, 157-163, 282, 298, 313, 333-352`, tests | `lif 1`, `E`/`I`/`Input`, weight 1 for every synapse, no electrode drop | section 4.6 | M | 6.6 |
| I1 | B2, B7, B8 (chips), B10, B18, E B23, B30, C4, C5, G7, G8, G9, G18 | `inspector.rs` | nS 0..100 for every link, raw names, rung, `live`/`rebuild` chips, 0.01 1/ms, `#0` | section 4.7 | H | 6.7 |
| C1 | B1 (fit), B3 (drop), B11 (chip, toast), B12 (count), B2 (chip label) | `canvas.rs:98-100, 143-156, 251, 322, 337, 462, 492-496` | fit on groups only; raw drop; `N=1000`; `w 1`; `{name}: {:?}`; `#index` | section 4.8 | M | shots (step 7) |
| R1 | E C6, C7, C8, F12, G5, G6 | `problems.rs:171-226, 281, 295`, tests | raw names, `dt`, no next step | section 4.9 | L | 6.9 |
| Q1 | B9, B18, A17/G11 (voltage text), B12 (raster title) | `plots.rs:294-297, 466, 538-548, 608-614`, tests | "Press Run" after a silent run, "Click a neuron" while a neuron is recorded | section 4.10 | M | 6.10 |
| T1 | pins | `shot.rs:375, 390, 395`, `polish_shots.rs:469`, `research/tests.rs:124` | old strings | section 4.11 | L | full suite |

## 3. Final texts (the single source; section 4 code uses exactly these)

### 3.1 Palette display names (`DISPLAY_NAMES`, key = component short name, in palette order)

| key | new display name |
|---|---|
| lif | Simple neuron (leaky integrate-and-fire) |
| poisson | Random spike source |
| exp_cond | Standard synapse |
| izhikevich | Izhikevich neuron (many firing patterns) |
| stim_step | Current step (electrode) |
| adaptive_lif | Simple neuron that tires (adaptation) |
| lif_noise | Simple neuron with noise |
| perfect_if | Neuron without leak (perfect integrator) |
| qif | Neuron with a soft threshold (quadratic) |
| adex | Realistic-spike neuron (AdEx) |
| resonate_fire | Ringing neuron (resonate-and-fire) |
| lif_cond | Simple neuron, excitatory and inhibitory inputs |
| lif_curr | Simple neuron for current synapses |
| rate_unit | Firing-rate neuron |
| surrogate_lif | Trainable spiking layer |
| hh | Ion-channel neuron (Hodgkin-Huxley) |
| hh_vclamp | Ion channels with voltage held fixed (clamp) |
| fhn | Two-variable spiking model (FitzHugh-Nagumo) |
| izhikevich2007 | Izhikevich neuron in physical units |
| izh2007_cond | Izhikevich neuron, excitatory and inhibitory inputs |
| cable_passive | Passive dendrite (cable) |
| cable_hh | Spiking axon (active cable) |
| regular_input | Regular spike source (metronome) |
| single_spike | Single spike |
| burst_input | Burst source |
| poisson_inhom | Random spike source, changing rate |
| poisson_ref | Random spike source with rest time |
| poisson_corr | Random spike source, partly synchronised |
| stim_dc | Constant current (electrode) |
| stim_pulse_train | Current pulses (electrode) |
| stim_ramp | Current ramp (electrode) |
| stim_sine | Wavy current (electrode) |
| stim_alpha | Smooth current bump (electrode) |
| exp_curr | Current synapse |
| exp_curr_inh | Inhibitory current synapse |
| alpha_cond | Smooth synapse (rise and fall) |
| alpha_cond_inh | Smooth inhibitory synapse |
| dual_exp_cond | Synapse with adjustable rise and fade |
| alpha_curr | Smooth current synapse |
| delta_curr | Instant-kick synapse |
| quantal_syn | Unreliable synapse |
| exp_cond_stdp | Learning synapse (spike timing) |
| alpha_cond_site | Excitatory synapse on a dendrite spot |
| alpha_cond_inh_site | Inhibitory synapse on a dendrite spot |
| stdp_mult_alpha | Spike-timing learning rule |
| stdp_inverted | Reversed spike-timing rule |
| hebb_rate | Fire together, wire together (Hebbian rule) |
| bcm | Sliding-threshold learning rule (BCM) |
| stp_tm | Synapse that tires or warms up (short-term) |
| ltp_early_late | Short and long memory (early and late LTP) |
| nmda_cond | Coincidence-detecting synapse (NMDA) |
| rc_circuit | RC circuit (a membrane without spikes) |
| nernst | Ion battery (Nernst potential) |
| damped_spring | Damped spring |
| linear_osc | Simple oscillator |
| vanderpol | Self-sustained oscillator (Van der Pol) |
| lotka_volterra | Predator and prey |
| lorenz | Chaos (Lorenz system) |
| hh_book | Ion-channel neuron, exact published steps |
| izhikevich2007_gs | Izhikevich neuron, voltage updated first |
| izh2007_cond_si | Izhikevich with inputs, extra-stable version |
| lif_analytic | Simple neuron, exact formula |
| lif_norm_exact | Unit-free simple neuron, exact steps |
| lif_norm_euler | Unit-free simple neuron, simple steps |
| exp_cond_gen | Standard synapse, written out in equations |
| exp_trace_euler | Standard synapse, simple steps (less accurate) |
| alpha_direct | Smooth synapse, summed spike by spike |
| stdp_mult_direct | Spike-timing rule, summed pair by pair |

68 rows = the 68 files in `components/`. The tooltip blurbs (`PALETTE_BLURB`) and short labels (`SHORT_LABELS`) are in
the code of 4.1.

### 3.2 Palette groups (`PALETTE_ORDER`)

| # | heading | subtitle (muted, 12 px; empty = none) | collapsed | rows |
|---|---|---|---|---|
| 0 | START HERE | The parts most first networks use. | no | lif, poisson, exp_cond, izhikevich, stim_step |
| 1 | NEURONS: SIMPLE | | no | adaptive_lif, lif_noise, perfect_if, qif, adex, resonate_fire, lif_cond, lif_curr, rate_unit, surrogate_lif |
| 2 | NEURONS: DETAILED | | no | hh, hh_vclamp, fhn, izhikevich2007, izh2007_cond |
| 3 | DENDRITES AND AXONS | | no | cable_passive, cable_hh |
| 4 | INPUTS | Spike sources that drive your neurons. | no | regular_input, single_spike, burst_input, poisson_inhom, poisson_ref, poisson_corr |
| 5 | CURRENT INJECTION | Electrodes: drop one onto a neuron group to inject current. | no | stim_dc, stim_pulse_train, stim_ramp, stim_sine, stim_alpha |
| 6 | SYNAPSES | New links use the checked synapse. | no | exp_curr, exp_curr_inh, alpha_cond, alpha_cond_inh, dual_exp_cond, alpha_curr, delta_curr, quantal_syn, exp_cond_stdp, alpha_cond_site, alpha_cond_inh_site |
| 7 | LEARNING AND PLASTICITY | Synapses that change with use. Check one, then link into an excitatory input. | no | stdp_mult_alpha, stdp_inverted, hebb_rate, bcm, stp_tm, ltp_early_late, nmda_cond |
| 8 | WARM-UPS (NOT NEURONS) | Simple systems that show the math behind neurons. | no | rc_circuit, nernst, damped_spring, linear_osc, vanderpol, lotka_volterra, lorenz |
| 9 | FOR CHECKING RESULTS | Exact step-by-step copies of published programs, for comparing methods and checking numbers. | **yes** ("Show 10 components") | hh_book, izhikevich2007_gs, izh2007_cond_si, lif_analytic, lif_norm_exact, lif_norm_euler, exp_cond_gen, exp_trace_euler, alpha_direct, stdp_mult_direct |

Unknown and user components go to the end of their kind's group: electrode name -> 5, Input -> 4, Neuron -> 1,
Synapse -> 6, Plasticity -> 7; any other kind -> a trailing `OTHER` group (disabled label plus "?"). On the practice
engine each group's rows are stably sorted with the runnable ids (`problems::REF_SUPPORTED`) first.

Row behaviour by role: Neuron/Input = drag row (double-click adds at the centre); electrode (`stim_*`) = drag row, no
double-click; Synapse/Plasticity = radio row (custom painted, name wraps to 2 lines) with "?"; other kinds = disabled
label with "?". Every name may wrap to 2 lines (ellipsis after that).

### 3.3 Parameter labels (`docs_panel::friendly_param`; the full tables are in 4.2)

- The existing 19 labels stay as they are (`Leak time`, `Membrane size (capacitance)`, ... `Travel time`).
- Component-specific: the five Izhikevich components get `Recovery speed (a)`, `Recovery sensitivity (b)`,
  `Voltage after a spike (c)`, `Recovery jump after a spike (d)`, `Voltage gain (k)`; `c_m` of `bionet.izhikevich` and
  `resonate_fire` is `Input scaling (C)`; rc_circuit `V0`/`R`/`C`/`E` = `Starting voltage`/`Resistance`/
  `Capacitance`/`Battery voltage`; every other case is in 4.2.
- Cable: `seg{K}_{field}` -> `Segment {K}: {field words}` (for example `Segment 8: capacitance factor (myelin)`),
  `inj{K}_amp` -> `Input current (injection {K})`, `inj{K}_comp` -> `Entry compartment (injection {K})`.
- Fallback: `friendly_param` = the parameter name with spaces and a capital (`my_param` -> `My param`);
  `param_label` (used where the declaration is at hand) = the doc text up to the first `: `, `; `, `, `, ` (` or `. `,
  at most 40 characters, then the same name fallback. The word `Setting` is never produced.

### 3.4 Snap messages (canvas chip and toast)

| case | text |
|---|---|
| wrong direction | `Drag from an output dot to an input dot (outputs are on the right of a group, inputs on the left).` |
| dot gone | `That dot no longer exists. Try again.` |
| source not spikes | `Can't connect: this output sends {src}, but a link can only carry spikes. Start from an output dot that sends spikes.` |
| no synapse makes the input's type | `Can't connect: this input takes {dst}, but a link carries spikes. Try another left-hand dot.` |
| a synapse type fits but none pairs with this neuron | `Can't connect: none of your synapses can drive this group through this dot. Try another input dot.` |
| substitute used (toast) | `Used {display name}: the checked synapse does not fit this input.` |

`{src}`/`{dst}` words: Spikes `spikes`, Voltage `voltage`, Current `current`, Conductance `channel opening
(conductance)`, Rate `firing rate`, Modulator `modulator signal`, Error `error signal`, Reward `reward signal`,
Data `data`.

### 3.5 Electrode drop messages

- missed: `Drop the electrode onto a neuron group: it injects current into that group.`
- Simple neuron: `An electrode cannot drive the Simple neuron (leaky integrate-and-fire). Give that group a Steady push (input current) instead, or use \u{201c}Simple neuron for current synapses\u{201d}.`
- no current input: `\u{201c}{group name}\u{201d} has no current input, so an electrode cannot drive it.`
- no single_spike component: `The Single spike component is missing, so BioNet cannot add an electrode.`

### 3.6 Plot empty states (`plots.rs`; each is (long, short, tiny))

| const | long | short | tiny |
|---|---|---|---|
| `RASTER_EMPTY` (unchanged) | Add a group of neurons to see its spikes here. | Add neurons to see spikes. | Add neurons. |
| `RASTER_PRESS_RUN` (unchanged, step 0 only) | Press Run to see spikes here. | Press Run to see spikes. | Press Run. |
| `RASTER_NO_SPIKES` (new) | No spikes yet: no neuron has reached its firing threshold. Give it more input (a steady push or a stronger link). | No spikes yet: not enough input. | No spikes yet. |
| `RASTER_NO_SPIKES_HERE` (new) | No spikes in this time window. Double-click the plot to jump back to now. | No spikes in this window. | No spikes here. |
| `VOLTAGE_EMPTY` (changed) | Zoom in until you see individual neurons, then click one to record its voltage. | Click a neuron to see its voltage. | Click a neuron. |
| `VOLTAGE_FOCUSED` (new) | Recording the neuron you clicked. Press Run or Step to see its voltage. | Press Run to see its voltage. | Press Run. |

Raster card title `Raster` -> `Raster: one dot per spike`.

## 4. Code

### 4.1 `crates/bionet-app/src/palette.rs`: replace the whole file with this

```rust
//! Component palette: drag sources for groups and electrodes, the synapse new links use, demo loader.
use crate::catalog::{is_finished, missing_didactic, Catalog};
use crate::geom::ViewTransform;
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets;
use bionet_core::ir::{ComponentIr, Kind};
use egui::{Color32, Id, PointerButton, Pos2, Rect, Stroke, Ui};

#[derive(Clone, Debug, PartialEq)]
pub struct PaletteDrag {
    pub component: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteEvent {
    CreateAtCenter(String),
    LoadDemo,
    PreferredSynapse(String),
    ShowDocs(String),
    OpenGallery,
}

/// Friendly display names of the library components (P2-11, B6), in palette order. Keyed on the component's short
/// name, never its id, so saved networks and lessons are not affected. The short name stays in the tooltip.
const DISPLAY_NAMES: &[(&str, &str)] = &[
    ("lif", "Simple neuron (leaky integrate-and-fire)"),
    ("poisson", "Random spike source"),
    ("exp_cond", "Standard synapse"),
    ("izhikevich", "Izhikevich neuron (many firing patterns)"),
    ("stim_step", "Current step (electrode)"),
    ("adaptive_lif", "Simple neuron that tires (adaptation)"),
    ("lif_noise", "Simple neuron with noise"),
    ("perfect_if", "Neuron without leak (perfect integrator)"),
    ("qif", "Neuron with a soft threshold (quadratic)"),
    ("adex", "Realistic-spike neuron (AdEx)"),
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
    ("regular_input", "Regular spike source (metronome)"),
    ("single_spike", "Single spike"),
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
    ("adex", "Makes its own spike upstroke and gets tired with each spike; reproduces most firing patterns seen in the cortex."),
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
    ("lif", "Simple neuron"),
    ("poisson", "Random input"),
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
    ("regular_input", "Metronome"),
    ("single_spike", "Single spike"),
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
    PaletteGroup { heading: "START HERE", subtitle: "The parts most first networks use.", tone: Tone::Accent, collapsed: false, names: &["lif", "poisson", "exp_cond", "izhikevich", "stim_step"] },
    PaletteGroup { heading: "NEURONS: SIMPLE", subtitle: "", tone: Tone::Neuron, collapsed: false, names: &["adaptive_lif", "lif_noise", "perfect_if", "qif", "adex", "resonate_fire", "lif_cond", "lif_curr", "rate_unit", "surrogate_lif"] },
    PaletteGroup { heading: "NEURONS: DETAILED", subtitle: "", tone: Tone::Neuron, collapsed: false, names: &["hh", "hh_vclamp", "fhn", "izhikevich2007", "izh2007_cond"] },
    PaletteGroup { heading: "DENDRITES AND AXONS", subtitle: "", tone: Tone::Neuron, collapsed: false, names: &["cable_passive", "cable_hh"] },
    PaletteGroup { heading: "INPUTS", subtitle: "Spike sources that drive your neurons.", tone: Tone::Input, collapsed: false, names: &["regular_input", "single_spike", "burst_input", "poisson_inhom", "poisson_ref", "poisson_corr"] },
    PaletteGroup { heading: "CURRENT INJECTION", subtitle: "Electrodes: drop one onto a neuron group to inject current.", tone: Tone::Input, collapsed: false, names: &["stim_dc", "stim_pulse_train", "stim_ramp", "stim_sine", "stim_alpha"] },
    PaletteGroup { heading: "SYNAPSES", subtitle: "New links use the checked synapse.", tone: Tone::Synapse, collapsed: false, names: &["exp_curr", "exp_curr_inh", "alpha_cond", "alpha_cond_inh", "dual_exp_cond", "alpha_curr", "delta_curr", "quantal_syn", "exp_cond_stdp", "alpha_cond_site", "alpha_cond_inh_site"] },
    PaletteGroup { heading: "LEARNING AND PLASTICITY", subtitle: "Synapses that change with use. Check one, then link into an excitatory input.", tone: Tone::Other, collapsed: false, names: &["stdp_mult_alpha", "stdp_inverted", "hebb_rate", "bcm", "stp_tm", "ltp_early_late", "nmda_cond"] },
    PaletteGroup { heading: "WARM-UPS (NOT NEURONS)", subtitle: "Simple systems that show the math behind neurons.", tone: Tone::Muted, collapsed: false, names: &["rc_circuit", "nernst", "damped_spring", "linear_osc", "vanderpol", "lotka_volterra", "lorenz"] },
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

const NEEDS_FULL_ENGINE: &str = "Needs the full engine. The practice engine, running now, runs only the Simple neuron, the Random spike source and the two standard synapses.";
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

fn group_header(ui: &mut Ui, text: &str, col: egui::Color32) {
    ui.add_space(theme::SP_M);
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(3.0, 14.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 1.5, col);
        ui.label(theme::overline(text, &theme::tokens(ui.ctx())).color(col));
    });
    ui.add_space(theme::SP_XS);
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
    let mut s = blurb(ir).to_string();
    if row_role(ir) == RowRole::Electrode {
        s.push('\n');
        s.push_str(ELECTRODE_HOW);
    }
    s.push_str(&format!("\nShort name: {}", ir.name));
    s
}

/// One drag row (groups and electrodes). The name wraps to at most two lines. Returns (row response of the drag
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
            job.wrap = egui::text::TextWrapping { max_width: label_w, max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };
            let g = ui.painter().layout_job(job);
            let h = (g.size().y + 10.0).max(30.0);
            ui.set_min_size(egui::vec2(w, h));
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            let hovered = resp.hovered() || ui.rect_contains_pointer(rect);
            if hovered && !greyed {
                ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), t.kind_soft(ir.kind));
            }
            let tile = Rect::from_center_size(egui::pos2(rect.min.x + 4.0 + 11.0, rect.center().y), egui::vec2(22.0, 22.0));
            icons::paint_comp_tile(ui.painter(), tile, icon, ir.kind, &t, greyed);
            ui.painter().galley(egui::pos2(tile.max.x + 8.0, rect.center().y - g.size().y / 2.0), g, t.text);
            resp
        };
        if drag {
            let r = ui.dnd_drag_source(Id::unique(("palette", &ir.id)), PaletteDrag { component: ir.id.clone() }, draw).response;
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

/// One radio row (synapses and learning rules): a painted radio dot and a name that wraps to two lines.
fn synapse_row(ui: &mut Ui, syn: &ComponentIr, preferred: &str, events: &mut Vec<PaletteEvent>) {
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
        job.wrap = egui::text::TextWrapping { max_width: (w - 24.0).max(10.0), max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };
        let g = ui.painter().layout_job(job);
        let h = (g.size().y + 8.0).max(24.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::CornerRadius::same(theme::R_MD), t.kind_soft(syn.kind));
        }
        let c = egui::pos2(rect.min.x + 9.0, rect.center().y);
        ui.painter().circle_stroke(c, 6.0, Stroke::new(1.5, if checked { t.accent } else { t.text_muted }));
        if checked {
            ui.painter().circle_filled(c, 3.5, t.accent);
        }
        ui.painter().galley(egui::pos2(rect.min.x + 22.0, rect.center().y - g.size().y / 2.0), g, t.text);
        if resp.on_hover_text(format!("{}\nCheck it: new links use this synapse.\nShort name: {}", blurb(syn), syn.name)).clicked() {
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
        RowRole::Synapse => synapse_row(ui, ir, preferred, events),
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
                row(ui, ir, true, false, &|| format!("Unfinished: {}", missing()), &mut help);
            } else if unsupported {
                row(ui, ir, true, false, &|| NEEDS_FULL_ENGINE.to_string(), &mut help);
            } else if let Some(resp) = row(ui, ir, false, true, &|| row_tip(ir), &mut help) {
                if !electrode && resp.hovered() && ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary)) {
                    events.push(PaletteEvent::CreateAtCenter(ir.id.clone()));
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

/// `search`: the search box text (kept by the app). `compact`: Research (no demo / examples buttons).
pub fn palette_ui(ui: &mut Ui, catalog: &Catalog, preferred_synapse: &str, locked: bool, ref_active: bool, search: &mut String, compact: bool) -> Vec<PaletteEvent> {
    let mut events = Vec::new();
    let t = theme::tokens(ui.ctx());
    ui.label(theme::b("Components").size(18.0));
    if locked {
        ui.label(theme::muted("Finish or leave the lesson to build your own network.", &t));
        return events;
    }
    ui.horizontal(|ui| {
        let w = ui.available_width() - if search.is_empty() { 0.0 } else { 26.0 };
        ui.add(egui::TextEdit::singleline(search).hint_text("Search components").desired_width(w.max(60.0)));
        if !search.is_empty() && widgets::icon_button_sized(ui, Icon::Close, "Clear the search", true, false, 22.0, 12.0).clicked() {
            search.clear();
        }
    });
    let q = search.trim().to_string();
    let unsupported = |id: &str| ref_active && !crate::problems::REF_SUPPORTED.contains(&id);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let mut shown = 0usize;
        for (group, rows) in palette_groups(catalog, ref_active) {
            let rows: Vec<&ComponentIr> = rows.into_iter().filter(|c| matches_search(c, &q)).collect();
            if rows.is_empty() {
                continue;
            }
            shown += rows.len();
            group_header(ui, group.heading, tone_color(group.tone, &t));
            if !group.subtitle.is_empty() {
                ui.label(theme::muted(group.subtitle, &t).size(12.0));
            }
            if group.collapsed {
                let open = if q.is_empty() { None } else { Some(true) };
                egui::CollapsingHeader::new(format!("Show {} components", rows.len()))
                    .id_salt(("palette_group", group.heading))
                    .default_open(false)
                    .open(open)
                    .show(ui, |ui| {
                        for ir in &rows {
                            palette_row(ui, ir, preferred_synapse, unsupported(&ir.id), &mut events);
                        }
                    });
            } else {
                for ir in &rows {
                    palette_row(ui, ir, preferred_synapse, unsupported(&ir.id), &mut events);
                }
            }
        }
        if shown == 0 {
            ui.add_space(theme::SP_M);
            ui.label(theme::muted(format!("Nothing matches \u{201c}{q}\u{201d}."), &t));
        }
        if compact {
            return;
        }
        ui.add_space(theme::SP_L);
        if widgets::button_wide(ui, widgets::Kind::Secondary, None, "Load demo network").clicked() {
            events.push(PaletteEvent::LoadDemo);
        }
        if widgets::button_wide(ui, widgets::Kind::Ghost, None, "Browse examples").clicked() {
            events.push(PaletteEvent::OpenGallery);
        }
    });
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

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
        assert_eq!(display_name("lif"), "Simple neuron (leaky integrate-and-fire)");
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
        assert_eq!(short_label("lif"), "Simple neuron");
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
        assert_eq!(syn[0].id, "bionet.exp_cond_stdp");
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

    /// The whole palette on a 4000 px tall window: every group heading, START HERE on top, the checking versions closed.
    #[test]
    fn palette_shows_the_new_groups() {
        let mut h = Headless::new();
        h.set_height(4000.0);
        h.frames(8);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        for want in ["START HERE", "Simple neuron (leaky integrate-and-fire)", "CURRENT INJECTION", "SYNAPSES", "LEARNING AND PLASTICITY", "WARM-UPS (NOT NEURONS)", "FOR CHECKING RESULTS", "Show 10 components"] {
            assert!(texts.iter().any(|t| t == want), "missing {want:?}: {texts:?}");
        }
        assert!(!texts.iter().any(|t| t == "Ion-channel neuron, exact published steps"), "the checking versions start closed");
        assert!(!texts.iter().any(|t| t == "OTHER"), "no OTHER group for the built-in library");
    }
}
```

Note: `theme::SP_XS` is used by the old `group_header` already, so it exists. If `cargo check` reports that `theme::overline` returns a type without `.color`, keep the old `group_header` body exactly as it was (it is copied unchanged above).

### 4.2 `crates/bionet-app/src/docs_panel.rs`: replace the whole file with this

```rust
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
        (s, "w") if s.starts_with("stim_") => "Amplitude",
        _ => return None,
    })
}

/// The cable components' per-segment (`seg{K}_...`) and per-injection (`inj{K}_...`) parameters.
fn cable_label(name: &str) -> Option<String> {
    let (seg, rest) = if let Some(r) = name.strip_prefix("seg") {
        (true, r)
    } else if let Some(r) = name.strip_prefix("inj") {
        (false, r)
    } else {
        return None;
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
        "a_plus" => "Strengthen step",
        "a_minus" => "Weaken step",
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
    if widgets::button_small(ui, BtnKind::Ghost, Some(Icon::ChevronLeft), "Docs", true).clicked() {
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
            ui.label(theme::b("Docs").size(18.0));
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
        let dock: Vec<&(String, egui::Rect)> = texts.iter().filter(|(_, r)| r.min.x >= canvas.max.x).collect();
        assert!(dock.iter().any(|(t, _)| t == "What it does"), "the Docs page is not shown");
        for (t, r) in dock {
            assert!(r.max.x <= h.screen.max.x - 2.0, "{t:?} runs past the right edge: {r:?}");
        }
    }
}
```

If `friendly_names_cover_builtins` reports a missing `(component, param)`, add an entry to `common_label` (or to
`special_label` when the name already exists with another meaning) whose label is the parameter's doc text up to the
first `:`, `,`, `;`, `(` or `.`, at most 40 characters, starting with a capital. Do the same for
`lesson_controls_have_labels`.

### 4.3 `crates/bionet-app/src/snap.rs`: replace the whole file with this

```rust
//! Type-checked snapping for link creation, and which synapse a new link gets.
use crate::catalog::Catalog;
use crate::geom::{port_pos_flipped, ViewTransform};
use crate::ids::PopId;
use crate::model::NetworkModel;
use bionet_core::ir::{Kind, Trigger};
use bionet_core::ports::{PortDir, PortType};
use egui::Pos2;

pub const SNAP_RADIUS_PX: f32 = 24.0;

/// The engines' pairing rule (engine-julia/src/build.jl, projection plan): the two built-in synapses drive only the
/// built-in leaky integrate-and-fire neuron, and every other synapse drives only the other neurons.
pub const NATIVE_SYNAPSES: [&str; 2] = ["bionet.exp_cond", "bionet.exp_cond_stdp"];
pub const NATIVE_NEURON: &str = "bionet.lif";

pub fn engine_pairs(synapse: &str, post_component: &str) -> bool {
    NATIVE_SYNAPSES.contains(&synapse) == (post_component == NATIVE_NEURON)
}

/// Plain words for what a dot carries (B7, B11).
pub fn port_type_words(ty: PortType) -> &'static str {
    match ty {
        PortType::Spikes => "spikes",
        PortType::Voltage => "voltage",
        PortType::Current => "current",
        PortType::Conductance => "channel opening (conductance)",
        PortType::Rate => "firing rate",
        PortType::Modulator => "modulator signal",
        PortType::Error => "error signal",
        PortType::Reward => "reward signal",
        PortType::Data => "data",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortRef {
    pub pop: PopId,
    pub port: String,
    pub dir: PortDir,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SnapTarget {
    Valid { to: PortRef, synapse: String },
    Invalid { to: PortRef, reason: String },
}

/// A synapse or learning rule that turns spikes into `dst` (one out port of that type, an `on pre` rule). Electrodes
/// are never link synapses: they are added by dropping them onto a group.
fn accepts(catalog: &Catalog, syn: &str, dst: PortType) -> bool {
    let Some(ir) = catalog.get(syn) else { return false };
    if !matches!(ir.kind, Kind::Synapse | Kind::Plasticity) || crate::palette::is_electrode(&ir.name) || !ir.events.iter().any(|e| e.trigger == Trigger::OnPre) {
        return false;
    }
    let outs: Vec<_> = ir.ports.iter().filter(|p| p.dir == PortDir::Out).collect();
    outs.len() == 1 && outs[0].ty == dst
}

/// The synapse of a new link from a `src` dot to a `dst` dot of a `post_component` group: the checked one if it fits,
/// else the first fitting synapse in palette order. Err = a message for the student.
pub fn choose_synapse(catalog: &Catalog, preferred: &str, src: PortType, dst: PortType, post_component: &str) -> Result<String, String> {
    if src != PortType::Spikes {
        return Err(format!("Can't connect: this output sends {}, but a link can only carry spikes. Start from an output dot that sends spikes.", port_type_words(src)));
    }
    let fits = |id: &str| accepts(catalog, id, dst) && engine_pairs(id, post_component);
    if fits(preferred) {
        return Ok(preferred.to_string());
    }
    if let Some(s) = crate::palette::link_synapse_order(catalog).into_iter().find(|s| fits(&s.id)) {
        return Ok(s.id.clone());
    }
    if catalog.all().iter().any(|s| accepts(catalog, &s.id, dst)) {
        Err("Can't connect: none of your synapses can drive this group through this dot. Try another input dot.".to_string())
    } else {
        Err(format!("Can't connect: this input takes {}, but a link carries spikes. Try another left-hand dot.", port_type_words(dst)))
    }
}

/// The toast when a new link got another synapse than the checked one (B11).
pub fn substitution_note(catalog: &Catalog, preferred: &str, chosen: &str) -> Option<String> {
    (preferred != chosen).then(|| {
        let name = catalog.get(chosen).map_or_else(|| chosen.to_string(), |c| crate::palette::display_name(&c.name));
        format!("Used {name}: the checked synapse does not fit this input.")
    })
}

fn port_type(catalog: &Catalog, model: &NetworkModel, r: &PortRef) -> Option<PortType> {
    let pop = model.pops.get(&r.pop)?;
    catalog.port(&pop.component, &r.port).map(|p| p.ty)
}

pub fn evaluate(catalog: &Catalog, model: &NetworkModel, preferred: &str, from: &PortRef, to: &PortRef) -> SnapTarget {
    let invalid = |reason: &str| SnapTarget::Invalid { to: to.clone(), reason: reason.to_string() };
    if from.dir != PortDir::Out || to.dir != PortDir::In {
        return invalid("Drag from an output dot to an input dot (outputs are on the right of a group, inputs on the left).");
    }
    let (Some(src), Some(dst)) = (port_type(catalog, model, from), port_type(catalog, model, to)) else {
        return invalid("That dot no longer exists. Try again.");
    };
    let post = model.pops.get(&to.pop).map(|p| p.component.as_str()).unwrap_or("");
    match choose_synapse(catalog, preferred, src, dst, post) {
        Ok(synapse) => SnapTarget::Valid { to: to.clone(), synapse },
        Err(reason) => SnapTarget::Invalid { to: to.clone(), reason },
    }
}

pub fn nearest_in_port(model: &NetworkModel, catalog: &Catalog, view: &ViewTransform, origin: Pos2, cursor: Pos2) -> Option<(PortRef, f32)> {
    let mut best: Option<(PortRef, f32)> = None;
    for pop in model.pops.values() {
        let body = crate::geom::body_rect(pop.pos, pop.size);
        let ports = catalog.ports(&pop.component, PortDir::In);
        for (k, decl) in ports.iter().enumerate() {
            let s = view.w2s(origin, port_pos_flipped(body, PortDir::In, k, ports.len(), pop.flipped));
            let d = (s - cursor).length();
            if d <= SNAP_RADIUS_PX && best.as_ref().is_none_or(|(_, bd)| d < *bd) {
                best = Some((PortRef { pop: pop.id, port: decl.name.clone(), dir: PortDir::In }, d));
            }
        }
    }
    best
}

#[allow(clippy::too_many_arguments)]
pub fn snap(
    model: &NetworkModel,
    catalog: &Catalog,
    view: &ViewTransform,
    origin: Pos2,
    preferred: &str,
    from: &PortRef,
    cursor: Pos2,
) -> Option<SnapTarget> {
    let (to, _) = nearest_in_port(model, catalog, view, origin, cursor)?;
    Some(evaluate(catalog, model, preferred, from, &to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::ir::{ComponentIr, Kind, PortDecl};
    use egui::pos2;

    #[test]
    fn lif_to_lif_valid() {
        let c = Catalog::builtin();
        assert_eq!(choose_synapse(&c, "bionet.exp_cond", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    #[test]
    fn preferred_fallback() {
        let c = Catalog::builtin();
        assert_eq!(choose_synapse(&c, "does.not.exist", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    #[test]
    fn invalid_reason() {
        let mut comps = crate::builtin::builtin_components();
        let mut v: ComponentIr = comps[0].clone();
        v.id = "test.vclamp".into();
        v.kind = Kind::Neuron;
        v.ports = vec![PortDecl { name: "v_cmd".into(), dir: PortDir::In, ty: PortType::Voltage }];
        comps.push(v);
        let c = Catalog::new(comps);
        assert_eq!(
            choose_synapse(&c, "bionet.exp_cond", PortType::Spikes, PortType::Voltage, "test.vclamp"),
            Err("Can't connect: this input takes voltage, but a link carries spikes. Try another left-hand dot.".to_string())
        );
    }

    #[test]
    fn nearest_port() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let view = ViewTransform::default();
        let origin = pos2(0.0, 0.0);
        let e_in = view.w2s(origin, m.port_world_pos(&c, PopId(2), "i_syn", PortDir::In).unwrap());
        let (r, d) = nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(10.0, 0.0)).unwrap();
        assert_eq!((r.pop, r.port.as_str()), (PopId(2), "i_syn"));
        assert!((d - 10.0).abs() < 1e-3);
        assert!(nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(-30.0, 0.0)).is_none());
    }

    #[test]
    fn flipped_in_port() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.pops.get_mut(&PopId(2)).unwrap().flipped = true;
        let view = ViewTransform::default();
        let origin = pos2(0.0, 0.0);
        let e_in = view.w2s(origin, m.port_world_pos(&c, PopId(2), "i_syn", PortDir::In).unwrap());
        let (r, d) = nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(5.0, 0.0)).unwrap();
        assert_eq!((r.pop, r.port.as_str()), (PopId(2), "i_syn"));
        assert!((d - 5.0).abs() < 1e-3);
    }

    #[test]
    fn snap_valid_from_poisson() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let from = PortRef { pop: PopId(1), port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: PopId(2), port: "i_syn".into(), dir: PortDir::In };
        match evaluate(&c, &m, "bionet.exp_cond", &from, &to) {
            SnapTarget::Valid { synapse, .. } => assert_eq!(synapse, "bionet.exp_cond"),
            other => panic!("{other:?}"),
        }
        match evaluate(&c, &m, "bionet.exp_cond", &to, &from) {
            SnapTarget::Invalid { reason, .. } => assert!(reason.starts_with("Drag from an output dot"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn non_spike_source() {
        let c = Catalog::builtin();
        assert_eq!(
            choose_synapse(&c, "bionet.exp_cond", PortType::Voltage, PortType::Current, "bionet.lif"),
            Err("Can't connect: this output sends voltage, but a link can only carry spikes. Start from an output dot that sends spikes.".to_string())
        );
    }

    #[test]
    fn skips_bad_synapses() {
        let base = crate::builtin::builtin_components();
        let exp = base[2].clone();
        let mut no_onpre = exp.clone();
        no_onpre.id = "test.no_onpre".into();
        no_onpre.events.clear();
        no_onpre.ports = vec![PortDecl { name: "i".into(), dir: PortDir::Out, ty: PortType::Current }];
        let mut two_out = exp.clone();
        two_out.id = "test.two_out".into();
        two_out.ports = vec![
            PortDecl { name: "a".into(), dir: PortDir::Out, ty: PortType::Current },
            PortDecl { name: "b".into(), dir: PortDir::Out, ty: PortType::Current },
        ];
        let c = Catalog::new(vec![base[0].clone(), base[1].clone(), no_onpre, two_out, exp]);
        assert_eq!(choose_synapse(&c, "test.no_onpre", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
        assert_eq!(choose_synapse(&c, "test.two_out", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    /// The engines refuse a built-in synapse on a generated neuron and a generated synapse on the built-in neuron.
    #[test]
    fn engine_pairing_rule() {
        let (c, _) = crate::library::load_catalog();
        let pick = |pref: &str, dst: PortType, post: &str| choose_synapse(&c, pref, PortType::Spikes, dst, post);
        assert_eq!(pick("bionet.exp_cond", PortType::Current, "bionet.izhikevich"), Ok("bionet.exp_curr".to_string()));
        assert_eq!(pick("bionet.exp_curr", PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
        assert_eq!(pick("book.alpha_cond", PortType::Conductance, "book.lif_cond"), Ok("book.alpha_cond".to_string()));
        assert_eq!(pick("book.stdp_mult_alpha", PortType::Conductance, "book.lif_cond"), Ok("book.stdp_mult_alpha".to_string()));
    }

    #[test]
    fn electrodes_never_chosen() {
        let (c, _) = crate::library::load_catalog();
        for n in crate::palette::ELECTRODES {
            let id = format!("book.{n}");
            assert!(c.get(&id).is_some(), "{id}");
            assert_eq!(choose_synapse(&c, &id, PortType::Spikes, PortType::Current, "bionet.lif_curr"), Ok("bionet.exp_curr".to_string()), "{id}");
        }
    }

    #[test]
    fn fallback_reports_substitute() {
        let (c, _) = crate::library::load_catalog();
        assert_eq!(substitution_note(&c, "bionet.exp_cond", "bionet.exp_curr").as_deref(), Some("Used Current synapse: the checked synapse does not fit this input."));
        assert_eq!(substitution_note(&c, "bionet.exp_cond", "bionet.exp_cond"), None);
    }

    #[test]
    fn port_words() {
        assert_eq!(port_type_words(PortType::Current), "current");
        assert_eq!(port_type_words(PortType::Conductance), "channel opening (conductance)");
    }
}
```

### 4.4 `crates/bionet-app/src/links.rs`

a) Line 2-6 imports: replace

```rust
use crate::ids::{PopId, ProjId};
use crate::model::{NetworkModel, Projection};
```
with
```rust
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::model::{NetworkModel, Projection};
```

b) Replace lines 20-36 (the doc comment and body of `link_geom_dirs`) with:

```rust
/// How far below the lower of the two groups a backward link's loop passes (world units).
pub const LOOP_CLEARANCE: f32 = 30.0;

/// s0 = +1 when the out port faces right (pre not flipped), -1 when flipped; s3 = +1 when the in port faces
/// left (post not flipped), -1 when flipped. Without body sizes; see `link_geom_routed`.
pub fn link_geom_dirs(p0: Pos2, s0: f32, p3: Pos2, s3: f32, self_loop: bool, fan_index: usize, fan_count: usize) -> LinkGeom {
    link_geom_routed(p0, s0, p3, s3, self_loop, fan_index, fan_count, p0.y.max(p3.y))
}

/// Like `link_geom_dirs`; `low_y` is the lower edge (largest y) of the two groups' bodies. A link that runs against
/// its out port's direction (backwards) loops below both groups instead of running back over the forward links
/// (B1): the lowest point of its curve is `LOOP_CLEARANCE` below `low_y`. Several backward links between the same
/// groups stack `FAN_SPACING` apart.
#[allow(clippy::too_many_arguments)]
pub fn link_geom_routed(p0: Pos2, s0: f32, p3: Pos2, s3: f32, self_loop: bool, fan_index: usize, fan_count: usize, low_y: f32) -> LinkGeom {
    let off = (fan_index as f32 - (fan_count as f32 - 1.0) / 2.0) * FAN_SPACING;
    if !self_loop && (p3.x - p0.x) * s0 < 0.0 {
        let dx = (p3.x - p0.x).abs();
        let y_low = low_y.max(p0.y).max(p3.y) + LOOP_CLEARANCE;
        // a cubic with both handles at height y is lowest at t = 1/2: (p0.y + p3.y)/8 + 3y/4
        let y = ((y_low - (p0.y + p3.y) / 8.0) * 4.0 / 3.0).max(p0.y.max(p3.y) + (0.35 * dx).clamp(90.0, 220.0)) + off;
        let h0 = (2.5 * (y_low - p0.y)).clamp(60.0, 300.0);
        let h3 = (2.5 * (y_low - p3.y)).clamp(60.0, 300.0);
        return LinkGeom { pts: [p0, pos2(p0.x + h0 * s0, y), pos2(p3.x - h3 * s3, y), p3] };
    }
    let (mut p1, mut p2) = if self_loop {
        (p0 + vec2(60.0 * s0, -80.0), p3 + vec2(-60.0 * s3, -80.0))
    } else {
        let d = ((p3.x - p0.x).abs() * 0.5).max(40.0);
        (p0 + vec2(d * s0, 0.0), p3 - vec2(d * s3, 0.0))
    };
    let delta = p3 - p0;
    let dir = if delta.length() < 1e-3 { vec2(1.0, 0.0) } else { delta.normalized() };
    let perp = vec2(-dir.y, dir.x);
    p1 += perp * off;
    p2 += perp * off;
    LinkGeom { pts: [p0, p1, p2, p3] }
}

/// What a link's Strength (its weight) means for synapse `syn` (B2): the synapse parameter that receives the weight
/// (`w`, or `w0` for learning rules), its unit and range. Built-in conductance synapses keep the weight as state:
/// nS from 0 to 100.
#[derive(Clone, Debug, PartialEq)]
pub struct Strength {
    pub param: Option<String>,
    pub unit: String,
    pub min: f64,
    pub max: f64,
}

pub fn strength(catalog: &Catalog, syn: &str) -> Strength {
    let ir = catalog.get(syn);
    let decl = ir.and_then(|c| c.params.iter().find(|p| p.name == "w").or_else(|| c.params.iter().find(|p| p.name == "w0")));
    if let Some(d) = decl {
        return Strength { param: Some(d.name.clone()), unit: d.unit_label.clone(), min: d.min.unwrap_or(-1.0e6), max: d.max.unwrap_or(1.0e6) };
    }
    let unit = ir.and_then(|c| c.states.iter().find(|s| s.name == "w")).map(|s| s.unit_label.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| "nS".to_string());
    Strength { param: None, unit, min: 0.0, max: 100.0 }
}
```

c) Replace the `link_readout` signature and its `lines` line (old lines 38-41):

```rust
/// Hover text of a link: strength, target voltage, travel time and how active the sender is.
pub fn link_readout(p: &Projection, model: &NetworkModel, history: &crate::recording::SimHistory) -> String {
    let nm = |id: PopId| model.pops.get(&id).map(|q| q.name.clone()).unwrap_or_else(|| id.engine_id());
    let mut lines = vec![format!("{} \u{2192} {}", nm(p.pre), nm(p.post)), format!("Strength (weight): {:.2} nS", p.weight)];
```
with
```rust
/// Hover text of a link: strength (in its synapse's unit), target voltage, travel time and how active the sender is.
pub fn link_readout(p: &Projection, model: &NetworkModel, catalog: &Catalog, history: &crate::recording::SimHistory) -> String {
    let nm = |id: PopId| model.pops.get(&id).map(|q| q.name.clone()).unwrap_or_else(|| id.engine_id());
    let unit = strength(catalog, &p.synapse).unit;
    let mut lines = vec![format!("{} \u{2192} {}", nm(p.pre), nm(p.post)), format!("Strength (weight): {:.2} {unit}", p.weight)];
```
(The rest of `link_readout` stays.)

d) Replace `is_inhibitory` (old lines 103-108) with:

```rust
/// Inhibition: an inhibitory synapse type (`_inh` in its id), a negative strength (current synapses), or a reversal
/// potential below the receiver's threshold (conductance synapses).
pub fn is_inhibitory(proj: &Projection, model: &NetworkModel) -> bool {
    if proj.synapse.contains("_inh") || proj.weight < 0.0 {
        return true;
    }
    let Some((_, e_rev)) = proj.params.iter().find(|(n, _)| n == "e_rev") else { return false };
    let v_th = model.param(proj.post, "v_th").unwrap_or(-50.0);
    *e_rev < v_th
}
```

e) Tests (inside `mod tests`):
- In `flipped_dirs`, replace the first block's `want` line
  `let want = [pos2(0.0, 0.0), pos2(-50.0, 0.0), pos2(50.0, 0.0), pos2(100.0, 0.0)];` with
  `let want = [pos2(0.0, 0.0), pos2(-75.0, 90.0), pos2(25.0, 90.0), pos2(100.0, 0.0)];` and add above it the comment
  `// a flipped sender facing away from its target: the link loops below (B1)`.
- Replace `readout_demo` body with:

```rust
    #[test]
    fn readout_demo() {
        let c = crate::catalog::Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let h = crate::recording::SimHistory::new(0.1);
        assert_eq!(
            link_readout(&m.projs[&ProjId(3)], &m, &c, &h),
            "Inhibitory (I) \u{2192} Excitatory (E)\nStrength (weight): 2.00 nS\nTarget voltage (e_rev): -80 mV, inhibitory\nTravel time (delay): 1.5 ms\nInhibitory (I) has not run yet"
        );
    }
```
- At the end of `inhibitory_by_e_rev` add:

```rust
        m.projs.get_mut(&ProjId(1)).unwrap().weight = -1.0;
        assert!(is_inhibitory(&m.projs[&ProjId(1)], &m), "a negative strength inhibits");
        let j = m.projs.get_mut(&ProjId(2)).unwrap();
        j.synapse = "book.alpha_cond_inh".into();
        j.params.clear();
        assert!(is_inhibitory(&m.projs[&ProjId(2)], &m), "an inhibitory synapse type");
```
- Add:

```rust
    fn sample_inside(pts: &[Pos2; 4], r: egui::Rect) -> bool {
        (1..48).map(|i| cubic_point(pts, i as f32 / 48.0)).any(|p| p.x > r.min.x && p.x < r.max.x && p.y > r.min.y && p.y < r.max.y)
    }

    /// B1: the demo's I -> E link (I's output dot at (358, 0), E's input dot at (-106, 0)) loops below both groups.
    #[test]
    fn backward_link_detours() {
        let e = egui::Rect::from_min_max(pos2(-106.0, -106.0), pos2(106.0, 106.0));
        let i = egui::Rect::from_min_max(pos2(242.0, -58.0), pos2(358.0, 58.0));
        let g = link_geom_routed(pos2(358.0, 0.0), 1.0, pos2(-106.0, 0.0), 1.0, false, 0, 1, 106.0);
        let want = [pos2(358.0, 0.0), pos2(658.0, 181.33333), pos2(-406.0, 181.33333), pos2(-106.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!((a.x - b.x).abs() < 1e-2 && (a.y - b.y).abs() < 1e-2, "{a:?} vs {b:?}");
        }
        assert!(!sample_inside(&g.pts, e) && !sample_inside(&g.pts, i), "the loop crosses a group");
        let low = (0..=48).map(|k| cubic_point(&g.pts, k as f32 / 48.0).y).fold(f32::MIN, f32::max);
        assert!(low >= 135.9, "{low}");
    }

    #[test]
    fn reciprocal_links_do_not_overlap() {
        let fwd = link_geom_routed(pos2(106.0, 0.0), 1.0, pos2(242.0, 0.0), 1.0, false, 0, 1, 106.0);
        let back = link_geom_routed(pos2(358.0, 0.0), 1.0, pos2(-106.0, 0.0), 1.0, false, 0, 1, 106.0);
        let f = flatten(&fwd.pts, LINK_SAMPLES);
        for k in 1..LINK_SAMPLES {
            let p = cubic_point(&back.pts, k as f32 / LINK_SAMPLES as f32);
            assert!(dist_point_polyline(p, &f) > 20.0, "sample {k} at {p:?} lies on the forward link");
        }
    }
```

### 4.5 `crates/bionet-app/src/hit.rs`

a) Line 5: replace `link_geom_dirs` by `link_geom_routed` in the `use crate::links::{...}` list.

b) In `link_geoms`, replace the line
`            out.insert(j.id, link_geom_dirs(a, s0, b, s3, j.pre == j.post, fi, fc));`
with
```rust
            let low = match (model.body(j.pre), model.body(j.post)) {
                (Some(x), Some(y)) => x.bottom().max(y.bottom()),
                _ => a.y.max(b.y),
            };
            out.insert(j.id, link_geom_routed(a, s0, b, s3, j.pre == j.post, fi, fc, low));
```

c) After `link_geoms` add:
```rust
/// World rect of every group and every link curve (backward links loop below the groups), for "fit" (B1).
pub fn content_bounds(model: &NetworkModel, catalog: &Catalog) -> Option<Rect> {
    let mut r = model.bounds()?;
    for g in link_geoms(model, catalog).values() {
        for p in flatten(&g.pts, LINK_SAMPLES) {
            r.extend_with(p);
        }
    }
    Some(r)
}
```

d) Test (in `mod tests`):
```rust
    #[test]
    fn fit_bounds_include_backward_loops() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let groups = m.bounds().unwrap();
        let all = content_bounds(&m, &c).unwrap();
        assert!((groups.max.y - 106.0).abs() < 1e-3, "{groups:?}");
        assert!(all.max.y >= 135.9, "{all:?}");
        assert!(all.contains_rect(groups));
    }
```

### 4.6 `crates/bionet-app/src/model.rs`

a) Line 7: `use bionet_core::ports::PortDir;` -> `use bionet_core::ports::{PortDir, PortType};`

b) Line 98: `name: format!("{} {}", ir.name, id.0),` -> `name: format!("{} {}", crate::palette::short_label(&ir.name), id.0),`

c) In `add_proj`, replace
```rust
        let params = catalog
            .get(synapse)
            .map(|ir| ir.params.iter().map(|p| (p.name.clone(), p.default)).collect())
            .unwrap_or_default();
```
with
```rust
        // the link's Strength starts at the synapse's own default weight (`w`, or `w0` for learning rules; B3)
        let (params, weight) = catalog
            .get(synapse)
            .map(|ir| {
                let params: Vec<(String, f64)> = ir.params.iter().map(|p| (p.name.clone(), p.default)).collect();
                let w = ir.params.iter().find(|p| p.name == "w").or_else(|| ir.params.iter().find(|p| p.name == "w0")).map_or(1.0, |p| p.default);
                (params, w)
            })
            .unwrap_or_else(|| (Vec::new(), 1.0));
```
and in the `Projection { ... }` literal below, replace `weight: 1.0,` with `weight,`.

d) Replace `set_proj_param` with:
```rust
    /// The link weight parameter (`w`, or `w0` for learning rules) is the link's Strength: setting it sets `weight`
    /// as well, because the engines take the weight from there (B2).
    pub fn set_proj_param(&mut self, proj: ProjId, name: &str, v: f64) {
        if let Some(j) = self.projs.get_mut(&proj) {
            if name == "w" || name == "w0" {
                j.weight = v;
            }
            if let Some(e) = j.params.iter_mut().find(|(n, _)| n == name) {
                e.1 = v;
            }
        }
    }
```

e) After `add_proj` add:
```rust
    /// Electrode drop (palette CURRENT INJECTION, B3): `electrode` (a `stim_*` component) dropped at `world` onto a
    /// neuron group. Adds a one-neuron silent source (a single spike at 1e7 ms, so it never fires) left of the group
    /// and an all-to-all link with the electrode; the link's Strength is the electrode's default current. Err = a
    /// message for the student; the model is unchanged then.
    pub fn drop_electrode(&mut self, catalog: &Catalog, electrode: &str, world: Pos2) -> Result<(PopId, ProjId), String> {
        const MISS: &str = "Drop the electrode onto a neuron group: it injects current into that group.";
        let target = self.z_order.iter().rev().copied().find(|id| self.body(*id).is_some_and(|b| b.contains(world))).ok_or_else(|| MISS.to_string())?;
        let pop = &self.pops[&target];
        let Some(ir) = catalog.get(&pop.component).filter(|c| c.kind == Kind::Neuron) else { return Err(MISS.to_string()) };
        if ir.id == crate::snap::NATIVE_NEURON {
            return Err("An electrode cannot drive the Simple neuron (leaky integrate-and-fire). Give that group a Steady push (input current) instead, or use \u{201c}Simple neuron for current synapses\u{201d}.".to_string());
        }
        let port = catalog
            .ports(&pop.component, PortDir::In)
            .into_iter()
            .find(|p| p.ty == PortType::Current)
            .map(|p| p.name.clone())
            .ok_or_else(|| format!("\u{201c}{}\u{201d} has no current input, so an electrode cannot drive it.", pop.name))?;
        let body = body_rect(pop.pos, pop.size);
        let pos = pos2(body.left() - 140.0, pop.pos.y);
        let src = self.add_pop(catalog, "bionet.single_spike", pos).ok_or_else(|| "The Single spike component is missing, so BioNet cannot add an electrode.".to_string())?;
        if let Some(p) = self.pops.get_mut(&src) {
            p.name = "Electrode source".to_string();
            p.size = 1;
        }
        self.set_param(src, "t_spike", 1.0e7);
        let from = PortRef { pop: src, port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: target, port, dir: PortDir::In };
        let j = self.add_proj(catalog, &from, &to, electrode);
        if let Some(p) = self.projs.get_mut(&j) {
            p.conn = Connectivity::AllToAll;
        }
        Ok((src, j))
    }
```

f) Line 282: `.ok_or_else(|| format!("population {}: component {} is not available", ps.id, ps.component))?;` ->
`.ok_or_else(|| format!("Group {}: the component {} is not available. Swap the group for another component.", ps.id, ps.component))?;`

g) Line 298: `return Err(format!("projection {}: unknown population {}", q.id, bad));` ->
`return Err(format!("Link {}: there is no group called {}", q.id, bad));`

h) Line 313: `return Err(format!("projection {}: no matching ports", q.id));` ->
`return Err(format!("Link {}: these two components cannot be connected", q.id));`

i) Line 338: `for (id, name, size) in [(input, "Input", 200), (e, "E", 1000), (i, "I", 250)] {` ->
`for (id, name, size) in [(input, "Random input", 200), (e, "Excitatory (E)", 1000), (i, "Inhibitory (I)", 250)] {`

j) Tests:
- `add_pop_defaults`: `assert_eq!(p.name, "lif 1");` -> `assert_eq!(p.name, "Simple neuron 1");`
- `from_spec_errors`: `"projection drive_to_cells: unknown population zzz"` -> `"Link drive_to_cells: there is no group called zzz"`; `"population drive: component nope is not available"` -> `"Group drive: the component nope is not available. Swap the group for another component."`
- Add:

```rust
    #[test]
    fn demo_names_say_what_they_are() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let names: Vec<&str> = m.pops.values().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Random input", "Excitatory (E)", "Inhibitory (I)"]);
    }

    fn lib() -> Catalog {
        crate::library::load_catalog().0
    }

    #[test]
    fn link_strength_defaults_and_param() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In };
        let j = m.add_proj(&c, &from, &to, "bionet.exp_curr");
        assert_eq!(m.projs[&j].weight, 100.0, "exp_curr's default w");
        m.set_proj_param(j, "w", -250.0);
        assert_eq!(m.projs[&j].weight, -250.0);
        assert_eq!(m.proj_param(j, "w"), Some(-250.0));
        let k = m.add_proj(&c, &from, &to, "bionet.exp_cond");
        assert_eq!(m.projs[&k].weight, 1.0, "built-in synapse without a w parameter");
    }

    #[test]
    fn drop_electrode_creates_source_and_link() {
        let c = lib();
        let mut m = NetworkModel::new();
        let target = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let (src, j) = m.drop_electrode(&c, "book.stim_step", pos2(0.0, 0.0)).unwrap();
        let s = &m.pops[&src];
        assert_eq!((s.component.as_str(), s.size, s.name.as_str()), ("bionet.single_spike", 1, "Electrode source"));
        assert_eq!(m.param(src, "t_spike"), Some(1.0e7));
        assert!(s.pos.x < m.body(target).unwrap().left());
        let p = &m.projs[&j];
        assert_eq!((p.pre, p.post, p.post_port.as_str(), p.synapse.as_str()), (src, target, "i_syn", "book.stim_step"));
        assert!(matches!(p.conn, Connectivity::AllToAll));
        assert_eq!(p.weight, 300.0);
    }

    #[test]
    fn drop_electrode_refusals() {
        let c = lib();
        let mut m = NetworkModel::new();
        m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let n = m.pops.len();
        let miss = m.drop_electrode(&c, "book.stim_step", pos2(900.0, 900.0)).unwrap_err();
        assert!(miss.starts_with("Drop the electrode onto a neuron group"), "{miss}");
        let lif = m.drop_electrode(&c, "book.stim_step", pos2(0.0, 0.0)).unwrap_err();
        assert!(lif.contains("Simple neuron for current synapses"), "{lif}");
        assert_eq!(m.pops.len(), n);
        assert!(m.projs.is_empty());
    }
```

### 4.7 `crates/bionet-app/src/inspector.rs`

a) Line 11: `use bionet_core::ir::{BinOp, Cond, Effect, EventRule, Expr, ParamDecl, Trigger};` ->
`use bionet_core::ir::{BinOp, Cond, ComponentIr, Effect, EventRule, Expr, ParamDecl, PortDecl, Trigger};`

b) After `display_scale` (old lines 77-84) add:

```rust
/// A random source's rate stored per ms (`rate` in "1/ms").
fn is_rate_per_ms(decl: &ParamDecl) -> bool {
    decl.name == "rate" && decl.unit_label == "1/ms"
}

/// Factor between the stored value and the value people see: like `display_scale`, and a rate stored per ms is
/// shown in Hz (B10: 0.01 per ms is 10 Hz). Izhikevich's `a`/`b` (also 1/ms) are not rates and stay as they are.
pub fn ui_scale(decl: &ParamDecl) -> f64 {
    if is_rate_per_ms(decl) {
        1000.0
    } else {
        display_scale(decl)
    }
}

/// The unit people see next to a parameter (see `ui_scale`).
pub fn ui_unit(decl: &ParamDecl) -> String {
    if is_rate_per_ms(decl) {
        "Hz".to_string()
    } else {
        decl.unit_label.clone()
    }
}

/// True when a component has both instant and restart-only parameters; only then do the chips carry information (B8).
pub fn has_mixed_liveness(params: &[ParamDecl]) -> bool {
    params.iter().any(|p| p.live) && params.iter().any(|p| !p.live)
}

const INSTANT_TIP: &str = "Takes effect immediately, even while the simulation runs.";
const RESTARTS_TIP: &str = "Changing this restarts the simulation from 0 ms.";

/// "1 neuron" / "100 neurons".
pub fn count_text(n: u32) -> String {
    if n == 1 {
        "1 neuron".to_string()
    } else {
        format!("{n} neurons")
    }
}

/// The line under a group's name: display name and size (B7, E C4).
pub fn pop_subtitle(ir: &ComponentIr, size: u32) -> String {
    format!("{} \u{b7} {}", crate::palette::display_name(&ir.name), count_text(size))
}

/// A port in plain words: "Input: current (i_syn)", "Output: spikes" (B7).
pub fn port_text(p: &PortDecl) -> String {
    let dir = if p.dir == PortDir::In { "Input" } else { "Output" };
    let words = crate::snap::port_type_words(p.ty);
    if p.name == words {
        format!("{dir}: {words}")
    } else {
        format!("{dir}: {words} ({})", p.name)
    }
}

/// The synapse parameters the link card lists: all but the one that is the link's Strength (B2).
pub fn link_grid_params<'a>(ir: &'a ComponentIr, s: &crate::links::Strength) -> Vec<&'a ParamDecl> {
    ir.params.iter().filter(|d| Some(d.name.as_str()) != s.param.as_deref()).collect()
}

/// What the Strength of a link of synapse `ir` does (B2).
pub fn strength_effect(ir: Option<&ComponentIr>, inh: bool, s: &crate::links::Strength) -> &'static str {
    let Some(ir) = ir else { return if inh { "inhibitory" } else { "excitatory" } };
    if crate::palette::is_electrode(&ir.name) {
        "the current it injects; negative pulls the voltage down"
    } else if ir.params.iter().any(|p| p.name == "e_rev") {
        if inh {
            "inhibitory (set by its reversal potential)"
        } else {
            "excitatory (set by its reversal potential)"
        }
    } else if ir.id.contains("_inh") {
        "always inhibits"
    } else if s.min < 0.0 {
        "positive excites, negative inhibits"
    } else {
        "excitatory"
    }
}
```

c) Line 247: `ui.label(format!("{} populations, {} projections selected", sel.pops().len(), sel.projs().len()));` ->
`ui.label(format!("{} groups, {} links selected", sel.pops().len(), sel.projs().len()));`

d) Lines 270-273: replace
```rust
                let sub = match ir {
                    Some(ir) => format!("{} \u{b7} {} neurons", ir.name, pop.size),
                    None => format!("unknown component {}", pop.component),
                };
```
with
```rust
                let sub = match ir {
                    Some(ir) => pop_subtitle(ir, pop.size),
                    None => format!("unknown component {}", pop.component),
                };
```

e) Line 289 (native tip): replace the string
`"Read this component's source (.bn file) in VS Code. It runs as the engine's own native code, so it cannot be copied as your own component."`
with
`"Read this component's description file (.bn) in VS Code. It is built into the full engine, so you cannot make your own copy."`

f) Line 308: replace
`        ui.label(theme::muted(format!("{} \u{b7} rung {}", ir.id, ir.rung), &t));`
with
`        ui.label(theme::muted(format!("How real: {}", ir.didactic.status), &t)).on_hover_text(format!("Id: {}", ir.id));`

g) Line 316: `ui.label("size");` -> `ui.label("Number of neurons");`

h) Replace the PARAMETERS grid of `pop_ui` (old lines 322-364, from `widgets::section_colored(ui, "PARAMETERS", t.kind_color(ir.kind));` through the closing `});` of the Grid) with:

```rust
    widgets::section_colored(ui, "PARAMETERS", t.kind_color(ir.kind));
    let mixed = has_mixed_liveness(&ir.params);
    egui::Grid::new(("params", pop.id.0)).num_columns(4).spacing([10.0, 6.0]).show(ui, |ui| {
        for decl in &ir.params {
            let scale = ui_scale(decl);
            let cur = cx.model.param(pop.id, &decl.name).unwrap_or(decl.default);
            ui.vertical(|ui| {
                ui.set_width(124.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(crate::docs_panel::param_label(&ir.id, decl)).on_hover_text(&decl.doc);
                ui.label(theme::mono(&decl.name).size(11.0).color(t.text_muted));
            });
            ui.push_id(("param", pop.id.0, &decl.name), |ui| {
                let mut v = cur * scale;
                let mut dv = egui::DragValue::new(&mut v).speed(drag_speed(decl) * scale).custom_formatter(|x, _| format_sig(x, 4));
                if let (Some(lo), Some(hi)) = (decl.min, decl.max) {
                    dv = dv.range(lo * scale..=hi * scale);
                }
                let lesson_ctl = cx.lock.and_then(|l| l.changeable.iter().find(|(p, _, n)| *p == pop.id && *n == decl.name));
                let enabled = !locked || lesson_ctl.is_some();
                let r = ui.add_enabled(enabled, dv).on_hover_text(&decl.doc).on_disabled_hover_text(LOCKED);
                if r.changed() {
                    match lesson_ctl {
                        Some((_, lp, n)) => edits.push(InspectorEdit::LessonControl(lp.clone(), n.clone(), v / scale)),
                        None => edits.push(InspectorEdit::Param(pop.id, decl.name.clone(), v / scale)),
                    }
                }
            });
            let unit = ui.label(theme::muted(ui_unit(decl), &t).size(12.0));
            if is_rate_per_ms(decl) {
                unit.on_hover_text("Hz = spikes per second");
            }
            ui.horizontal(|ui| {
                if lock_badge(cx, pop.id, &decl.name) {
                    widgets::chip(ui, None, "lesson", t.accent, t.accent_soft).on_hover_text("This lesson step lets you change it.");
                } else if mixed && decl.live {
                    widgets::chip(ui, None, "instant", t.success, t.success_soft).on_hover_text(INSTANT_TIP);
                } else if mixed {
                    widgets::chip(ui, None, "restarts", t.warning, t.warning_soft).on_hover_text(RESTARTS_TIP);
                }
                if widgets::icon_button_sized(ui, Icon::Help, "What is this parameter?", true, false, 22.0, 12.0).clicked() {
                    edits.push(InspectorEdit::Docs(crate::docs_panel::DocsTarget::Param { component: ir.id.clone(), param: decl.name.clone() }));
                }
            });
            ui.end_row();
        }
    });
```

i) Lines 369-370 (STATE): replace
```rust
                Some(v) => ui.label(theme::mono(format!("#{}: {} = {:.1} {}", f.index, state.name, v, state.unit_label))),
                None => ui.label(format!("#{}: no samples yet", f.index)),
```
with
```rust
                Some(v) => ui.label(theme::mono(format!("Neuron {} (counting from 0): {} = {:.1} {}", f.index, state.name, v, state.unit_label))),
                None => ui.label(format!("Neuron {} (counting from 0): no samples yet. Press Run or Step.", f.index)),
```

j) Lines 387-388 (PORTS): replace
```rust
            let dir = if p.dir == PortDir::In { "in" } else { "out" };
            ui.label(format!("{dir} {}: {:?}", p.name, p.ty));
```
with
```rust
            ui.label(port_text(p));
```

k) Replace the whole function `proj_ui_inner` (old lines 421-505) with:

```rust
fn proj_ui_inner(ui: &mut Ui, cx: &InspectorCtx, proj: &Projection, edits: &mut Vec<InspectorEdit>) {
    let t = theme::tokens(ui.ctx());
    let b = theme::bench(ui.ctx());
    let nm = |id: PopId| cx.model.pops.get(&id).map(|p| p.name.clone()).unwrap_or_else(|| id.engine_id());
    let inh = crate::links::is_inhibitory(proj, cx.model);
    let syn_ir = cx.catalog.get(&proj.synapse);
    let strength = crate::links::strength(cx.catalog, &proj.synapse);
    widgets::card_accent(ui, if inh { b.link_inh } else { b.link_exc }, |ui| {
        ui.label(theme::b(format!("{} \u{2192} {}", nm(proj.pre), nm(proj.post))).size(15.0));
        let syn = syn_ir.map(|c| crate::palette::display_name(&c.name)).unwrap_or_else(|| proj.synapse.clone());
        ui.label(theme::muted(format!("{syn} \u{b7} {}", if inh { "inhibitory" } else { "excitatory" }), &t));
    });
    ui.add_space(theme::SP_S);
    ui.horizontal(|ui| {
        let mut conn = proj.conn.clone();
        egui::ComboBox::from_id_salt(("conn", proj.id.0)).selected_text(conn_name(&conn)).show_ui(ui, |ui| {
            let opts = [Connectivity::AllToAll, Connectivity::FixedProb(0.1), Connectivity::OneToOne, Connectivity::FixedInDegree(10)];
            for o in opts {
                let same = std::mem::discriminant(&o) == std::mem::discriminant(&proj.conn);
                if ui.selectable_label(same, conn_name(&o)).clicked() && !same {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(o)));
                }
            }
        });
        match &mut conn {
            Connectivity::FixedProb(p) => {
                if ui.add(egui::DragValue::new(p).range(0.0..=1.0).speed(0.001)).changed() {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(conn.clone())));
                }
            }
            Connectivity::FixedInDegree(k) => {
                if ui.add(egui::DragValue::new(k).range(1..=10_000)).changed() {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(conn.clone())));
                }
            }
            _ => {}
        }
    });
    ui.horizontal(|ui| {
        ui.label("Strength").on_hover_text("How strongly each spike on this link acts on the receiving neuron (the link's weight).");
        let mut w = proj.weight;
        let speed = if strength.param.is_some() { ((strength.max - strength.min) / 2000.0).max(0.01) } else { 0.05 };
        let dv = egui::DragValue::new(&mut w).range(strength.min..=strength.max).speed(speed).custom_formatter(|x, _| format_sig(x, 4)).suffix(format!(" {}", strength.unit));
        if ui.add(dv).changed() {
            // a synapse with a weight parameter goes through it, so the range and unit are the synapse's own (B2)
            let edit = match &strength.param {
                Some(name) => ProjEdit::Param(name.clone(), w),
                None => ProjEdit::Weight(w),
            };
            edits.push(InspectorEdit::Proj(proj.id, edit));
        }
    });
    ui.label(theme::muted(strength_effect(syn_ir, inh, &strength), &t).size(12.0));
    ui.horizontal(|ui| {
        ui.label("Delay").on_hover_text("How long each spike takes to travel along the link.");
        let mut d = proj.delay_ms;
        if ui.add(egui::DragValue::new(&mut d).range(0.1..=100.0).speed(0.05).suffix(" ms")).changed() {
            edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Delay(d)));
        }
    });
    if let Some(ir) = syn_ir {
        let shown = link_grid_params(ir, &strength);
        let mixed = shown.iter().any(|d| d.live) && shown.iter().any(|d| !d.live);
        if !shown.is_empty() {
            widgets::section_colored(ui, "PARAMETERS", t.kind_synapse);
            egui::Grid::new(("proj_params", proj.id.0)).num_columns(4).spacing([10.0, 6.0]).show(ui, |ui| {
                for decl in shown {
                    let scale = ui_scale(decl);
                    let cur = cx.model.proj_param(proj.id, &decl.name).unwrap_or(decl.default);
                    ui.vertical(|ui| {
                        ui.set_width(124.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(crate::docs_panel::param_label(&ir.id, decl)).on_hover_text(&decl.doc);
                        ui.label(theme::mono(&decl.name).size(11.0).color(t.text_muted));
                    });
                    ui.push_id(("proj_param", proj.id.0, &decl.name), |ui| {
                        let mut v = cur * scale;
                        let mut dv = egui::DragValue::new(&mut v).speed(drag_speed(decl) * scale).custom_formatter(|x, _| format_sig(x, 4));
                        if let (Some(lo), Some(hi)) = (decl.min, decl.max) {
                            dv = dv.range(lo * scale..=hi * scale);
                        }
                        if ui.add(dv).on_hover_text(&decl.doc).changed() {
                            edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Param(decl.name.clone(), v / scale)));
                        }
                    });
                    ui.label(theme::muted(ui_unit(decl), &t).size(12.0));
                    if mixed && decl.live {
                        widgets::chip(ui, None, "instant", t.success, t.success_soft).on_hover_text(INSTANT_TIP);
                    } else if mixed {
                        widgets::chip(ui, None, "restarts", t.warning, t.warning_soft).on_hover_text(RESTARTS_TIP);
                    }
                    ui.end_row();
                }
            });
        }
        if ir.params.iter().any(|p| p.name == "e_rev") {
            ui.label(theme::muted("Inhibitory when the reversal potential (e_rev) is below the firing threshold (v_th), for example \u{2212}80 mV.", &t));
        }
    }
    ui.add_space(theme::SP_M);
    if widgets::button(ui, Kind::Danger, None, "Delete", true).clicked() {
        edits.push(InspectorEdit::DeleteSelection);
    }
}
```

l) Tests: add inside `mod tests`:

```rust
    fn lib() -> crate::catalog::Catalog {
        crate::library::load_catalog().0
    }

    #[test]
    fn poisson_rate_shown_in_hz() {
        let p = comp("bionet.poisson").params.into_iter().find(|p| p.name == "rate").unwrap();
        assert_eq!((ui_scale(&p), ui_unit(&p).as_str()), (1000.0, "Hz"));
        assert_eq!(format_sig(p.default * ui_scale(&p), 4), "10");
        let c = lib();
        let a = c.get("bionet.izhikevich").unwrap().params.iter().find(|p| p.name == "a").unwrap().clone();
        assert_eq!((ui_scale(&a), ui_unit(&a).as_str()), (1.0, "1/ms"));
    }

    #[test]
    fn weight_unit_follows_synapse() {
        let c = lib();
        let s = crate::links::strength(&c, "bionet.exp_cond");
        assert_eq!((s.param.as_deref(), s.unit.as_str(), s.min, s.max), (None, "nS", 0.0, 100.0));
        let s = crate::links::strength(&c, "bionet.exp_curr");
        assert_eq!((s.param.as_deref(), s.unit.as_str()), (Some("w"), "pA"));
        assert!(s.min <= -100.0);
        assert!(crate::links::strength(&c, "bionet.delta_curr").unit.starts_with("pA"));
        let s = crate::links::strength(&c, "book.stim_step");
        assert_eq!((s.unit.as_str(), s.min, s.max), ("pA", -10000.0, 10000.0));
        assert_eq!(crate::links::strength(&c, "book.stdp_mult_alpha").param.as_deref(), Some("w0"));
    }

    #[test]
    fn weight_param_hidden_from_link_grid() {
        let c = lib();
        let ir = c.get("bionet.exp_curr").unwrap();
        let s = crate::links::strength(&c, &ir.id);
        let names: Vec<&str> = link_grid_params(ir, &s).iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["tau_syn"]);
    }

    #[test]
    fn chips_only_when_mixed() {
        assert!(!has_mixed_liveness(&comp("bionet.lif").params));
        assert!(has_mixed_liveness(&lib().get("bionet.cable_hh").unwrap().params));
    }

    #[test]
    fn strength_effect_words() {
        let c = lib();
        let e = |id: &str, inh: bool| strength_effect(c.get(id), inh, &crate::links::strength(&c, id));
        assert_eq!(e("bionet.exp_cond", false), "excitatory (set by its reversal potential)");
        assert_eq!(e("bionet.exp_cond", true), "inhibitory (set by its reversal potential)");
        assert_eq!(e("bionet.exp_curr", false), "positive excites, negative inhibits");
        assert_eq!(e("bionet.exp_curr_inh", true), "always inhibits");
        assert_eq!(e("book.stim_step", false), "the current it injects; negative pulls the voltage down");
    }

    #[test]
    fn subtitle_uses_display_name() {
        assert_eq!(pop_subtitle(&comp("bionet.lif"), 100), "Simple neuron (leaky integrate-and-fire) \u{b7} 100 neurons");
        assert_eq!(count_text(1), "1 neuron");
    }

    #[test]
    fn port_words() {
        let lif = comp("bionet.lif");
        let txt: Vec<String> = lif.ports.iter().map(port_text).collect();
        assert!(txt.contains(&"Input: current (i_syn)".to_string()), "{txt:?}");
        assert!(txt.contains(&"Output: spikes".to_string()), "{txt:?}");
    }
```

### 4.8 `crates/bionet-app/src/canvas.rs`

a) Lines 98-101: replace
```rust
    if *st.pending_fit {
        *st.view = ViewTransform::fit(st.model.bounds(), size);
        *st.pending_fit = false;
    }
```
with
```rust
    if *st.pending_fit {
        // the groups and the loops of backward links (B1)
        *st.view = ViewTransform::fit(crate::hit::content_bounds(st.model, st.catalog), size);
        *st.pending_fit = false;
    }
```

b) Right after the `let mut outcome = { ... };` block (ends at old line 143, before `// DnD drop from the palette`) insert:
```rust
    // a link that got another synapse than the checked one says so (B11)
    for a in &actions {
        if let Action::CreateProjection { synapse, .. } = a {
            if let Some(note) = crate::snap::substitution_note(st.catalog, st.preferred_synapse, synapse) {
                outcome.toast = Some(note);
            }
        }
    }
```
(If `Action` is not in scope in canvas.rs, use `crate::interaction::Action::CreateProjection`.)

c) Replace the drop block body (old lines 147-155):
```rust
    if let Some(payload) = response.dnd_release_payload::<PaletteDrag>().filter(|_| !st.locked) {
        if let Some(pos) = ui.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())) {
            let (comp, world) = drop_to_create(&payload.component, pos, st.view, origin);
            if let Some(id) = st.model.add_pop(st.catalog, &comp, world) {
                st.selection.select_only(SelItem::Pop(id));
                outcome.structural_change = true;
            }
            dropped = Some((comp, pos));
        }
    }
```
with
```rust
    if let Some(payload) = response.dnd_release_payload::<PaletteDrag>().filter(|_| !st.locked) {
        if let Some(pos) = ui.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())) {
            let (comp, world) = drop_to_create(&payload.component, pos, st.view, origin);
            if st.catalog.get(&comp).is_some_and(|c| crate::palette::is_electrode(&c.name)) {
                // an electrode goes onto a neuron group (B3)
                match st.model.drop_electrode(st.catalog, &comp, world) {
                    Ok((_, j)) => {
                        st.selection.select_only(SelItem::Proj(j));
                        outcome.structural_change = true;
                    }
                    Err(msg) => outcome.toast = Some(msg),
                }
            } else if let Some(id) = st.model.add_pop(st.catalog, &comp, world) {
                st.selection.select_only(SelItem::Pop(id));
                outcome.structural_change = true;
            }
            dropped = Some((comp, pos));
        }
    }
```

d) Line 251 (link chip at the circles zoom): replace
`            let g = painter.layout_no_wrap(format!("{short} \u{b7} w {}", j.weight), FontId::proportional(11.0), b.card_sub);`
with
`            let g = painter.layout_no_wrap(format!("{short} \u{b7} {} {}", crate::inspector::format_sig(j.weight, 3), crate::links::strength(catalog, &j.synapse).unit), FontId::proportional(11.0), b.card_sub);`

e) Line 322: `let ng = painter.layout_no_wrap(format!("N={}", p.size), FontId::proportional(11.0), b.card_title);` ->
`let ng = painter.layout_no_wrap(crate::inspector::count_text(p.size), FontId::proportional(11.0), b.card_title);`

f) Line 337: `let tg = painter.layout_no_wrap(format!("{}  N={}", p.name, p.size), FontId::new(11.5, theme::bold()), b.card_title);` ->
`let tg = painter.layout_no_wrap(format!("{}  {}", p.name, crate::inspector::count_text(p.size)), FontId::new(11.5, theme::bold()), b.card_title);`

g) Line 462 (invalid-link chip): `let g = painter.layout_no_wrap(reason, FontId::proportional(12.0), b.snap_invalid);` ->
`let g = painter.layout(reason, FontId::proportional(12.0), b.snap_invalid, 260.0);`

h) Tooltip block (old lines 492-496): replace
```rust
        Hit::Link(j) => model.projs.get(j).map(|p| crate::links::link_readout(p, model, history)),
        Hit::Port(pr) => catalog
            .port(&model.pops.get(&pr.pop).map(|p| p.component.clone()).unwrap_or_default(), &pr.port)
            .map(|d| format!("{}: {:?}", d.name, d.ty)),
        Hit::Neuron(NeuronRef { index, .. }) if lod_for_zoom(zoom) == Lod::Circles => Some(format!("#{index}")),
```
with
```rust
        Hit::Link(j) => model.projs.get(j).map(|p| crate::links::link_readout(p, model, catalog, history)),
        Hit::Port(pr) => catalog
            .port(&model.pops.get(&pr.pop).map(|p| p.component.clone()).unwrap_or_default(), &pr.port)
            .map(crate::inspector::port_text),
        Hit::Neuron(NeuronRef { index, .. }) if lod_for_zoom(zoom) == Lod::Circles => Some(format!("Neuron {index}")),
```

### 4.9 `crates/bionet-app/src/problems.rs`

a) Replace the P003 `out.push(Problem { ... })` (old lines 177-188) with:
```rust
            let name = crate::palette::display_name(&ir.name);
            out.push(Problem {
                code: "P003",
                severity: Severity::Error,
                target: Target::Component(ir.id.clone()),
                title: format!("The time step is too big for \u{201c}{name}\u{201d}"),
                why: format!(
                    "BioNet moves time forward in small jumps, the time step, now {} ms. \u{201c}{}\u{201d} needs a time step of at most {} ms, or its results become wrong.",
                    dt, name, ir.max_dt_ms
                ),
                fix: Some((format!("Set the time step to {} ms", ir.max_dt_ms), Fix::SetDt(ir.max_dt_ms))),
                concept: Some("time_step"),
            });
```

b) Replace the P004 block (old lines 192-226, from `if !any_p003 {` to its closing `}`) with:
```rust
    if !any_p003 {
        let mut best: Option<(f64, String, String, Target, String)> = None;
        let mut consider = |param: &str, v: f64, owner: String, target: Target, comp: &str| {
            if v > 0.0 && param.starts_with("tau") && best.as_ref().is_none_or(|b| v < b.0) {
                best = Some((v, param.to_string(), owner, target, comp.to_string()));
            }
        };
        for p in m.pops.values() {
            for (n, v) in &p.params {
                consider(n, *v, p.name.clone(), Target::Pop(p.id), &p.component);
            }
        }
        for j in m.projs.values() {
            for (n, v) in &j.params {
                consider(n, *v, format!("{} \u{2192} {}", pop_name(j.pre), pop_name(j.post)), Target::Proj(j.id), &j.synapse);
            }
        }
        if let Some((tau, param, owner, target, comp)) = best {
            if dt > tau / 10.0 {
                let s = DT_CHOICES.iter().copied().filter(|c| *c <= tau / 10.0 + 1e-12).fold(0.01, f64::max);
                let friendly = lower_first(&crate::docs_panel::friendly_param(&comp, &param));
                out.push(Problem {
                    code: "P004",
                    severity: Severity::Warning,
                    target,
                    title: format!("The time step is big compared with the {friendly} ({param}) of \u{201c}{owner}\u{201d}"),
                    why: format!(
                        "The {friendly} ({param}) is {tau} ms and the time step is {dt} ms. When a time step is more than a tenth of a time constant, the simulation gets bumpy and less accurate."
                    ),
                    fix: Some((format!("Set the time step to {s} ms"), Fix::SetDt(s))),
                    concept: Some("time_step"),
                });
            }
        }
    }
```

c) Add above `pub fn check_network`:
```rust
/// "Synapse fade time" -> "synapse fade time"; a leading acronym ("AdEx ...") stays as it is.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.clone().next()) {
        (Some(_), Some(n)) if n.is_uppercase() => s.to_string(),
        (Some(f), _) => f.to_lowercase().collect::<String>() + c.as_str(),
        (None, _) => String::new(),
    }
}
```

d) Line 281 (P007 why): `"Here a weight is how many channels open (a conductance), so it cannot be below zero. To make a link inhibitory, keep the weight positive and set e_rev to -80 mV."` ->
`"Here a weight is how many channels open (a conductance), so it cannot be below zero. To make a link inhibitory, keep the weight positive and set its reversal potential (e_rev) to -80 mV."`

e) Line 295 (P008 why): `why: e.message.clone(),` ->
`why: format!("BioNet could not read it: {}. Fix that line in the .bn file and save it; BioNet reloads it.", e.message),`

f) Tests:
- `p003_dt`: replace the two title assertions with
```rust
        assert_eq!(p3[0].title, "The time step is too big for \u{201c}Standard synapse\u{201d}");
        assert_eq!(p3[1].title, "The time step is too big for \u{201c}Simple neuron (leaky integrate-and-fire)\u{201d}");
        assert_eq!(p3[0].fix.as_ref().unwrap().0, "Set the time step to 0.5 ms");
```
- `p004_tau`: replace the title assertion with
```rust
        assert_eq!(v[0].title, "The time step is big compared with the synapse fade time (tau_syn) of \u{201c}Random input \u{2192} Excitatory (E)\u{201d}");
```
- `p008_p009`: after the title assertion of `v[0]` add
  `assert_eq!(v[0].why, "BioNet could not read it: oops. Fix that line in the .bn file and save it; BioNet reloads it.");`
- Add:
```rust
    /// B2: a negative strength is fine on a current synapse, and still an error on a conductance synapse.
    #[test]
    fn p007_only_for_conductance_weights() {
        let c = crate::library::load_catalog().0;
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let from = crate::snap::PortRef { pop: a, port: "spikes".into(), dir: bionet_core::ports::PortDir::Out };
        let to = crate::snap::PortRef { pop: b, port: "i_syn".into(), dir: bionet_core::ports::PortDir::In };
        let j = m.add_proj(&c, &from, &to, "bionet.exp_curr");
        m.projs.get_mut(&j).unwrap().weight = -50.0;
        let h = hist(&m);
        assert!(!codes(&check_network(&cx(&m, &c, &h))).contains(&"P007"));
        m.projs.get_mut(&j).unwrap().synapse = "bionet.exp_cond".into();
        assert!(codes(&check_network(&cx(&m, &c, &h))).contains(&"P007"));
    }
```

### 4.10 `crates/bionet-app/src/plots.rs` (empty states and the raster title only)

a) Replace line 297 (`pub const VOLTAGE_EMPTY ...`) with:
```rust
pub const VOLTAGE_EMPTY: EmptyTexts = ("Zoom in until you see individual neurons, then click one to record its voltage.", "Click a neuron to see its voltage.", "Click a neuron.");
/// A neuron is recorded but has no samples yet (B18).
pub const VOLTAGE_FOCUSED: EmptyTexts = ("Recording the neuron you clicked. Press Run or Step to see its voltage.", "Press Run to see its voltage.", "Press Run.");
/// The simulation ran, and no neuron has spiked at all (B9).
pub const RASTER_NO_SPIKES: EmptyTexts = ("No spikes yet: no neuron has reached its firing threshold. Give it more input (a steady push or a stronger link).", "No spikes yet: not enough input.", "No spikes yet.");
/// Spikes happened, but none in the time window shown.
pub const RASTER_NO_SPIKES_HERE: EmptyTexts = ("No spikes in this time window. Double-click the plot to jump back to now.", "No spikes in this window.", "No spikes here.");

/// The raster's empty-state text: none while spikes are in view. `ran`: the clock has moved; `ever_spiked`: any
/// neuron spiked since the last build.
pub fn raster_empty(total_rows: u32, any_in_window: bool, ran: bool, ever_spiked: bool) -> Option<EmptyTexts> {
    if total_rows == 0 {
        Some(RASTER_EMPTY)
    } else if any_in_window {
        None
    } else if !ran {
        Some(RASTER_PRESS_RUN)
    } else if ever_spiked {
        Some(RASTER_NO_SPIKES_HERE)
    } else {
        Some(RASTER_NO_SPIKES)
    }
}

/// The voltage card's empty-state text: none while a trace has samples.
pub fn voltage_empty(has_samples: bool, focused: bool) -> Option<EmptyTexts> {
    if has_samples {
        None
    } else if focused {
        Some(VOLTAGE_FOCUSED)
    } else {
        Some(VOLTAGE_EMPTY)
    }
}
```

b) Line 466: `card_frame(&painter, raster_card, &b, "Raster");` -> `card_frame(&painter, raster_card, &b, "Raster: one dot per spike");`

c) Replace old lines 537-548 (from `if total_rows == 0 {` through the closing `}` of the `else if !any_spike` branch) with:
```rust
    let ran = cx.history.latest_step.is_some();
    let ever = ran && !any_spike && cx.history.last_spike.values().any(|v| v.iter().any(|s| *s != u64::MAX));
    match raster_empty(total_rows, any_spike, ran, ever) {
        Some(texts) if texts == RASTER_PRESS_RUN => {
            let g = rp.layout_no_wrap(RASTER_PRESS_RUN.0.to_string(), egui::FontId::proportional(13.0), b.card_sub);
            let total = g.size().x + 22.0;
            if total <= r_area.width() - 8.0 {
                let c = r_area.center();
                icons::paint(&rp, pos2(c.x - total / 2.0 + 7.0, c.y), 14.0, Icon::Play, b.card_sub);
                rp.galley(pos2(c.x - total / 2.0 + 22.0, c.y - g.size().y / 2.0), g, b.card_sub);
            } else {
                empty_note(&rp, raster_card, r_area, RASTER_PRESS_RUN, b.card_sub, b.plot_bg);
            }
        }
        Some(texts) => {
            empty_note(&rp, raster_card, r_area, texts, b.card_sub, b.plot_bg);
        }
        None => {}
    }
```
(Keep the code exactly as it was before line 537 and after the old branch.)

d) Replace old lines 608-614:
```rust
    if traces.is_empty() {
        let g = empty_note(&vp, volt_card, v_area, VOLTAGE_EMPTY, b.card_sub, b.plot_bg);
```
with
```rust
    if let Some(texts) = voltage_empty(traces.iter().any(|(_, p)| p.len() >= 2), cx.focus.is_some()) {
        let g = empty_note(&vp, volt_card, v_area, texts, b.card_sub, b.plot_bg);
```
(the icon lines and the closing `}` stay.)

e) Tests (in `mod tests`):
```rust
    #[test]
    fn raster_empty_text_after_run() {
        assert_eq!(raster_empty(0, false, false, false), Some(RASTER_EMPTY));
        assert_eq!(raster_empty(10, false, false, false), Some(RASTER_PRESS_RUN));
        assert_eq!(raster_empty(10, false, true, false), Some(RASTER_NO_SPIKES));
        assert_eq!(raster_empty(10, false, true, true), Some(RASTER_NO_SPIKES_HERE));
        assert_eq!(raster_empty(10, true, true, true), None);
        assert!(RASTER_NO_SPIKES.0.starts_with("No spikes yet") && RASTER_NO_SPIKES.1.starts_with("No spikes yet") && RASTER_NO_SPIKES.2.starts_with("No spikes yet"));
    }

    #[test]
    fn voltage_empty_text_when_focused() {
        assert_eq!(voltage_empty(false, true), Some(VOLTAGE_FOCUSED));
        assert_eq!(voltage_empty(false, false), Some(VOLTAGE_EMPTY));
        assert_eq!(voltage_empty(true, true), None);
    }
```
Do not change `RASTER_EMPTY`, `RASTER_PRESS_RUN`, `empty_text`, `empty_note` or the legend code: `polish_shots.rs` tests use them. The new `VOLTAGE_EMPTY.0` keeps a word of 10 letters ("individual"), which `polish_shots::plot_empty_texts_and_legend_labels` needs (it must not fit 208 px at 25 px per letter).

### 4.11 Pins in shared and foreign test files (edit exactly these lines, nothing else)

| file:line | old | new | why |
|---|---|---|---|
| `shot.rs:375` | `"experiment" => &["highest voltage is about -59.94 mV", "measured"],` | `"experiment" => &["highest voltage is about -59.94 mV", "measured", "No spikes yet"],` | B9 |
| `shot.rs:390` | `"inspector" => &["PARAMETERS", "live", "mV"],` | `"inspector" => &["PARAMETERS", "Leak time", "mV"],` | B8: no chips on an all-instant component |
| `shot.rs:395` | `"ws_lab" \| "ws_lab_1180" => &["File", "Components", "Inspector", "Search components", "Problems"],` | `"ws_lab" \| "ws_lab_1180" => &["File", "Components", "Inspector", "Search components", "Problems", "START HERE"],` | B5 |
| `polish_shots.rs:469` | `assert!(texts.iter().any(\|t\| t == "Leaky integrate-and-fire"), "{texts:?}");` | `assert!(texts.iter().any(\|t\| t == "Simple neuron (leaky integrate-and-fire)"), "{texts:?}");` | B6 |
| `research/tests.rs:124` (batch 3's file; a one-line pin of the demo name) | `let e = h.app.model.pops.values().find(\|p\| p.name == "E").map(\|p\| p.id).unwrap();` | `let e = h.app.model.pops.values().find(\|p\| p.name == "Excitatory (E)").map(\|p\| p.id).unwrap();` | B12 |

(In the table `\|` stands for `|`.) If the `experiment` shot does not show "No spikes yet" (check
`experiment.png`), remove that one addition again and report it; do not change the experiment.

Other pins checked and unaffected: `shot.rs:388` `canvas_close` expects `"E"` (still a substring of
"Excitatory (E)"); `shot.rs:372` `empty` expects `"No problems found"` (sidedock text, unchanged);
`interaction.rs:462` uses its own literal; `polish_shots.rs:192,247-252` use the plots consts (semantics kept);
`polish_shots.rs:416` `group_names_are_never_cut` (the tag text still starts with the group name).

## 5. Ordered steps

Common commands (use them where a step says "check" or "test <filters>"):

- **check**: `cd /mnt/c/code/BioNet && dn1-build check` (this also syncs the source to dn1; always run it before tests).
- **test FILTERS**:
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
CARGO_TARGET_DIR=$HOME/code/targets/BioNet-test cargo nextest run -p bionet-app FILTERS --no-fail-fast 2>&1 | tail -60
EOF
```
  Replace `FILTERS` by the space-separated filters given in the step (nextest runs every test whose name contains
  one of them).

Fix compile errors in bulk from one `check` run. Summarise failures; do not paste whole logs.

**Step 1: palette data, model, snap (4.1, 4.3, 4.6).** Write `palette.rs` (4.1), `snap.rs` (4.3) and all of 4.6.
These compile together (`model.rs` uses `palette::short_label` and `snap::NATIVE_NEURON`; `snap.rs` uses
`palette::link_synapse_order`). Verify: check; test `palette:: snap:: model::`. Expected: all pass. Known to fail
until later steps, ignore them now: `links::tests::readout_demo`, `problems::tests::p004_tau`,
`problems::tests::p003_dt`.

**Step 2: labels and docs (4.2, 4.7 b only).** Add the helpers of 4.7 b to `inspector.rs` first (docs_panel imports
`ui_scale`, `ui_unit`), then write `docs_panel.rs` (4.2). Verify: check; test `docs_panel:: inspector::`. If
`friendly_names_cover_builtins` or `lesson_controls_have_labels` names a parameter without a label, add it as the
note under 4.2 says and re-test.

**Step 3: links, hit, canvas (4.4, 4.5, 4.8).** Verify: check; test `links:: hit:: snap:: apply:: interaction::`.

**Step 4: inspector UI, problems, plots (4.7 a, c-l; 4.9; 4.10).** Verify: check; test
`inspector:: problems:: plots:: palette:: docs_panel::`.

**Step 5: pins (4.11).** Edit the five lines. Verify: check; test `shot:: polish_shots:: research::tests::protocol_playback`.

**Step 6: full suite and clippy (once, together).**
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
(CARGO_TARGET_DIR=$HOME/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > $TMPDIR/b1-clippy.txt 2>&1; echo "clippy exit $?" >> $TMPDIR/b1-clippy.txt) &
(CARGO_TARGET_DIR=$HOME/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast > $TMPDIR/b1-test.txt 2>&1; echo "test exit $?" >> $TMPDIR/b1-test.txt) &
wait
grep -E "^(warning|error)" $TMPDIR/b1-clippy.txt | grep -E "palette|docs_panel|inspector|problems|links|snap|model|hit|canvas|plots" | head -40; tail -2 $TMPDIR/b1-clippy.txt
grep -E "^\s+(FAIL|SIGSEGV|TIMEOUT)" $TMPDIR/b1-test.txt | head -40; grep -E "Summary|test exit" $TMPDIR/b1-test.txt
EOF
```
Fix every clippy warning in the files you edited (only those). For every failing test: if it pins a string or
behaviour this plan changed, it should be in this plan; if it is not, report it with the failing assertion and fix it
only if the fix is in a file you own. A failure unrelated to this batch is reported as pre-existing, not fixed.

**Step 7: shots.** Render and copy back, then look at every PNG (Read tool on the image):
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
unset DISPLAY WAYLAND_DISPLAY
cd ~/code/BioNet
rm -rf .scratch/screenshots/ux-batch1 && mkdir -p .scratch/screenshots/ux-batch1
CARGO_TARGET_DIR=$HOME/code/targets/BioNet-test cargo build -p bionet-app --bin bionet-app 2>&1 | tail -2
for s in ws_lab ws_lab_1180 canvas_close inspector docs tidy problems plots high_contrast empty experiment lesson_picker; do
  $HOME/code/targets/BioNet-test/debug/bionet-app --headless --shot $s --theme dark --out-dir .scratch/screenshots/ux-batch1 || echo "FAILED $s"
done
ls .scratch/screenshots/ux-batch1
EOF
mkdir -p /mnt/c/code/BioNet/.scratch/screenshots/ux-batch1 && scp -q 'dn1:code/BioNet/.scratch/screenshots/ux-batch1/*.png' /mnt/c/code/BioNet/.scratch/screenshots/ux-batch1/
```

## 6. Tests summary (new and changed)

- 6.1 `palette.rs`: changed `friendly_names_for_every_library_component`; new `names_and_blurbs_are_student_words`,
  `short_labels_for_groups`, `start_here_first`, `every_component_has_a_group`, `electrodes_not_in_synapse_radios`,
  `learning_rows_are_radios_with_help`, `practice_engine_sorts_runnable_first`, `unknown_components_go_to_their_kind`,
  `link_fallback_order`, headless `palette_shows_the_new_groups`; unchanged `hidden_rows_keep_layout`,
  `search_filters_components`, `drop_world_pos`.
- 6.2 `docs_panel.rs`: extended `friendly_names_cover_builtins` (now every library parameter, table label, no
  "Setting", at most 44 characters); new `lesson_controls_have_labels`, `labels_for_known_cases`, headless
  `docs_text_stays_inside_the_window`.
- 6.3 `snap.rs`: changed `lif_to_lif_valid`, `preferred_fallback`, `invalid_reason`, `non_spike_source`,
  `skips_bad_synapses`, `snap_valid_from_poisson`; new `engine_pairing_rule`, `electrodes_never_chosen`,
  `fallback_reports_substitute`, `port_words`.
- 6.4 `links.rs`: changed `flipped_dirs`, `readout_demo`, `inhibitory_by_e_rev`; new `backward_link_detours`,
  `reciprocal_links_do_not_overlap`.
- 6.5 `hit.rs`: new `fit_bounds_include_backward_loops`; `link_hit` unchanged (forward link).
- 6.6 `model.rs`: changed `add_pop_defaults`, `from_spec_errors`; new `demo_names_say_what_they_are`,
  `link_strength_defaults_and_param`, `drop_electrode_creates_source_and_link`, `drop_electrode_refusals`;
  `to_spec_demo` unchanged (sizes, ids, weights >= 0).
- 6.7 `inspector.rs`: new `poisson_rate_shown_in_hz`, `weight_unit_follows_synapse`,
  `weight_param_hidden_from_link_grid`, `chips_only_when_mixed`, `strength_effect_words`, `subtitle_uses_display_name`,
  `port_words`.
- 6.9 `problems.rs`: changed `p003_dt`, `p004_tau`, `p008_p009`; new `p007_only_for_conductance_weights`.
- 6.10 `plots.rs`: new `raster_empty_text_after_run`, `voltage_empty_text_when_focused`.

## 7. Definition of done

1. `dn1-build check` is clean; the full `bionet-app` suite passes except failures shown to be pre-existing; clippy
   reports nothing new in the edited files.
2. `grep -n '"Setting"' crates/bionet-app/src/docs_panel.rs` finds only the test's `assert_ne!`.
3. `grep -in 'book' crates/bionet-app/src/palette.rs` finds no student-facing string (ids such as `hh_book` as keys
   are fine).
4. Every shot of step 7 rendered without "FAILED", and you looked at each:
   - **ws_lab** and **ws_lab_1180**: the palette starts with START HERE (Simple neuron, Random spike source, Standard
     synapse with its radio dot filled, Izhikevich neuron, Current step), long names wrap to two lines and are not
     cut mid-word; the canvas shows "Random input", "Excitatory (E)", "Inhibitory (I)"; the pink I -> E link loops
     below both groups and no line runs off to the right edge; the green E -> I link is a short straight line; the
     card headers say "1000 neurons" (or only the name on narrow cards); the inspector (E selected) shows
     "Simple neuron (leaky integrate-and-fire) · 1000 neurons", "How real: ...", no live/rebuild chips, PORTS lines
     "Input: current (i_syn)" and "Output: spikes".
   - **canvas_close**: zoomed E; the inspector STATE says "Neuron 0 (counting from 0): ..."; the voltage card says
     "Recording the neuron you clicked..." (or shows a trace).
   - **inspector**: parameter labels and units; no "Setting"; no chips.
   - **docs**: title "Simple neuron (leaky integrate-and-fire)", "How real: ...", the Parameters list two lines per
     parameter, no text cut at the right edge, the Id footer at the bottom.
   - **tidy**: after Tidy the backward link still loops below, not through a group; the view fits the loop.
   - **problems**: the delay problem card ("faster than one time step", "Set the delay to 0.1 ms") unchanged.
   - **plots**: raster title "Raster: one dot per spike", dots and the voltage trace visible.
   - **high_contrast** (text 140%): palette rows wrap and do not overlap; canvas names readable.
   - **empty**: START HERE visible; raster "Add a group of neurons..."; voltage "Zoom in until you see individual
     neurons..." fully visible.
   - **experiment**: the raster says "No spikes yet..." after the sub-threshold run.
   - **lesson_picker** (practice engine): in every palette group the runnable rows come first; greyed rows say
     "Needs the full engine..." on hover (not visible in a still; only check the order).
5. Final report: what changed, any deviation from this plan and why, the test summary line, the shot directory
   `/mnt/c/code/BioNet/.scratch/screenshots/ux-batch1/`.

## 8. Handed to other batches (not done here)

| Finding | Batch | What |
|---|---|---|
| B3 guide sentence | 3 | `docs/guide/student-guide.md:313`: the Components groups are now START HERE, NEURONS: SIMPLE, NEURONS: DETAILED, DENDRITES AND AXONS, INPUTS, CURRENT INJECTION, SYNAPSES, LEARNING AND PLASTICITY, WARM-UPS (NOT NEURONS), FOR CHECKING RESULTS; electrodes are dropped onto a neuron group (not the Simple neuron). Use the display names of table 3.1. |
| B12 guide alt text | 3 | `student-guide.md:325`: demo groups are now "Random input", "Excitatory (E)", "Inhibitory (I)". |
| B12 colour legend line | 3 | Optional: in the plots header add "links: green excites, pink inhibits" if there is room (polish legend tests). |
| B18 plot readouts | 3 | `plots.rs` `raster_readout`/`voltage_readout` "E #7" -> "E, neuron 7" (test `plots.rs:1142`). |
| B8 Build tooltip, dirty chip; B17 transport tooltips | 2 | `transport.rs:216` (Build tooltip), `:234,246-253,280-285`, dirty chip "Changed: Run restarts from 0 ms". The Inspector chips now say "instant"/"restarts" and show only for mixed components. |
| B15 Problems empty state | 2 | `sidedock.rs:180` text from review B15. |
| B16 badge toast | 4 (text), 2 (toast position) | `crates/bionet-game-data/src/copy.rs:14`, `game/badges.json:458`, `testdata/badges.json:495`; toast position in `app.rs`. |
| B19 toasts | 2 | `filemenu.rs:272,281,292`, `hostclient.rs:8`. |
| B20 "Browse 90 examples" | 2 (onboarding.rs), 3 (guide count) | link style; guide `student-guide.md:45`. |
| B1 "Fit everything" key | 2 | `app.rs:552` uses `self.model.bounds()`; switch to `crate::hit::content_bounds(&self.model, &self.catalog)` so F includes backward loops. |
| Undo labels | 2 | `app.rs:612` and `app.rs:1256` record "Add {raw name}"; use `crate::palette::display_name(&c.name)`. |
| B2 weight clamp | 2 (optional) | `app.rs:683` still clamps `ProjEdit::Weight` to 0..100; the inspector now sends that edit only for built-in conductance synapses (nS 0..100), and sends `ProjEdit::Param("w"/"w0")` (clamped by the synapse's own range) for every other synapse, so no change is required. |
| B10 Hz in lessons | 4 | `lesson/panel.rs:140,356,389,624` use `display_scale`/`decl.unit_label`; switch to `crate::inspector::ui_scale`/`ui_unit` so the random source's rate reads "10 Hz" there too. `friendly_param` now returns `String` (the four calls compile unchanged). |
| C3 part 3 | 4 | `t06_01_myelin#demyelinate` instruction must name the slider by its new label: **"Segment 8: capacitance factor (myelin)"** (not "Myelin on internode 4"). |
| C11 | 4 | The LIF labels were kept on purpose ("Voltage after a spike", "Rest time after a spike", "Steady push (input current)", "Membrane size (capacitance)", "Leak time", "Firing threshold"), so C11's hint texts match the sliders. |
| E G30/G31 names in course prose | 4 | Use table 3.1 names, e.g. NMDA -> **Coincidence-detecting synapse (NMDA)**, hh -> **Ion-channel neuron (Hodgkin-Huxley)**. |
| E D2, D4, D16 (component summaries naming other components) | 5 | The display names they cite changed: izh2007_cond = "Izhikevich neuron, excitatory and inhibitory inputs", stdp_mult_alpha = "Spike-timing learning rule", lif_norm_exact = "Unit-free simple neuron, exact steps". |
| E E1 ("set from the projection weight") | 5 | The UI calls the link weight **Strength**; suggest "(set by the link's Strength)". |
| E C11 (`editor.rs:343`), B22 (`editor.rs:157`), B24 | 2 | editor.rs is not owned here. |
| E G10, G15, G17, G18 rest (`transport.rs`, `sidedock.rs`, `onboarding.rs`, `filemenu.rs`, `concepts.rs`, `lesson/run.rs`, `widgets.rs`), G13 (`concepts.rs`), G16 (`tutorial/map.rs`) | 2 / 4 | not owned here. |
| E section 3 (glossary hover in palette and inspector) | later | a feature, not a table row; not planned in any batch here. |
| Demo names elsewhere | 3 | guide screenshots and any text that says "E (N=1000)". |

## 9. Risks and uncertainties

1. **Parallel planners.** Batches 3-5 were planned against the old display names and labels. Section 8 lists the
   names they must use; if their plans quote "Leaky integrate-and-fire", "Exponential conductance synapse", "Current
   step" or "Setting", their executors should use table 3.1 and section 3.3 instead.
2. **Engine pairing rule** (S1) is taken from `engine-julia/src/build.jl:265-289` and matches every example
   network (exp_cond only into bionet.lif; generated synapses only into other neurons). The mock engine accepts
   anything, so headless tests do not exercise it. A user who draws a link into a generated neuron while
   "Standard synapse" is checked now gets "Current synapse" plus a toast, where before the full engine refused the
   build.
3. **`set_proj_param` writes `weight` for `w`/`w0`.** The engines already ignore a `w` parameter on a projection
   ("ProjSpec.weight wins"), so this only makes the two agree. Lessons use `weight` as their control name, not `w`.
4. **`is_inhibitory` now also counts `_inh` synapses and negative weights.** It feeds link colours, the
   "inhibitory group" colour (`colors.rs:76`), Problems P002 and the game snapshot (`game/snapshot.rs:97`). Existing
   lessons and examples with exp_cond are unaffected (non-negative weights, no `_inh`).
5. **Text wrapping in the palette.** Rows now size to a two-line galley. `hidden_rows_keep_layout` covers the
   measured-height logic; look at ws_lab and high_contrast to confirm nothing overlaps.
6. **Shot expectation "No spikes yet" in `experiment`** depends on the lesson keeping the run's history; if it does
   not, remove that one string (4.11).
7. **Docs layout test** assumes the dock is the rightmost region; if a side tab strip to its right contains text,
   restrict the filter to rects whose `min.x` is between `canvas.max.x` and `screen.max.x - 60`.
8. **Electrode drop creates a visible group** and records an undo step even when the drop is refused (the app
   records "Add ..." for every drop; app.rs is not owned here).
9. **Lesson panel units.** Until batch 4 switches `lesson/panel.rs` to `ui_scale`/`ui_unit`, a lesson slider for the
   random source still shows "0.01 1/ms" while the inspector shows "10 Hz".
10. **Card headers** with "1000 neurons" are wider than "N=1000", so narrow cards drop the count more often
    (`HeaderLayout::NameOnly`); names are never cut.

## Executor notes

- Order: `inspector.rs` 4.7 b (helpers) was added together with step 1-2, but `links::Strength` (4.4 b) is referenced by those helpers, so `links.rs`, `hit.rs` and `canvas.rs` (step 3) were written before the first `dn1-build check` instead of after it. All three whole-file replacements (`palette.rs`, `docs_panel.rs`, `snap.rs`) were extracted verbatim from the plan's code blocks.
- `docs_panel::layout_tests::docs_text_stays_inside_the_window` (risk 7): the transport clock readout "t = 0.0 ms" sits at the right edge of the window above the canvas and was caught by the plan's filter. Filter changed to `r.min.x >= canvas.max.x && r.min.y >= canvas.min.y` (dock text only, below the title bar). No other change to the test.
- The `experiment` shot pin "No spikes yet" (4.11) passed in `shot::` tests, so it was kept.
- Unplanned pins (files outside the plan's list, one line each): the demo group names changed (4.6 i), and the saved document ids are slugs of the names, so three tests failed in the full suite: `docio::tests::ids_stable` (`"e"` -> `"excitatory_e"`), `export::tests::spikes_csv_header_and_rows` (`"input"` -> `"random_input"`), `export::tests::host::run_input_validates_and_runs_with_mock_cli` (`["input","e","i"]` -> `["random_input","excitatory_e","inhibitory_i"]`). Only the expected strings were edited. Side effect to know: a newly saved demo network gets the new ids; old saves keep their stored ids.
- Clippy: one new warning in `docs_panel.rs:95` (`cable_label`, "may be rewritten with the `?` operator"), from the plan's code; fixed below.
- Visual fixes after looking at the shots (within scope): (1) the "name tag above the card" for narrow cards (`canvas.rs`, `HeaderLayout::Above`) showed "name  1000 neurons" and overlapped/clipped at 1180 px width (`ws_lab_1180`); the tag now shows the name only (the count stays in the Inspector). (2) Palette names that need more than two lines at the 210 px palette width end in an ellipsis ("Simple neuron (leaky ..."); the row tooltips (`palette::row_tip` and the synapse radio tooltip) now start with the full display name.
