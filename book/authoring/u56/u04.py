"""Unit 4 — Conductance Models of Spiking Neurons (book ch. 4, pp. 119-143)."""
import sys, os
sys.path.insert(0, os.path.dirname(__file__))
from common import *
from pins import P
import svgs

U = "u04_conductance_models"
HH = "bionet.hh"
DT = 0.025
TR = lambda pop, st="v", title=None: ({"kind": "trace", "traces": [{"pop": pop, "state": st}]} | ({"title": title} if title else {}))
REF_HH = "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544."
REF_DA = "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5."
REF_HILLE = "Hille B (2001) Ion Channels of Excitable Membranes, 3rd ed. Sinauer."
REF_JW = "Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology. MIT Press."
REF_STER = "Sterratt D, Graham B, Gillies A, Willshaw D (2011) Principles of Computational Modelling in Neuroscience. Cambridge University Press."
WUI = "L-tutorial-ui"


def ch4(pages):
    return MAIDA + f" Chapter 4, pp. {pages}."


# ---------------------------------------------------------------- t04_01
def t04_01():
    slug = "t04_01_patch_model"
    net = {"dt_ms": DT, "seed": 1, "pops": [pop("patch", HH, [("i_e", 0)])], "projs": []}
    rec = {"duration_ms": 50.0, "probes": [probe("patch", "v")]}
    steps = [
        narrative("idealized_vs_conductance", "Two styles of model",
                  "The integrate-and-fire neuron of Unit 2 fakes the spike with a rule. When the voltage reaches a threshold, the program resets it.\n\n"
                  "A conductance model works differently. It builds the spike from ion channels that open and close. Every part has a biological meaning."),
        narrative("compartment", "A small patch",
                  "Here we model one small patch of membrane. We assume the voltage is the same everywhere inside it. Such a patch is called an isopotential compartment.\n\n"
                  "Chapters 5 and 6 connect many patches into cables and whole cells."),
        prediction("predict_rest", "Left alone",
                   "The patch starts at -65 mV with no input at all. What will its voltage do over 50 ms?",
                   choice(["Stay at about -65 mV", "Drift slowly up to 0 mV", "Fire spikes on its own"], 0),
                   "It stays put. At -65 mV the inward and outward currents cancel, so nothing changes. This balance point is the resting potential.",
                   observe=[q("v_max", "patch", 0, 50)]),
        checkpoint("rest", "Stable rest",
                   [c(q("v_max", "patch", 0, 50), approx(P["t04_01.rest_vmax"], 0.05)),
                    c(q("spike_count", "patch", 0, 50), approx(0, 0))],
                   "The patch should stay within 0.05 mV of -65 mV and never spike. Reload the lesson to restore i_e = 0.",
                   "The voltage never moves more than a hundredth of a millivolt. Rest is a stable balance, not a held value."),
        narrative("no_threshold", "Where is the threshold?",
                  "Open the docs panel for bionet.hh. You will find no threshold parameter that triggers a spike.\n\n"
                  "There is a value called v_detect. BioNet only uses it to count a spike when the voltage rises through 0 mV. It draws the raster, nothing more. "
                  "v_rearm then waits for the voltage to fall again, so one spike is counted once."),
        reflection("tradeoff", "Why not always use HH?",
                   "If the Hodgkin-Huxley model is more realistic, why did we spend Unit 2 on integrate-and-fire neurons?",
                   "Integrate-and-fire is far cheaper and easier to analyse. Hodgkin-Huxley explains the mechanism, but it costs a few hundred times more computation per neuron and has many more parameters."),
    ]
    L = lesson(slug, "From circuits to a patch of membrane",
               "Meet the conductance model: a patch of membrane whose voltage comes from ion channels, not from a threshold rule. You will see that the Hodgkin-Huxley patch rests stably at -65 mV.",
               misc("A model neuron needs a threshold rule to spike.",
                    "The integrate-and-fire neuron of Unit 2 spikes only because a rule says 'reset at threshold', so it is natural to think every model needs one.",
                    "In a conductance model there is no threshold rule. The spike emerges from voltage-gated channels; BioNet's v_detect only counts spikes for the raster. Honest caveat: an effective threshold region still exists, but it is a consequence of the dynamics, not a parameter.",
                    "predict_rest and rest show that the patch rests without any rule holding it; no_threshold points to the component docs, where no threshold parameter exists."),
               ["Explain what an isopotential compartment is.",
                "Contrast an integrate-and-fire neuron (threshold rule) with a conductance model (spike from channels).",
                "See that the Hodgkin-Huxley patch rests stably at -65 mV."],
               [HH], [ch4("119-120"), REF_HH], net, rec, steps,
               ["A compartment is an isopotential patch of membrane.",
                "Conductance models spike without a threshold rule.",
                "The Hodgkin-Huxley patch rests stably at -65 mV."],
               [quiz("Isopotential means...", ["The voltage is the same throughout the patch", "There is no voltage across the membrane", "The voltage never changes"], 0,
                     "Iso means equal: one voltage for the whole patch, though it can change in time."),
                quiz("In the Hodgkin-Huxley model, the spike comes from...", ["A threshold-and-reset rule", "Voltage-gated sodium and potassium channels"], 1,
                     "There is no reset rule. The channels open and close with voltage and shape the spike.")],
               {"items": ["4.5"], "pages": [119, 120]},
               instruments=[TR("patch", "v", "Membrane potential")])
    E = extras(slug, "R0j", ["t02_09_units_limits"], ["4.1", "4.2"], [119, 120],
               steps={"idealized_vs_conductance": {"reader_anchor": "two-styles"},
                      "compartment": {"reader_anchor": "compartment"},
                      "predict_rest": {"reader_anchor": "rest"}, "rest": {"reader_anchor": "rest"},
                      "no_threshold": {"reader_anchor": "no-threshold"}, "tradeoff": {"reader_anchor": "tradeoff"}})
    R = """
# From circuits to a patch of membrane

## Two styles of model {#two-styles}
In Unit 2 you met the integrate-and-fire neuron. It charges like a capacitor. When its voltage hits a threshold, the program draws a spike and resets it. The spike is a rule, written by hand.

Chapter 4 starts a different family: **conductance models**. Here every variable and every parameter stands for something physical. There are currents carried by ions, channels that let them pass, and batteries made by concentration differences. The spike is not written by hand. It comes out of the equations.

The classic member of the family is the Hodgkin-Huxley model of the squid giant axon. It earned its authors the 1963 Nobel Prize, and almost every later biophysical neuron model is built on it.

## A small patch of membrane {#compartment}
Real neurons branch like trees. Modellers cut them into small pieces called **compartments**. Each compartment is a patch of membrane, small enough that its voltage is the same everywhere inside it.

:::quote page=120 words=7
such models are sometimes called isopotential neurons.
:::

In this unit we study one such patch. BioNet's `bionet.hh` is a patch of 0.01 mm², so its capacitance is 100 pF. Units 5 and 6 connect many patches with resistors to make cables and whole cells.

## Left alone, it rests {#rest}
Start the patch at −65 mV with no input. Nothing happens: the voltage stays put. At this voltage the currents through the different channels cancel exactly. That balance is the **resting potential**. In Lesson t04_02 you will see where it comes from.

## Where is the threshold? {#no-threshold}
Look at the docs of `bionet.hh`. You will not find a threshold that triggers a spike. The parameter `v_detect` only tells BioNet when to put a dot in the raster: when the voltage rises through 0 mV. `v_rearm` waits for the voltage to fall below −30 mV, so that one action potential gives one dot.

## Why not always use Hodgkin-Huxley? {#tradeoff}
Detail has a price. A Hodgkin-Huxley patch needs four coupled equations and small time steps. An integrate-and-fire neuron needs one equation and a rule. The book puts conductance models between the two extremes: the idealized models of Chapter 2 and, later, reduced dynamical models (Unit 7).

:::book pages=119-120
Read along: Maida, *Brain Simulation*, §4.1–4.2, pp. 119–120.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t04_02
def t04_02():
    slug = "t04_02_resting_nernst"
    N = "book.nernst"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("p_77", HH, [("i_e", 0), ("e_k", -77)]), pop("p_90", HH, [("i_e", 0), ("e_k", -90)]),
        pop("p_60", HH, [("i_e", 0), ("e_k", -60)]),
        pop("na", N, [("temp", 293), ("z", 1), ("c_out", 440), ("c_in", 50)]),
        pop("k", N, [("temp", 293), ("z", 1), ("c_out", 20), ("c_in", 400)])], "projs": []}
    rec = {"duration_ms": 300.0, "probes": [probe("p_77", "v"), probe("p_90", "v"), probe("p_60", "v"),
                                            probe("na", "e_ion"), probe("k", "e_ion")]}
    steps = [
        narrative("diffusion_drift", "Two forces",
                  "Picture salt water on both sides of a wall, with more salt on the left. The wall lets only sodium through.\n\n"
                  "Sodium drifts right, down its gradient. Each ion carries a positive charge, so charge builds up on the right. That charge pulls sodium back. "
                  "When the two pulls balance, the flow stops and a steady voltage remains."),
        narrative("nernst", "The Nernst equation",
                  "The balancing voltage is E = (RT/zF) ln(c_out/c_in). R is the gas constant, T the temperature in kelvin, z the charge of the ion and F Faraday's constant.\n\n"
                  "Only the ratio of the two concentrations matters, and only through its logarithm. At 20 °C, RT/F is about 25.4 mV."),
        prediction("predict_ek", "Potassium's battery",
                   "Potassium is 400 mM inside the squid axon and 20 mM outside. At 20 °C, RT/F is about 25.4 mV. What is E_K in mV?",
                   numeric(-76, 2, "mV"),
                   "25.4 × ln(20/400) = 25.4 × (-3.0) = -76 mV. It is negative because potassium is crowded inside. "
                   "The book's sentence says -80 mV, but its own calculation gives -75.9 mV."),
        prediction("predict_ena", "Sodium's battery",
                   "Sodium is 50 mM inside and 440 mM outside. What is E_Na in mV?",
                   numeric(55, 2, "mV"),
                   "25.4 × ln(440/50) = 25.4 × 2.17 = 55 mV. It is positive because sodium is crowded outside."),
        checkpoint("nernst_component", "Nernst in a component",
                   [c(q("v_max", "na", 0, 300, state="e_ion"), approx(P["t04_02.e_na"], 0.05)),
                    c(q("v_max", "k", 0, 300, state="e_ion"), approx(P["t04_02.e_k"], 0.05))],
                   "The two Nernst populations should read about +55.2 mV and -76.0 mV. Reload the lesson to restore the concentrations.",
                   "book.nernst evaluates the same formula: +55.2 mV for sodium and -76.0 mV for potassium. The two batteries are 131 mV apart."),
        prediction("predict_rest_shift", "Change E_K",
                   "At rest the patch is mostly permeable to potassium. If E_K moves from -77 to -90 mV, where does the resting voltage go?",
                   choice(["Down by a few mV", "Down by the full 13 mV", "It does not change"], 0),
                   "It moves only part of the way. Sodium and leak channels also pull on the voltage.",
                   observe=[q("v_max", "p_90", 200, 300)]),
        checkpoint("rest_vs_ek", "Rest follows E_K, partly",
                   [c(q("v_max", "p_77", 200, 300), approx(P["t04_02.rest_77"], 0.05)),
                    c(q("v_max", "p_90", 200, 300), approx(P["t04_02.rest_90"], 0.05)),
                    c(q("spike_count", "p_60", 0, 300), between(*P["t04_02.p60_band"]))],
                   "Check that the three patches still have e_k = -77, -90 and -60 mV. Reload the lesson to restore them.",
                   "Rest moved by about 2.9 mV, not 13. And raising E_K to -60 mV makes the patch fire on its own, about 21 times in 300 ms. "
                   "Too much potassium in the blood depolarises cells in the same way."),
        narrative("pump", "The pump's job",
                  "The sodium-potassium pump uses energy to keep the concentrations different. It pushes sodium out and potassium in.\n\n"
                  "About half of a neuron's energy goes into this work. Without the pump, the batteries would slowly run down. The pump keeps the batteries charged; the channels set the voltage."),
        reflection("log_ratio", "Why a logarithm?",
                   "What happens to E if the concentrations are equal on both sides?",
                   "ln(1) = 0, so E = 0 mV. With no concentration difference there is no battery."),
    ]
    L = lesson(slug, "Why there is a resting potential: the Nernst equation",
               "Find where the membrane's batteries come from. Diffusion and electric drift balance at the Nernst potential; you will compute E_K and E_Na and watch the resting voltage follow E_K, partly.",
               misc("The resting potential exists because the cell pumps charge out all the time.",
                    "Textbooks mention the sodium-potassium pump right next to the resting potential, and the pump does move charge.",
                    "Rest comes from a membrane that is mostly permeable to potassium, whose concentration gradient sets E_K. Pumps maintain the gradients over minutes; they do not directly set the voltage (book p. 125). Honest caveat: the pump is slightly electrogenic and adds a few mV in many cells.",
                    "predict_ek and nernst_component compute the battery from concentrations alone; predict_rest_shift and rest_vs_ek show the voltage moving with E_K while the pump is not in the model at all."),
               ["Explain how diffusion and drift balance at an equilibrium potential.",
                "Compute a Nernst potential from two concentrations.",
                "Explain why rest lies close to E_K but not on it.",
                "See the resting voltage move when E_K changes."],
               [HH, N], [ch4("120-125, 143"), REF_JW, REF_HILLE, REF_STER], net, rec, steps,
               ["Diffusion and drift balance at the equilibrium (Nernst) potential.",
                "E = (RT/zF) ln(c_out/c_in): E_Na about +55 mV, E_K about -76 mV.",
                "Rest lies near E_K because potassium channels dominate at rest.",
                "Pumps maintain the gradients; they do not set the voltage directly."],
               [quiz("Doubling both concentrations changes E by...", ["A lot", "Nothing"], 1,
                     "Only the ratio matters. Doubling both leaves the ratio, and so E, unchanged."),
                quiz("Rest is close to E_K because at rest...", ["Potassium permeability dominates", "Sodium permeability dominates"], 0,
                     "Most open channels at rest pass potassium, so the voltage sits near its battery.")],
               {"items": ["4.1", "4.2"], "figures": ["4.1", "4.2"], "pages": [121, 122, 123, 124]},
               instruments=[{"kind": "trace", "title": "Rest with three E_K values", "traces": [{"pop": "p_77", "state": "v"}, {"pop": "p_90", "state": "v"}, {"pop": "p_60", "state": "v"}]}])
    E = extras(slug, "R0j", ["t04_01_patch_model"], ["4.3", "4.3.1", "4.3.2", "4.7.2"], [120, 125],
               figures=["4.1", "4.2"], tables=["4.1"], equations=["4.1-4.5"],
               steps={"diffusion_drift": {"reader_anchor": "two-forces", "widget": "w_diffusion", "requires": [WUI]},
                      "nernst": {"reader_anchor": "nernst", "widget": "w_nernst", "requires": [WUI]},
                      "predict_ek": {"reader_anchor": "batteries"}, "predict_ena": {"reader_anchor": "batteries"},
                      "nernst_component": {"reader_anchor": "batteries"},
                      "predict_rest_shift": {"reader_anchor": "rest-follows"}, "rest_vs_ek": {"reader_anchor": "rest-follows"},
                      "pump": {"reader_anchor": "pump"}, "log_ratio": {"reader_anchor": "nernst"}},
               note="The widget steps keep their text; the widgets appear with L-tutorial-ui (T-D5).")
    WG = {"w_nernst": {"kind": "explorer", "title": "Nernst potential",
                       "caption": "Slide the concentrations and the temperature. Only the ratio of the concentrations matters.",
                       "vars": [{"name": "T", "label": "Temperature", "unit": "K", "min": 273, "max": 320, "step": 1, "value": 293},
                                {"name": "z", "label": "Valence", "unit": "", "min": -2, "max": 2, "step": 1, "value": 1},
                                {"name": "c_out", "label": "Outside", "unit": "mM", "min": 1, "max": 600, "step": 1, "value": 20, "bind": {"pop": "k", "name": "c_out"}},
                                {"name": "c_in", "label": "Inside", "unit": "mM", "min": 1, "max": 600, "step": 1, "value": 400, "bind": {"pop": "k", "name": "c_in"}}],
                       "outputs": [{"name": "E", "label": "Nernst potential E", "unit": "mV", "expr": "abs(z) < 0.5 ? 0 : 8.31*T/(96000*z)*1000*ln(c_out/c_in)", "digits": 1}],
                       "plot": {"type": "line", "x": {"var": "c_out", "from": 1, "to": 600, "n": 300},
                                "series": [{"label": "E", "unit": "mV", "expr": "abs(z) < 0.5 ? 0 : 8.31*T/(96000*z)*1000*ln(c_out/c_in)"}]},
                       "questions": [{"id": "ek", "prompt": "Set 20 mM outside and 400 mM inside. What is E in mV?", "answer": {"value": -76, "tol": 1, "unit": "mV"}}]},
          "w_diffusion": {"kind": "diagram", "title": "Diffusion and drift",
                          "caption": "Sodium crosses the membrane until the charge it carries pulls it back.",
                          "svg": "assets/diffusion.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 4.2 (p. 122)",
                          "hotspots": [{"svg_id": "membrane", "label": "A membrane that passes sodium only"},
                                       {"svg_id": "na_left", "label": "Sodium ions (crowded on the left)"},
                                       {"svg_id": "cl_left", "label": "Chloride ions cannot cross"},
                                       {"svg_id": "charge_layer", "label": "Charge piles up along the membrane", "glossary": "reversal potential"}],
                          "animation": {"duration_s": 6, "scrub": True, "keyframes": [
                              {"t_s": 0, "hide": ["charge_layer", "na_right"], "caption": "Start: both sides are neutral."},
                              {"t_s": 3, "show": ["na_right"], "caption": "Sodium diffuses to the right."},
                              {"t_s": 6, "show": ["charge_layer"], "caption": "Charge builds up and the flows balance."}]}}}
    SV = {"diffusion": svgs.DIFFUSION}
    R = """
# Why there is a resting potential: the Nernst equation

## Two forces {#two-forces}
Take a bath of salt water split by a membrane. Put more salt on the left. Now make the membrane pass sodium ions only.

{{widget w_diffusion}}

At first more sodium crosses left to right, simply because there is more of it on the left. This is **diffusion**: movement down a concentration gradient. But each sodium ion carries a positive charge. The right side becomes positive, the left negative, and the charges gather along the membrane. That voltage pulls sodium back to the left. This is **drift**: movement driven by an electric field.

Eventually the two flows match. Ions still cross, but equally in both directions. The voltage that remains is the **equilibrium potential** of sodium, also called its reversal potential. In a circuit it is drawn as a battery.

{{figure 4.2}}

## The Nernst equation {#nernst}
Walther Nernst wrote the balance as a formula:

$$ E_{ion} = \\frac{RT}{zF} \\ln\\frac{[ion]_{out}}{[ion]_{in}} $$ {eq=4.2}

*R* is the gas constant (8.31 J/(mol K)), *T* the absolute temperature, *z* the ion's charge (+1 for sodium and potassium) and *F* Faraday's constant (about 96 000 C/mol). At 20 °C (293 K), *RT/F* is about 25.4 mV. Only the **ratio** of concentrations matters, and only through its logarithm. Equal concentrations give ln 1 = 0, so no battery at all (eq 4.5).

{{widget w_nernst}}

## The squid's two batteries {#batteries}
Table 4.1 of the book lists the squid axon's concentrations:

- Sodium (Na⁺): 50 mM inside, 440 mM outside, E = +55.2 mV at 20 °C.
- Potassium (K⁺): 400 mM inside, 20 mM outside, E = −75.9 mV at 20 °C.

:::erratum page=124
The sentence before eq 4.4 says the potassium potential is "−80 millivolts", but the book's own calculation in eq 4.4 gives −75.9 mV. BioNet's `book.nernst` (with the book's constants) gives −76.0 mV. Trust the calculation.
:::

:::erratum page=123
Footnote 7 says a valence of ±1 corresponds to 6.2 × 10⁻¹⁹ coulombs. The charge of one ion with valence ±1 is 1.6 × 10⁻¹⁹ C (6.2 × 10¹⁸ such charges make one coulomb).
:::

## Rest follows E_K, partly {#rest-follows}
At rest the membrane passes mostly potassium. So the resting potential (−65 mV) sits much closer to E_K than to E_Na. But not on it: a few sodium and leak channels pull the other way. It is a tug-of-war, and potassium is winning.

Change E_K in the model and watch. From −77 to −90 mV, rest moves by only about 3 mV. From −77 up to −60 mV, the patch even starts to fire by itself. Doctors know this effect: too much potassium in the blood depolarises heart and nerve cells.

## The pump's job {#pump}
Why do the concentration differences not run down? The **sodium-potassium pump** spends energy to push sodium out and potassium in. The book notes that roughly half of a neuron's energy goes to this job. The pump keeps the batteries charged; the channels decide the voltage.

The appendix of the chapter (§4.7.2, p. 143) recalls the background: moles, Avogadro's number, Faraday's constant and the gas constant.

:::further
- Sterratt D, Graham B, Gillies A, Willshaw D (2011) Principles of Computational Modelling in Neuroscience.
- Hille B (2001) Ion Channels of Excitable Membranes.
- Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology.
:::

:::book pages=120-124
Read along: Maida, *Brain Simulation*, §4.3–4.3.2, pp. 120–124, and appendix §4.7.2, p. 143.
:::
"""
    write_lesson(U, slug, L, E, R, WG, SV)


# ---------------------------------------------------------------- t04_03
def t04_03():
    slug = "t04_03_ap_story"
    SS, STIM = "bionet.single_spike", "book.stim_step"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("p200", HH, [("i_e", 200)]), pop("p230", HH, [("i_e", 230)]), pop("p700", HH, [("i_e", 700)]),
        pop("patch", HH, [("i_e", 0)]), pop("electrode", SS, [("t_spike", 1e7)])],
        "projs": [{"id": "pulse", "pre": "electrode", "post": "patch", "synapse": STIM, "conn": "OneToOne", "weight": 10000.0,
                   "delay_ms": DT, "params": [["t_on", 0.5], ["t_off", 0.6]]}]}
    rec = {"duration_ms": 100.0, "probes": [probe("p200", "v"), probe("p230", "v"), probe("p700", "v"), probe("p700", "m"),
                                            probe("p700", "h"), probe("p700", "n"), probe("patch", "v")]}
    gates = {"kind": "trace", "title": "Gates during the first spike", "traces": [{"pop": "p700", "state": s} for s in ("m", "h", "n")]}
    steps = [
        narrative("terms", "Words for directions",
                  "Depolarise means move the voltage up, toward zero. Hyperpolarise means move it down, more negative.\n\n"
                  "A current that depolarises the cell is called inward. A current that hyperpolarises it is called outward."),
        prediction("predict_steps", "Three pushes",
                   "Three patches get a constant 200, 230 and 700 pA. How many spikes does each fire in 100 ms?",
                   choice(["0, 1 and several", "1, 2 and 3", "0, 0 and 1"], 0),
                   "200 pA only charges the membrane. 230 pA fires one spike. 700 pA fires a steady train.",
                   observe=[q("spike_count", "p200", 0, 100), q("spike_count", "p230", 0, 100), q("spike_count", "p700", 0, 100)]),
        checkpoint("threshold_like", "Below and above",
                   [c(q("spike_count", "p200", 0, 100), approx(0, 0)),
                    c(q("v_max", "p200", 30, 100), approx(P["t04_03.p200_vmax"], 0.05)),
                    c(q("spike_count", "p230", 0, 100), approx(1, 0)),
                    c(q("first_spike_time", "p230", 0, 100), approx(P["t04_03.p230_first"], 0.3)),
                    c(q("spike_count", "p700", 0, 100), approx(P["t04_03.p700_count"], 0))],
                   "The three patches need i_e = 200, 230 and 700 pA. Reload the lesson to restore them.",
                   "Below threshold the membrane charges like an RC circuit and settles near -63.4 mV. Just above, one full spike appears, here at about 7.3 ms. A stronger input gives a train."),
        narrative("feedback", "Positive feedback",
                  "Sodium channels open when the voltage rises. Sodium rushes in and raises the voltage further. That opens even more sodium channels.\n\n"
                  "This runaway loop is the upstroke of the action potential. It carries the voltage toward E_Na, about +50 mV."),
        prediction("predict_gate_order", "Who moves first?",
                   "Watch the gates m (sodium opening), h (sodium closing) and n (potassium opening) during the first spike. Which one moves first?",
                   choice(["n", "m", "h"], 1),
                   "m jumps first, within a fraction of a millisecond. Then h shuts the sodium channels and n slowly opens potassium channels.",
                   instruments=[gates]),
        checkpoint("gate_order", "The order of the gates",
                   [c(q("v_max", "p700", 0, 6, state="m"), approx(P["t04_03.m_peak"], 0.01))],
                   "Patch p700 needs i_e = 700 pA. Reload the lesson to restore it.",
                   "m crosses one half about a quarter of a millisecond before n does. Three milliseconds in, h has already fallen from 0.6 to about 0.23.",
                   extra_conditions=[
                       xdiff(xq("crossing_time", "p700", (0, 8), state="n", level=0.5), xq("crossing_time", "p700", (0, 8), state="m", level=0.5),
                             between(*P["t04_03.n_minus_m_band"])),
                       xm(xq("trace_at", "p700", state="h", t_ms=3.0), approx(P["t04_03.h_at_3ms"], 0.005))],
                   instruments=[gates]),
        checkpoint("single_pulse", "One brief kick",
                   [c(q("spike_count", "patch", 0, 25), approx(1, 0)),
                    c(q("v_max", "patch", 0, 25), approx(P["t04_03.pulse_vmax"], 0.1))],
                   "The patch should receive one 10 nA pulse from 0.5 to 0.6 ms. Reload the lesson to restore it.",
                   "One short kick of 10 nA for 0.1 ms fires one full spike, peaking near +39 mV. Afterwards the voltage dips to about -76 mV, below rest: the after-hyperpolarisation.",
                   run_ms=25.0,
                   extra_conditions=[xm(xq("trace_min", "patch", (3, 25)), approx(P["t04_03.pulse_vmin"], 0.1))],
                   instruments=[{"kind": "trace", "title": "Fig 4.4b re-created", "traces": [{"pop": "patch", "state": "v"}],
                                 "overlays": [{"csv": "book/reference/out/fig4_4.csv", "x_col": "t_ms", "y_col": "v", "label": "book, Fig 4.4b", "figure": "4.4"}]}]),
        narrative("refractory", "Absolute and relative",
                  "Right after a spike the sodium channels are inactivated. No new spike is possible: this is the absolute refractory period.\n\n"
                  "A little later sodium channels recover, but potassium channels are still open. A new spike now needs an extra push: the relative refractory period."),
        reflection("temperature", "Hot and cold squid",
                   "The book says the spike is about 2 ms wide at 6.3 °C and about 1 ms wide at 18.5 °C. Why would temperature matter?",
                   "Channel gating is a chemical reaction, and warmer reactions run faster, about three times per 10 °C. Gates open and close faster, so the spike is shorter."),
    ]
    L = lesson(slug, "The action potential, qualitatively",
               "Tell the action potential as a story: sodium feedback drives the upstroke, sodium inactivation and slow potassium channels end it, and the slow potassium channels leave an after-hyperpolarisation.",
               misc("Sodium flows in, and then the same channels push it back out.",
                    "The voltage goes up and then down, so it is tempting to picture one kind of channel letting sodium in and then out.",
                    "Sodium channels inactivate (h closes), and separate, slower potassium channels carry the outward current that repolarises the membrane (book pp. 126-127). Honest caveat: the leak current also helps a little.",
                    "predict_gate_order and gate_order show m rising first and h falling while n rises; single_pulse shows the after-hyperpolarisation that only the slow potassium current can explain."),
               ["Tell the action potential as positive feedback, shut-off and recovery.",
                "Contrast sub-threshold RC behaviour with an all-or-none spike.",
                "Order the gates m, h and n during a spike.",
                "Identify the after-hyperpolarisation and the two refractory periods."],
               [HH, SS, STIM], [ch4("124-127"), REF_HH, REF_HILLE], net, rec, steps,
               ["Upstroke: sodium channels open and feed back on the voltage.",
                "Downstroke: sodium inactivation (h) plus slow potassium activation (n).",
                "After-hyperpolarisation: potassium channels close slowly.",
                "Refractory periods come from h (absolute) and n (relative)."],
               [quiz("Which gate opens first in a spike?", ["n", "m", "h"], 1,
                     "m is the fastest gate. It opens the sodium channels within a fraction of a millisecond."),
                quiz("The after-hyperpolarisation is caused by...", ["Sodium channels", "Slow-closing potassium channels"], 1,
                     "Potassium channels stay open after the spike and pull the voltage toward E_K, below rest.")],
               {"items": ["4.3", "4.4", "4.13", "4.14"], "figures": ["4.3", "4.4"], "pages": [124, 125, 126, 127]},
               instruments=[{"kind": "trace", "title": "Three constant inputs", "traces": [{"pop": "p200", "state": "v"}, {"pop": "p230", "state": "v"}, {"pop": "p700", "state": "v"}]}])
    E = extras(slug, "R0j", ["t04_02_resting_nernst"], ["4.3.3"], [124, 127], figures=["4.3", "4.4"], tables=["4.2"],
               steps={"terms": {"reader_anchor": "terms"}, "predict_steps": {"reader_anchor": "threshold"},
                      "threshold_like": {"reader_anchor": "threshold"}, "feedback": {"reader_anchor": "feedback"},
                      "predict_gate_order": {"reader_anchor": "gates", "requires": ["instrument:trace"]},
                      "gate_order": {"reader_anchor": "gates"},
                      "single_pulse": {"reader_anchor": "pulse", "requires": ["instrument:overlay"], "note": "graded run needs nothing new; only the Fig 4.4b overlay waits for L-instruments"},
                      "refractory": {"reader_anchor": "refractory", "widget": "w_paired_pulse", "requires": [WUI], "example": "book_ch04_refractory_pairs"},
                      "temperature": {"reader_anchor": "temperature"}},
               note="Spec S5 (t_of_max/t_of_min) is expressed with crossing_time and trace_at, the metrics merged by L-lessonfmt; S6 (stim_step) runs now because L-stim has merged.")
    WG = {"w_paired_pulse": {"kind": "sim_mini", "title": "Paired pulses and refractoriness",
                             "caption": "A second pulse soon after the first fails. A little later it works again.",
                             "example": "book_ch04_refractory_pairs", "run_ms": 60, "plot": {"kind": "trace", "pop": "p_rel_12_same", "state": "v"}}}
    R = """
# The action potential, qualitatively

## Words for directions {#terms}
Neuroscientists measure from rest. **Depolarisation** moves the voltage up, toward zero. **Hyperpolarisation** moves it down. A current that depolarises is called **inward** (positive charge flowing into the cell), one that hyperpolarises is **outward**.

## Below and above threshold {#threshold}
Inject a steady current and watch. A small current charges the membrane like the RC circuit of Unit 2: the voltage rises and levels off. Push a little harder and something new happens: a full action potential, about 100 mV tall. Push much harder and the patch fires again and again.

{{figure 4.3}}

The book's Figure 4.3 shows the same story with growing current pulses. In BioNet, 200 pA only charges the patch, 230 pA fires one spike, and 700 pA fires a train.

## Positive feedback {#feedback}
Why so sudden? Sodium channels open when the voltage rises. Open sodium channels let sodium in, which raises the voltage further, which opens more channels. This **positive feedback** is the upstroke. It drives the voltage toward the sodium battery, about +50 mV.

## Shut-off and recovery {#gates}
Two things end the spike.
1. Sodium channels do not stay open. Shortly after opening they **inactivate** (the h gate closes). While inactivated they cannot open again.
2. **Potassium channels** open too, but slowly (the n gate). They let potassium out, an outward current that pulls the voltage back down.

Probe m, h and n during a spike. m jumps first. Then h falls and n rises.

:::erratum page=126
The book calls the inactivated state of the sodium channel "deactivated". The usual word is **inactivated**: deactivation means the activation gate (m) closing again.
:::

## One brief kick {#pulse}
The book starts its spike with a strong, short pulse: 100 µA/cm² for 0.1 ms. On BioNet's 100 pF patch that is 10 nA. One kick, one spike. Look at the end of the trace: the voltage dips below rest before it recovers. This **after-hyperpolarisation** happens because potassium channels close slowly.

{{figure 4.4}}

## Refractory periods {#refractory}
Right after a spike, sodium channels are still inactivated: no stimulus can fire the cell. This is the **absolute refractory period**. Next, sodium channels recover but potassium channels are still open: a stronger stimulus can fire the cell. This is the **relative refractory period**.

{{widget w_paired_pulse}}

:::quote page=126 words=25
Sodium channels that have opened cannot remain open and this is the reason why the duration of the AP is only one or two milliseconds.
:::

## Temperature {#temperature}
Hodgkin and Huxley worked at 6.3 °C. Gating is a chemical process, and chemistry speeds up with heat: roughly three times faster per 10 °C (a Q10 of 3). The book notes a spike about 2 ms wide at 6.3 °C and about 1 ms wide at 18.5 °C.

:::book pages=124-127
Read along: Maida, *Brain Simulation*, §4.3.3, pp. 124–127, and Table 4.2, p. 130.
:::
"""
    write_lesson(U, slug, L, E, R, WG)


# ---------------------------------------------------------------- t04_04
def t04_04():
    slug = "t04_04_hh_circuit"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("normal", HH, [("i_e", 700)]), pop("no_na", HH, [("g_na", 0), ("i_e", 1000)]),
        pop("half_k", HH, [("g_k", 1800), ("i_e", 700)]), pop("double_k", HH, [("g_k", 7200), ("i_e", 700)])], "projs": []}
    rec = {"duration_ms": 300.0, "probes": [probe(p, "v") for p in ("normal", "no_na", "half_k", "double_k")]}
    steps = [
        narrative("five_branches", "Five branches in parallel",
                  "The Hodgkin-Huxley circuit has five parallel branches. There is a capacitor, the input current, and three conductances.\n\n"
                  "The conductances are sodium, potassium and leak, each with its own battery. The sodium and potassium resistors are variable: their conductance changes with voltage and time.",
                  equations=[{"component": HH, "ode": 0, "caption": "Current balance of the patch (eq 4.6)"}]),
        narrative("per_area", "Per square centimetre",
                  "The book gives values per cm² of membrane: 1 µF/cm² for the capacitor and 120 mS/cm² for sodium. Multiply by the area to get a real cell.\n\n"
                  "BioNet's patch is 0.01 mm². So 1 µF/cm² becomes 100 pF, 120 mS/cm² becomes 12000 nS, and 1 µA/cm² becomes 100 pA."),
        narrative("gates", "Gates that open and close",
                  "A sodium channel is open only if three m gates and one h gate are open. If the gates act independently, the open fraction is m³h.\n\n"
                  "A potassium channel needs four n gates: n⁴. Each gate flips open at a voltage-dependent rate α and closed at a rate β.",
                  equations=[{"component": HH, "ode": 1, "caption": "The m gate (eq 4.13a)"}, {"component": HH, "ode": 3, "caption": "The n gate (eq 4.13c)"}]),
        prediction("predict_no_na", "No sodium channels",
                   "We remove all sodium channels (g_na = 0) and inject a strong 1000 pA. What happens?",
                   choice(["Bigger spikes", "No spikes, just a steady rise", "Spikes, but slower"], 1),
                   "Without sodium channels there is no upstroke. The membrane just charges to a new level.",
                   observe=[q("spike_count", "no_na", 0, 300)]),
        checkpoint("no_na", "No sodium, no spike",
                   [c(q("spike_count", "no_na", 0, 300), approx(0, 0)),
                    c(q("v_max", "no_na", 0, 300), approx(P["t04_04.no_na_vmax"], 0.1))],
                   "Population no_na needs g_na = 0 and i_e = 1000 pA. Reload the lesson to restore them.",
                   "The voltage overshoots to about -57 mV and settles near -61 mV. Potassium channels open as it rises and hold it down. No sodium, no spike."),
        prediction("predict_k_change", "Half and double potassium",
                   "With 700 pA the normal patch fires about 59 times per second. What if we halve the potassium conductance? What if we double it?",
                   choice(["Half: faster and taller spikes; double: silent", "Both fire faster", "No change in either"], 0),
                   "Potassium repolarises the membrane and holds it down. Less of it lets the patch fire sooner; more of it can stop firing.",
                   observe=[q("spike_count", "half_k", 0, 300), q("spike_count", "double_k", 0, 300)]),
        checkpoint("k_effects", "Potassium sets the pace",
                   [c(q("spike_count", "normal", 0, 300), approx(P["t04_04.normal_count"], 0)),
                    c(q("spike_count", "half_k", 0, 300), approx(P["t04_04.half_count"], 0)),
                    c(q("v_max", "half_k", 0, 300), approx(P["t04_04.half_vmax"], 0.1)),
                    c(q("spike_count", "double_k", 0, 300), approx(0, 0))],
                   "Check g_k: 3600 nS (normal), 1800 nS (half_k) and 7200 nS (double_k), all with 700 pA. Reload the lesson to restore them.",
                   "Half the potassium: 24 spikes instead of 18, peaking higher, near +44.5 mV. Double the potassium: silence, because 700 pA is no longer enough."),
        narrative("fitted", "Fitted, not seen",
                  "Hodgkin and Huxley found these equations in 1952. Nobody had seen a channel protein then.\n\n"
                  "The gates are a brilliant fit to their measurements, not a picture of the molecule. Real channels have subunits, but they do not map one-to-one onto m, h and n."),
        reflection("q10", "Speeding up the gates",
                   "To simulate at 18.5 °C instead of 6.3 °C, the book multiplies every α and β by 3.82. Where does that number come from?",
                   "With Q10 = 3, rates triple for every 10 °C. The temperature rises by 12.2 °C, so the factor is 3 to the power 1.22, which is about 3.82."),
    ]
    L = lesson(slug, "The Hodgkin-Huxley circuit and its gates",
               "Read the Hodgkin-Huxley membrane equation as a circuit of five parallel branches. Learn the per-area units and the m³h and n⁴ gates, then see what removing sodium or changing potassium does.",
               misc("The m, h and n gates are real protein parts that were measured.",
                    "The gates have letters, exponents and rate laws, so they sound like parts of a molecule.",
                    "They are fitted, hypothetical gating particles. Real channel subunits do not correspond one-to-one to them (book p. 133, citing Sterratt et al.). Honest caveat: the four-subunit structure of potassium channels does echo n⁴, which is part of why the picture feels real.",
                    "fitted states it directly; no_na and k_effects show that the model's behaviour depends on conductance values, which is what the fit captures."),
               ["Read the membrane equation c_m dV/dt = I - sum of g(V - E).",
                "Convert per-area units to BioNet's 100 pF patch.",
                "Explain m³h and n⁴ as independent gates with α and β rates.",
                "Predict what removing sodium or changing potassium does."],
               [HH], [ch4("128-133"), REF_HH, REF_HILLE, REF_STER], net, rec, steps,
               ["c_m dV/dt = I - g_Na m³h (V - E_Na) - g_K n⁴ (V - E_K) - g_L (V - E_L).",
                "Gates follow first-order kinetics with voltage-dependent α and β.",
                "No sodium, no spike; potassium sets recovery and the firing pace.",
                "1 µA/cm² on BioNet's patch is 100 pA."],
               [quiz("The sodium open probability is...", ["m⁴", "m³h", "n⁴"], 1,
                     "Three activation gates m and one inactivation gate h must all be open."),
                quiz("1 µA/cm² on BioNet's patch is...", ["1 pA", "100 pA", "1 nA"], 1,
                     "The patch is 0.01 mm², which is 10⁻⁴ cm²: 1 µA/cm² × 10⁻⁴ cm² = 100 pA.")],
               {"items": ["4.5", "4.6"], "figures": ["4.5"], "pages": [128, 129, 130, 131, 132, 133]},
               instruments=[{"kind": "trace", "title": "Four patches", "traces": [{"pop": p, "state": "v"} for p in ("normal", "no_na", "half_k", "double_k")]}])
    E = extras(slug, "R0j", ["t04_03_ap_story"], ["4.3.4"], [128, 133], figures=["4.5"], tables=["4.2"], equations=["4.6-4.16"],
               steps={"five_branches": {"reader_anchor": "circuit", "widget": "w_circuit", "requires": [WUI]},
                      "per_area": {"reader_anchor": "per-area", "widget": "w_units", "requires": [WUI]},
                      "gates": {"reader_anchor": "gates", "widget": "w_gate", "requires": [WUI]},
                      "predict_no_na": {"reader_anchor": "experiments"}, "no_na": {"reader_anchor": "experiments"},
                      "predict_k_change": {"reader_anchor": "experiments"}, "k_effects": {"reader_anchor": "experiments"},
                      "fitted": {"reader_anchor": "fitted"}, "q10": {"reader_anchor": "q10"}})
    WG = {"w_units": {"kind": "explorer", "title": "From per-area values to a patch",
                      "caption": "Multiply a per-area value by the patch area to get the value for the patch.",
                      "vars": [{"name": "area_mm2", "label": "Patch area", "unit": "mm²", "min": 0.001, "max": 0.1, "step": 0.001, "value": 0.01},
                               {"name": "spec", "label": "Specific value", "unit": "per cm²", "min": 0, "max": 200, "step": 0.1, "value": 120}],
                      "outputs": [{"name": "cap", "label": "capacitance for 1 µF/cm²", "unit": "pF", "expr": "1e6*area_mm2*0.01", "digits": 1},
                                  {"name": "cond", "label": "conductance for the value in mS/cm²", "unit": "nS", "expr": "spec*1e6*area_mm2*0.01", "digits": 1},
                                  {"name": "cur", "label": "current for the value in µA/cm²", "unit": "pA", "expr": "spec*1e6*area_mm2*0.01", "digits": 1}]},
          "w_gate": {"kind": "diagram", "title": "Four gates, one channel",
                     "caption": "The channel is open only when all three m gates and the h gate are open.",
                     "svg": "assets/gate.svg", "credit": "Original drawing for BioNet",
                     "hotspots": [{"svg_id": "m_gates", "label": "Three m gates open with depolarisation", "glossary": "gating variable"},
                                  {"svg_id": "h_gate", "label": "The h gate closes with depolarisation"},
                                  {"svg_id": "pore", "label": "The pore passes sodium when every gate is open", "glossary": "ion channel"}]},
          "w_circuit": {"kind": "diagram", "title": "The Hodgkin-Huxley circuit",
                        "caption": "Five branches in parallel: a capacitor, three conductances with batteries, and the input.",
                        "svg": "assets/hh_circuit.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 4.5 (p. 128)",
                        "hotspots": [{"svg_id": "c_m", "label": "Membrane capacitance c_m", "glossary": "capacitance"},
                                     {"svg_id": "g_na", "label": "Sodium conductance g_na with battery e_na"},
                                     {"svg_id": "g_k", "label": "Potassium conductance g_k with battery e_k"},
                                     {"svg_id": "g_l", "label": "Leak conductance g_l with battery e_l"},
                                     {"svg_id": "i_e", "label": "Injected current i_e"}]}}
    SV = {"gate": svgs.GATE, "hh_circuit": svgs.CIRCUIT}
    R = """
# The Hodgkin-Huxley circuit and its gates

## Five branches in parallel {#circuit}
Figure 4.5 of the book draws a patch of squid membrane as a circuit with five parallel branches:
- a **capacitor**, the lipid membrane itself;
- the **injected current**, our input;
- a **sodium** branch: a variable conductance in series with the sodium battery E_Na;
- a **potassium** branch: a variable conductance with the battery E_K;
- a **leak** branch: a small, constant conductance with its battery E_leak, for everything else.

{{widget w_circuit}}

Kirchhoff's current law turns the drawing into one equation:

$$ C_m \\dot V = I_{inj} - \\left[ G_{Na}(V - E_{Na}) + G_K(V - E_K) + G_{leak}(V - E_{leak}) \\right] $$ {eq=4.6}

Compare the integrate-and-fire circuit of Unit 2: it had one resistor and a switch that made the spike. Here there is no switch. The variable resistors do the work.

## Per square centimetre {#per-area}
The book lists its constants per unit area (Table 4.2): c_m = 1 µF/cm², g_Na = 120, g_K = 36 and g_leak = 0.3 mS/cm², E_Na = 50, E_K = −77 and E_leak = −54.387 mV. Per-area quantities are called **specific** and get lower-case letters (eq 4.7). To model a real piece of membrane, multiply by its area. BioNet's patch is 0.01 mm² = 10⁻⁴ cm², so every specific value is multiplied by 10⁻⁴:

- 1 µF/cm² becomes 100 pF.
- 120 mS/cm² becomes 12000 nS.
- 1 µA/cm² becomes 100 pA.

{{widget w_units}}

## Gates that open and close {#gates}
The conductance of a branch is its maximum times the fraction of channels that are open (eq 4.8). Hodgkin and Huxley imagined each channel as a set of independent **gating particles**. A sodium channel needs three activation particles (m) and one inactivation particle (h) to be open at once: probability m³h. A potassium channel needs four n particles: n⁴ (eqs 4.9–4.10).

Each particle flips between closed and open with first-order kinetics:

$$ \\dot m = \\alpha_m(V')(1 - m) - \\beta_m(V')\\,m $$ {eq=4.13a}

V′ = V − V_r is the voltage measured from rest (eq 4.12). The rate functions α and β (eqs 4.14–4.15) were fitted to measurements. h and n follow the same law with their own rates.

{{widget w_gate}}

## Experiments {#experiments}
Remove the sodium channels and push hard: no spike at all, just a modest rise. Halve the potassium conductance: spikes come faster and peak higher. Double it: the patch falls silent at the same input.

## Fitted, not seen {#fitted}
:::quote page=133 words=14
The rate functions are best interpreted as a phenomenological model of hypothetical gating particles.
:::
Nobody had seen a channel protein in 1952. Today we know channels are built from protein subunits, but these do not map one-to-one onto m, h and n. The model still works remarkably well, and the m^a h^b form (eq 4.16) is used for hundreds of other channels.

## Speeding up the gates {#q10}
The rates were fitted at 6.3 °C. Many reactions speed up about three times per 10 °C, a Q10 of 3. To simulate at 18.5 °C the book multiplies every α and β by φ = 3^((18.5 − 6.3)/10) ≈ 3.82 (footnote 12).

:::book pages=128-133
Read along: Maida, *Brain Simulation*, §4.3.4, pp. 128–133, Table 4.2 and Figure 4.5.
:::
"""
    write_lesson(U, slug, L, E, R, WG, SV)


# ---------------------------------------------------------------- t04_05
def t04_05():
    slug = "t04_05_gating_curves"
    V = "book.hh_vclamp"
    vs = [(-80, "vp_m15"), (-65, "vp_0"), (-45, "vp_20"), (-25, "vp_40"), (0, "vp_65")]
    net = {"dt_ms": 0.05, "seed": 1, "pops": [pop(n, V, [("v_cmd", v)]) for v, n in vs], "projs": []}
    pr = []
    for _, n in vs:
        for s in ("m_inf", "h_inf", "n_inf"):
            pr.append(probe(n, s))
    for s in ("tau_m", "tau_h", "tau_n", "m"):
        pr.append(probe("vp_20", s))
    rec = {"duration_ms": 60.0, "probes": pr}
    steps = [
        narrative("steady_form", "Every gate is an RC circuit",
                  "Hold the voltage fixed. Then each gate obeys the same simple law as the RC circuit of Unit 2.\n\n"
                  "It relaxes toward a steady value x∞ with a time constant τ_x. Both come from the rates: x∞ = α/(α + β) and τ_x = 1/(α + β)."),
        prediction("predict_minf_rest", "At rest",
                   "At rest (V' = 0) the rates of the m gate are α_m ≈ 0.22 and β_m = 4 per ms. What fraction of m gates is open, α/(α + β)?",
                   numeric(0.053, 0.005, "fraction open"),
                   "0.22/4.22 ≈ 0.053. This is the value bionet.hh starts from. At rest almost all m gates are closed.",
                   observe=[q("v_max", "vp_0", 0, 60, state="m_inf")]),
        narrative("fig46", "Read the curves",
                  "Move along the voltage axis. m∞ rises steeply as the membrane depolarises. h∞ falls. n∞ rises more gently.\n\n"
                  "And τ_m is tiny, below half a millisecond. The m gate follows the voltage almost at once, while h and n take several milliseconds."),
        prediction("predict_fast_slow", "Fastest gate",
                   "At V' = 20 mV, which time constant is smallest?",
                   choice(["τ_m", "τ_h", "τ_n"], 0),
                   "τ_m is about 0.48 ms there, while τ_h is about 3.4 ms and τ_n about 3.9 ms.",
                   observe=[q("v_max", "vp_20", 0, 60, state="tau_m"), q("v_max", "vp_20", 0, 60, state="tau_h"), q("v_max", "vp_20", 0, 60, state="tau_n")]),
        narrative("flow", "The feedback loop",
                  "Voltage sets the rates. The rates set the gates. The gates set the conductances.\n\n"
                  "The conductances set where the voltage goes and how fast. Then round again: four coupled equations in a nonlinear feedback loop."),
        checkpoint("vclamp_points", "Measure x∞ by clamping",
                   [c(q("v_max", n, 0, 60, state="m_inf"), approx(P[f"t04_05.minf_{n}"], 0.001)) for _, n in vs] +
                   [c(q("v_max", "vp_0", 0, 60, state="h_inf"), approx(P["t04_05.hinf_vp_0"], 0.001)),
                    c(q("v_max", "vp_0", 0, 60, state="n_inf"), approx(P["t04_05.ninf_vp_0"], 0.001)),
                    c(q("v_max", "vp_65", 0, 60, state="h_inf"), approx(P["t04_05.hinf_vp_65"], 0.001))],
                   "The five clamped patches need v_cmd = -80, -65, -45, -25 and 0 mV. Reload the lesson to restore them.",
                   "Clamped at five voltages, m∞ climbs from 0.008 to 0.97, while h∞ drops from 0.60 at rest to 0.003 at V' = 65 mV. These points lie on the curves of Fig 4.6a.",
                   extra_conditions=[xm(xq("trace_at", "vp_20", state="m", t_ms=50), approx(P["t04_05.minf_vp_20"], 0.001))]),
        reflection("why_pulse", "Why a pulse, not a step?",
                   "Use the time constants to explain why the sodium current turns on and then off by itself.",
                   "m opens within a fraction of a millisecond, while h closes over a few milliseconds. The product m³h first rises, then falls, so the sodium current is a brief pulse."),
    ]
    L = lesson(slug, "Steady states and time constants of the gates",
               "Turn every gate equation into the RC-like form τ dx/dt = x∞ - x, read the curves of Fig 4.6, and measure steady states with a voltage clamp. The fast m gate and the slow h and n gates make the spike.",
               misc("All gates react equally fast.",
                    "The three gate equations look identical, with the same first-order form and the same kind of rate functions.",
                    "τ_m is about 0.1-0.5 ms, while τ_h and τ_n are several ms (book p. 135). This difference in speed is what makes the sodium current a transient pulse. Honest caveat: near -40 mV the gap narrows a little, but m stays the fastest.",
                    "predict_fast_slow observes the three time constants at V' = 20 mV; why_pulse asks the learner to build the pulse from them."),
               ["Compute x∞ and τ_x from α and β.",
                "Read Fig 4.6: m is fast, h and n are slow.",
                "Explain why fast m and slow h make a pulse of sodium current.",
                "Trace the feedback loop of Fig 4.7."],
               [V], [ch4("133-137"), REF_HH, REF_DA], net, rec, steps,
               ["x∞ = α/(α + β) and τ_x = 1/(α + β).",
                "m is fast (τ_m below 0.5 ms); h and n take several ms.",
                "Fig 4.7: four coupled equations in a nonlinear feedback loop."],
               [quiz("τ_x = ...", ["α + β", "1/(α + β)", "α/β"], 1,
                     "The relaxation rate is α + β, so the time constant is its inverse."),
                quiz("h∞ at strong depolarisation is...", ["Near 1", "Near 0"], 1,
                     "Depolarisation inactivates sodium channels: h∞ falls toward 0.")],
               {"items": ["4.7", "4.8"], "figures": ["4.6", "4.7"], "pages": [133, 134, 135, 136, 137]},
               instruments=[{"kind": "trace", "title": "m relaxing at V' = 20 mV", "traces": [{"pop": "vp_20", "state": "m"}]}])
    sweep_step = checkpoint("vclamp_sweep", "The whole m∞ curve",
                            [], "Reload the lesson to restore the clamp.",
                            "Sweeping the command voltage traces m∞ point by point: it is the curve of Fig 4.6a.",
                            sweep={"pop": "vp_20", "name": "v_cmd", "values": [-80, -65, -55, -45, -35, -25, -15, 0, 25, 40],
                                   "y": xq("trace_at", "vp_20", state="m_inf", t_ms=50), "label": "m∞ vs V",
                                   "conditions": [{"kind": "monotonic", "direction": "increasing", "test": le(0)},
                                                  {"kind": "max_dev", "expect": [[-80.0, P["t04_05.minf_vp_m15"]], [-65.0, P["t04_05.minf_vp_0"]], [-45.0, P["t04_05.minf_vp_20"]], [-25.0, P["t04_05.minf_vp_40"]]], "test": le(0.001)}]},
                            instruments=[{"kind": "sweep_curve"}])
    E = extras(slug, "needs", ["t04_04_hh_circuit"], ["4.3.5", "4.3.6"], [133, 137], figures=["4.6", "4.7"], equations=["4.17-4.25"],
               steps={"steady_form": {"reader_anchor": "steady-form"}, "predict_minf_rest": {"reader_anchor": "steady-form"},
                      "fig46": {"reader_anchor": "fig46", "widget": "w_rates", "requires": [WUI, "bionet-analysis:eval"]},
                      "predict_fast_slow": {"reader_anchor": "fig46"},
                      "flow": {"reader_anchor": "flow", "widget": "w_flow", "requires": [WUI]},
                      "vclamp_points": {"reader_anchor": "clamp"}, "why_pulse": {"reader_anchor": "pulse"}},
               deferred=[{"after": "vclamp_points", "requires": ["runner:sweep", "instrument:sweep_curve"], "step": sweep_step,
                          "why": "bionet-book-check runs lesson steps with network_for_step and check, so sweeps are not executed yet (NEEDS U47-1)."}],
               note="Spec tier 'needs L-harness, L-tutorial-ui': only the W-rates and W-flow widgets still wait. book.hh_vclamp (L-ch4) has merged, so the clamp checkpoint runs now as five fixed clamps.")
    WG = {"w_rates": {"kind": "explorer", "title": "Steady states and time constants (Fig 4.6)",
                      "caption": "Move the voltage. The m gate is fast; h and n are slow.",
                      "vars": [{"name": "v", "label": "V", "unit": "mV", "min": -100, "max": 50, "step": 0.5, "value": -65}],
                      "outputs": [{"name": "m_inf", "label": "m∞", "expr": "(abs(v+40) < 0.0001 ? 1 : 0.1*(v+40)/(1-exp(-(v+40)/10)))/((abs(v+40) < 0.0001 ? 1 : 0.1*(v+40)/(1-exp(-(v+40)/10)))+(4*exp(-(v+65)/18)))", "digits": 3}, {"name": "h_inf", "label": "h∞", "expr": "(0.07*exp(-(v+65)/20))/((0.07*exp(-(v+65)/20))+(1/(1+exp(-(v+35)/10))))", "digits": 3}, {"name": "n_inf", "label": "n∞", "expr": "(abs(v+55) < 0.0001 ? 0.1 : 0.01*(v+55)/(1-exp(-(v+55)/10)))/((abs(v+55) < 0.0001 ? 0.1 : 0.01*(v+55)/(1-exp(-(v+55)/10)))+(0.125*exp(-(v+65)/80)))", "digits": 3}, {"name": "tau_m", "label": "τ_m", "unit": "ms", "expr": "1/((abs(v+40) < 0.0001 ? 1 : 0.1*(v+40)/(1-exp(-(v+40)/10)))+(4*exp(-(v+65)/18)))", "digits": 2}, {"name": "tau_h", "label": "τ_h", "unit": "ms", "expr": "1/((0.07*exp(-(v+65)/20))+(1/(1+exp(-(v+35)/10))))", "digits": 2}, {"name": "tau_n", "label": "τ_n", "unit": "ms", "expr": "1/((abs(v+55) < 0.0001 ? 0.1 : 0.01*(v+55)/(1-exp(-(v+55)/10)))+(0.125*exp(-(v+65)/80)))", "digits": 2}],
                      "plot": {"type": "line", "x": {"var": "v", "from": -100, "to": 50, "n": 301}, "series": [{"label": "m∞", "expr": "(abs(v+40) < 0.0001 ? 1 : 0.1*(v+40)/(1-exp(-(v+40)/10)))/((abs(v+40) < 0.0001 ? 1 : 0.1*(v+40)/(1-exp(-(v+40)/10)))+(4*exp(-(v+65)/18)))"}, {"label": "h∞", "expr": "(0.07*exp(-(v+65)/20))/((0.07*exp(-(v+65)/20))+(1/(1+exp(-(v+35)/10))))"}, {"label": "n∞", "expr": "(abs(v+55) < 0.0001 ? 0.1 : 0.01*(v+55)/(1-exp(-(v+55)/10)))/((abs(v+55) < 0.0001 ? 0.1 : 0.01*(v+55)/(1-exp(-(v+55)/10)))+(0.125*exp(-(v+65)/80)))"}]}},
          "w_flow": {"kind": "diagram", "title": "Equation flow",
                     "caption": "Voltage sets the rates, the rates set the gates, the gates set the conductances, and those set the voltage.",
                     "svg": "assets/hh_flow.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 4.7 (p. 136)",
                     "hotspots": [{"svg_id": "node_v", "label": "The voltage V (a differential equation)"},
                                  {"svg_id": "node_rates", "label": "Rates alpha and beta (eqs 4.14-4.15)"},
                                  {"svg_id": "node_inf_tau", "label": "Steady states and time constants (eqs 4.24-4.25)"},
                                  {"svg_id": "node_gates", "label": "Gates m, h, n (differential equations)", "glossary": "gating variable"},
                                  {"svg_id": "node_g", "label": "Conductances G_Na and G_K (eq 4.9)"},
                                  {"svg_id": "node_sigma", "label": "Total conductance and current, sigma1 and sigma2"},
                                  {"svg_id": "node_vinf", "label": "Where V is heading and how fast"},
                                  {"svg_id": "node_input", "label": "The injected current (time-varying input)"}]}}
    SV = {"hh_flow": svgs.FLOW}
    R = """
# Steady states and time constants of the gates

## Every gate is an RC circuit {#steady-form}
The book prepares the Hodgkin-Huxley equations for simulation by putting each one into the same shape as the RC circuit of Unit 2:

$$ \\tau_m \\dot m = m_\\infty - m $$ {eq=4.23a}

Read it in words: m moves toward a target value m∞, and τ_m says how fast. Setting the derivative in eq 4.13 to zero gives the target and the speed:

$$ m_\\infty = \\frac{\\alpha_m}{\\alpha_m + \\beta_m}, \\qquad \\tau_m = \\frac{1}{\\alpha_m + \\beta_m} $$ {eq=4.24a}

The same holds for h and n (eqs 4.24–4.25). Even the voltage fits the mould. Let σ₁ = G_Na + G_K + G_leak and σ₂ = G_Na E_Na + G_K E_K + G_leak E_leak (eqs 4.18–4.19). Then the voltage relaxes toward V∞ = (σ₂ + I)/σ₁ with τ_v = C_m/σ₁ (eqs 4.20–4.22). These are only approximate, because the conductances keep changing.

## Read the curves {#fig46}
Figure 4.6 plots the targets and the time constants against V′, the voltage above rest.

{{widget w_rates}}

{{figure 4.6}}

- m∞ climbs steeply with depolarisation: sodium channels activate.
- h∞ falls: sodium channels inactivate.
- n∞ climbs more gently: potassium channels activate.
- τ_m is tiny, a few tenths of a millisecond. τ_h and τ_n are several milliseconds.

## The feedback loop {#flow}
Figure 4.7 draws the whole model as a flow of dependencies. The voltage sets six rates. The rates set the targets and time constants of three gates. The gates set two conductances. The conductances set σ₁ and σ₂, which set where the voltage goes. Then the loop closes. Four coupled differential equations, one nonlinear feedback system.

{{widget w_flow}}

## Measuring x∞ with a clamp {#clamp}
How did Hodgkin and Huxley get these curves? With a **voltage clamp**: an amplifier holds the membrane at a chosen voltage, and the gates relax to their targets there. BioNet's `book.hh_vclamp` does the same. Clamp it at five voltages and read m∞, h∞ and n∞ straight off the probes.

## Why a pulse? {#pulse}
Put the time constants together. At a depolarised voltage m opens within a fraction of a millisecond, while h closes over a few milliseconds. The product m³h rises first and falls later. So the sodium current is a short pulse, even if the voltage stays up.

:::quote page=135 words=17
the m particles which control the opening of the sodium channels reach their steady states very fast
:::

:::book pages=133-137
Read along: Maida, *Brain Simulation*, §4.3.5 (first part) and §4.3.6, pp. 133–137, Figures 4.6 and 4.7.
:::
"""
    write_lesson(U, slug, L, E, R, WG, SV)


# ---------------------------------------------------------------- t04_06
def t04_06():
    slug = "t04_06_hh_numerics"
    B, SS, STIM = "book.hh_book", "bionet.single_spike", "book.stim_step"
    proj = lambda pid, post: {"id": pid, "pre": "electrode", "post": post, "synapse": STIM, "conn": "OneToOne", "weight": 10000.0,
                              "delay_ms": 0.02, "params": [["t_on", 0.5], ["t_off", 0.6]]}
    net = {"dt_ms": 0.02, "seed": 1, "pops": [
        pop("book", B, [("i_e", 0), ("phi", 1)]), pop("rk4", HH, [("i_e", 0)]),
        pop("b230", B, [("i_e", 230), ("phi", 1)]), pop("b630", B, [("i_e", 630), ("phi", 1)]),
        pop("electrode", SS, [("t_spike", 1e7)])], "projs": [proj("pulse_book", "book"), proj("pulse_rk4", "rk4")]}
    rec = {"duration_ms": 100.0, "probes": [probe("book", "v"), probe("rk4", "v"), probe("b230", "v"), probe("b630", "v")]}
    steps = [
        narrative("recipe", "The recipe",
                  "Each time step does four things. First compute the six rates from V. Then move each gate toward its steady value with the exponential update.\n\n"
                  "Next compute the conductances and the sums σ1 and σ2. Finally move V toward V∞ = (σ2 + I)/σ1 with time constant C/σ1."),
        narrative("zero_over_zero", "Dividing zero by zero",
                  "At V' = 25 mV the formula for α_m reads 0/0. The true value there is a limit, 1.0, found with L'Hôpital's rule.\n\n"
                  "A program must catch this point and use the limit. α_n has the same problem at V' = 10 mV, where the limit is 0.1."),
        narrative("stagger", "Leapfrog",
                  "The book updates the gates at half steps and the voltage at whole steps. The two leapfrog over each other.\n\n"
                  "Staggering costs nothing extra, but it makes the method second-order accurate: halve the step and the error drops four times."),
        prediction("predict_match", "Two methods",
                   "The book's staggered method and BioNet's RK4 get the same 0.1-ms pulse. Will their spike peaks differ by more than 1 mV?",
                   choice(["Yes, by a lot", "No, they nearly coincide"], 1),
                   "Both methods are accurate at a step of 0.02 ms. Their peaks differ by about a hundredth of a millivolt.",
                   run_ms=25.0, observe=[q("v_max", "book", 0, 25), q("v_max", "rk4", 0, 25)]),
        checkpoint("book_vs_rk4", "Compare",
                   [c(q("spike_count", "book", 0, 25), approx(1, 0)), c(q("spike_count", "rk4", 0, 25), approx(1, 0)),
                    c(q("v_max", "book", 0, 25), approx(P["t04_06.book_vmax"], 0.05))],
                   "Both patches should receive the same 10 nA pulse from 0.5 to 0.6 ms. Reload the lesson to restore them.",
                   "The two peaks differ by about 0.01 mV and the upstrokes cross -40 mV within a few microseconds of each other. Two different integrators, the same spike.",
                   run_ms=25.0,
                   extra_conditions=[
                       xdiff(xq("trace_max", "book", (0, 25)), xq("trace_max", "rk4", (0, 25)), between(-1, 1)),
                       xdiff(xq("crossing_time", "book", (0, 25), level=-40), xq("crossing_time", "rk4", (0, 25), level=-40), between(-0.1, 0.1))],
                   instruments=[{"kind": "trace", "title": "Book scheme and RK4", "traces": [{"pop": "book", "state": "v"}, {"pop": "rk4", "state": "v"}]},
                                {"kind": "difference", "a": {"pop": "book", "state": "v", "neuron": 0}, "b": {"pop": "rk4", "state": "v", "neuron": 0}, "abs": True}]),
        prediction("predict_rheobase_book", "The book's two currents",
                   "The book's program gets a steady 2.3 µA/cm² (230 pA) and 6.3 µA/cm² (630 pA). How many spikes does each fire in 100 ms?",
                   choice(["1 and 6", "0 and 3", "1 and 1"], 0),
                   "One spike near rheobase, and six regular spikes at the lowest current that fires steadily: Figure 4.10.",
                   observe=[q("spike_count", "b230", 0, 100), q("spike_count", "b630", 0, 100)]),
        checkpoint("rheobase_book", "The book's numbers",
                   [c(q("spike_count", "b230", 0, 100), approx(1, 0)),
                    c(q("first_spike_time", "b230", 0, 100), approx(P["t04_06.b230_first"], 0.1)),
                    c(q("spike_count", "b630", 0, 100), approx(6, 0)),
                    c(q("first_spike_time", "b630", 0, 100), approx(P["t04_06.b630_first"], 0.1))],
                   "The two book patches need i_e = 230 and 630 pA. Reload the lesson to restore them.",
                   "One spike at 7.24 ms, and six spikes starting at 2.56 ms: exactly the book's reference implementation.",
                   instruments=[{"kind": "trace", "title": "Fig 4.10 re-created", "traces": [{"pop": "b230", "state": "v"}, {"pop": "b630", "state": "v"}],
                                 "overlays": [{"csv": "book/reference/out/fig4_11.csv", "x_col": "t_ms", "y_col": "v", "label": "book, Fig 4.10a", "figure": "4.10"},
                                              {"csv": "book/reference/out/fig4_11_6p3.csv", "x_col": "t_ms", "y_col": "v", "label": "book, Fig 4.10b", "figure": "4.10"}]}]),
        narrative("shifted_zero", "Hodgkin and Huxley's zero",
                  "In 1952 voltages were measured from rest, so rest was 0 mV. To get their version, add 65 mV to every voltage constant.\n\n"
                  "BioNet and the book use the modern convention, with rest at -65 mV. The physics is the same."),
        reflection("verify", "Why a reference implementation?",
                   "The book gives a MATLAB program as a check for your own code. How would you use it?",
                   "Run both programs on the same input and compare the voltage traces step by step. Any difference beyond rounding points to a bug in one of them."),
    ]
    L = lesson(slug, "Simulating HH step by step",
               "Follow the book's recipe for simulating Hodgkin-Huxley: rates, gates, conductances, voltage, each with an exponential Euler update and the gates staggered by half a step. Then compare it with BioNet's RK4.",
               misc("There is one correct way to simulate Hodgkin-Huxley.",
                    "A book that prints one program, line by line, invites the idea that this program is the model.",
                    "Different integrators (staggered exponential Euler, RK4) give nearly the same spikes; what matters is stability and accuracy at the chosen step. Honest caveat: at large steps the methods do differ, and some fail.",
                    "predict_match and book_vs_rk4 run the book's scheme and RK4 side by side on the same pulse; rheobase_book shows the book scheme reproducing the reference numbers."),
               ["Explain the update order: rates, gates, conductances, voltage.",
                "Explain the staggered (leapfrog) scheme and why it is second order.",
                "Handle the 0/0 points of the rate functions.",
                "Compare the book's scheme with RK4 on the same input."],
               [B, HH, SS, STIM], [ch4("133-143"), REF_DA, REF_HH], net, rec, steps,
               ["Rates, then gates (exponential Euler), then σ1 and σ2, then V.",
                "Catch the 0/0 points of α_m and α_n with their limits.",
                "Staggering gates and voltage by half a step gives second-order accuracy.",
                "Check your code against a reference implementation."],
               [quiz("V∞ in the book's update is...", ["σ1/σ2", "(σ2 + I)/σ1"], 1,
                     "Setting dV/dt = 0 in eq 4.17 gives V = (σ2 + I)/σ1."),
                quiz("Staggering improves accuracy from O(Δt) to...", ["O(Δt²)", "O(1)"], 0,
                     "Half-step staggering is a leapfrog scheme; its error falls with the square of the step.")],
               {"items": ["4.9", "4.10", "4.11"], "figures": ["4.8", "4.9", "4.10", "4.11", "4.12"], "pages": [133, 137, 138, 139, 140, 141, 142, 143]})
    ref_step = checkpoint("book_vs_matlab", "Against the MATLAB reference",
                          [c(q("spike_count", "b230", 0, 100), approx(1, 0))],
                          "Patch b230 needs i_e = 230 pA. Reload the lesson to restore it.",
                          "The book scheme in BioNet follows the MATLAB reference of Fig 4.11 to within rounding.",
                          extra_conditions=[{"kind": "reference", "trace": {"pop": "b230", "state": "v", "neuron": 0},
                                             "csv": "book/reference/out/fig4_11.csv", "t_col": "t_ms", "y_col": "v",
                                             "window": W(0, 100), "stat": "max_abs", "test": le(P["t04_06.matlab_maxabs_band"])}])
    E = extras(slug, "needs", ["t04_05_gating_curves", "t02_08_euler_methods"], ["4.3.5", "4.4", "4.7.1"], [133, 143],
               figures=["4.8", "4.9", "4.10", "4.11", "4.12"], equations=["4.17-4.25"],
               steps={"recipe": {"reader_anchor": "recipe"},
                      "zero_over_zero": {"reader_anchor": "limits", "widget": "w_limit", "requires": [WUI]},
                      "stagger": {"reader_anchor": "stagger", "widget": "w_leapfrog", "requires": [WUI]},
                      "predict_match": {"reader_anchor": "compare"},
                      "book_vs_rk4": {"reader_anchor": "compare", "requires": ["instrument:difference"], "note": "graded run needs nothing new; the difference trace waits for L-instruments"},
                      "predict_rheobase_book": {"reader_anchor": "numbers"},
                      "rheobase_book": {"reader_anchor": "numbers", "requires": ["instrument:overlay"]},
                      "shifted_zero": {"reader_anchor": "zero"}, "verify": {"reader_anchor": "reference"}},
               deferred=[{"after": "rheobase_book", "requires": ["runner:reference"], "step": ref_step,
                          "why": "reference conditions need CheckContext; bionet-book-check grades lessons with check() without reference data (NEEDS U47-1)."}],
               note="L-ch4 (book.hh_book), L-stim (book.stim_step) and L-lessonfmt (difference conditions) have merged; only display instruments and the MATLAB-reference condition wait.")
    WG = {"w_limit": {"kind": "explorer", "title": "α_m near V' = 25 mV",
                      "caption": "The formula reads 0/0 at 25 mV, yet the curve passes smoothly through 1.",
                      "vars": [{"name": "vp", "label": "V'", "unit": "mV", "min": 20, "max": 30, "step": 0.01, "value": 24}],
                      "outputs": [{"name": "am", "label": "α_m by the formula", "unit": "1/ms", "expr": "(25-vp)/(10*(exp((25-vp)/10)-1))", "digits": 4}],
                      "plot": {"type": "line", "x": {"var": "vp", "from": 20, "to": 30, "n": 200}, "series": [{"label": "α_m", "expr": "(25-vp)/(10*(exp((25-vp)/10)-1))"}]}},
          "w_leapfrog": {"kind": "stepper", "algorithm": "leapfrog", "title": "Half steps and whole steps",
                         "caption": "Gates move at half steps, the voltage at whole steps.",
                         "data": {"dt": 0.02, "n": 10, "v0": -65.0, "gate0": 0.0529}}}
    R = """
# Simulating HH step by step

## The recipe {#recipe}
Section 4.4 of the book gives a complete program (Figs 4.8–4.9). Each time step does four things:
1. **Rates.** From the voltage, compute α and β for m, h and n (eqs 4.14–4.15).
2. **Gates.** Move each gate toward its target with the exponential update x ← x∞ + (x − x∞) e^(−Δt/τ_x), the method of Unit 2.
3. **Conductances.** G_Na = Ḡ_Na m³h and G_K = Ḡ_K n⁴, then σ₁ and σ₂.
4. **Voltage.** Move V toward V∞ = (σ₂ + I)/σ₁ with τ_v = C_m/σ₁.

:::code lang=python
# The book's scheme, rewritten for BioNet (per cm^2: uF, mS, uA, mV; rates in 1/ms).
from math import exp

def rates(vp):                       # vp = V - V_rest
    am = 1.0 if abs(vp - 25) < 1e-5 else (25 - vp) / (10 * (exp((25 - vp) / 10) - 1))
    an = 0.1 if abs(vp - 10) < 1e-5 else (10 - vp) / (100 * (exp((10 - vp) / 10) - 1))
    ah, bm = 0.07 * exp(-vp / 20), 4 * exp(-vp / 18)
    bh, bn = 1 / (exp((30 - vp) / 10) + 1), 0.125 * exp(-vp / 80)
    return (am, bm), (ah, bh), (an, bn)

def relax(x, a, b, dt):              # exponential Euler toward x_inf
    x_inf, tau = a / (a + b), 1 / (a + b)
    return x_inf + (x - x_inf) * exp(-dt / tau)

def step(V, m, h, n, i_inj, dt=0.02):
    gna, gk = 120 * m**3 * h, 36 * n**4
    s1 = gna + gk + 0.3
    s2 = gna * 50 + gk * (-77) + 0.3 * (-54.387)
    v_inf, tau_v = (s2 + i_inj) / s1, 1 / s1
    V = v_inf + (V - v_inf) * exp(-dt / tau_v)        # voltage first ...
    (am, bm), (ah, bh), (an, bn) = rates(V + 65)      # ... then the gates
    return V, relax(m, am, bm, dt), relax(h, ah, bh, dt), relax(n, an, bn, dt)
:::

The exponential update is exact if the target stays put during the step. It does not, but with Δt = 0.02 ms it barely moves.

## Dividing zero by zero {#limits}
Look at α_m at V′ = 25 mV: the formula becomes 0/0. The function is perfectly smooth there, so its value is the limit, which L'Hôpital's rule gives as 1.0. A program must catch this point. The same happens to α_n at V′ = 10 mV, where the limit is 0.1.

{{widget w_limit}}

:::erratum page=138
In Figure 4.8, line 9 sets α_n to 1.0 at V′ = 10 mV. The limit of eq 4.14c there is 0.1 (line 7 is right for α_m). The MATLAB listing of Figure 4.11 has no special case at all, and BioNet's `book.hh_book` uses 0.1.
:::

## Leapfrog {#stagger}
The book updates the gates half a step ahead of the voltage: gates at Δt/2, 3Δt/2, …, voltage at Δt, 2Δt, … Each quantity is updated using the other at the midpoint of its step. This leapfrog keeps the method accurate to second order in Δt at no extra cost (p. 138, after Dayan and Abbott).

{{widget w_leapfrog}}

## Two methods, one spike {#compare}
BioNet's `bionet.hh` uses a different integrator: the classical Runge-Kutta method (RK4). Give both the book's pulse, 10 nA for 0.1 ms. Their peaks differ by about a hundredth of a millivolt.

## The book's numbers {#numbers}
With `book.hh_book` you are running the book's own scheme. A steady 230 pA (2.3 µA/cm²) fires one spike at 7.24 ms; 630 pA (6.3 µA/cm²) fires six spikes in 100 ms, the first at 2.56 ms. These are the numbers of Figure 4.10 and of the MATLAB reference in Figure 4.11.

{{figure 4.10}}

## Hodgkin and Huxley's zero {#zero}
In 1952 voltages were measured from rest, so rest was 0 mV. Adding 65 mV to E_Na, E_K, E_leak and V_r converts the book's program to their convention.

## Why a reference implementation? {#reference}
:::quote page=141 words=13
it can alternatively be used to confirm the correctness of some other implementation.
:::
Run both programs on the same input and compare the traces point by point. Any difference beyond rounding means a bug in one of them. BioNet's harness does exactly this for `book.hh_book` against Figure 4.11.

:::further
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
:::

:::book pages=133-143
Read along: Maida, *Brain Simulation*, §4.3.5, §4.4 (Figs 4.8–4.9) and §4.7.1 (Figs 4.11–4.12), pp. 133–143.
:::
"""
    write_lesson(U, slug, L, E, R, WG)


# ---------------------------------------------------------------- t04_07
def t04_07():
    slug = "t04_07_fi_type2"
    LIF = "bionet.lif"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("h620", HH, [("i_e", 620)]), pop("h630", HH, [("i_e", 630)]), pop("h1890", HH, [("i_e", 1890)]),
        pop("lif_190", LIF, [("i_e", 190)])], "projs": []}
    rec = {"duration_ms": 1000.0, "probes": [probe("h620", "v"), probe("h630", "v"), probe("h1890", "v"), probe("lif_190", "v")]}
    steps = [
        narrative("fi_intro", "How does firing start?",
                  "In Unit 2 the LIF neuron's rate rose smoothly from zero as the current grew. Now we push the Hodgkin-Huxley patch with steady currents.\n\n"
                  "We ask two questions: how much current does it need, and how fast does it fire when it starts?"),
        prediction("predict_onset", "How slowly can it fire?",
                   "We raise the current until the patch fires steadily. At the very first current that works, how fast does it fire?",
                   choice(["About 1 Hz", "About 50 Hz", "About 500 Hz"], 1),
                   "It starts at about 52 Hz. There is no slow firing in between silence and that rate.",
                   observe=[q("mean_rate", "h630", 200, 1000)]),
        checkpoint("onset_jump", "The jump",
                   [c(q("spike_count", "h620", 200, 1000), approx(0, 0)),
                    c(q("spike_count", "h620", 0, 100), approx(P["t04_07.h620_early"], 0)),
                    c(q("mean_rate", "h630", 200, 1000), approx(P["t04_07.h630_rate"], 2.5))],
                   "The patches need i_e = 620 and 630 pA. Reload the lesson to restore them.",
                   "620 pA gives three spikes, then silence. Ten picoamps more give steady firing at about 52 Hz. The book calls this a type II neuron."),
        checkpoint("triple", "Three times the current",
                   [c(q("mean_rate", "h1890", 200, 1000), approx(P["t04_07.h1890_rate"], 3))],
                   "Patch h1890 needs i_e = 1890 pA. Reload the lesson to restore it.",
                   "Three times the current gains only about 60% more rate: 85 Hz instead of 52. The frequency range is narrow. The book rounds it to about 90 Hz."),
        prediction("predict_lif_slow", "And the LIF?",
                   "A LIF cell just above its rheobase (190 pA, rheobase 187.5 pA) fires at...",
                   choice(["About 50 Hz", "Very slowly, about 10 Hz"], 1),
                   "It fires about 10 times per second, and closer to rheobase it would fire even slower.",
                   observe=[q("mean_rate", "lif_190", 200, 1000)]),
        checkpoint("lif_slow", "Type I-like",
                   [c(q("mean_rate", "lif_190", 200, 1000), approx(P["t04_07.lif_rate"], 0.5))],
                   "Population lif_190 needs i_e = 190 pA. Reload the lesson to restore it.",
                   "The interval is 2 + 20 ln(20.2/0.2) ≈ 94.3 ms, so the rate is about 10.6 Hz. In our 0.8-s window that makes 8 spikes, 10 Hz. Move the current closer to 187.5 pA and the rate falls toward zero."),
        reflection("why_type2", "Why the jump?",
                   "Unit 7 explains the jump with a 'Hopf bifurcation'. For now: what would a sudden start at 50 Hz mean for coding weak inputs?",
                   "Inputs below the onset are not coded by rate at all. The neuron stays silent or fires fast, so near threshold it acts more like a switch than a dial."),
    ]
    L = lesson(slug, "Rheobase, repetitive firing and type II neurons",
               "Measure where the Hodgkin-Huxley patch starts to fire steadily and how fast. It jumps from silence to about 52 Hz, a type II neuron, while a LIF cell can fire as slowly as you like.",
               misc("Every neuron can fire arbitrarily slowly if the input is just above threshold.",
                    "The integrate-and-fire neuron of Unit 2 does exactly that: its rate falls smoothly to zero at rheobase.",
                    "The Hodgkin-Huxley axon (type II) jumps straight to about 50-60 Hz; only type I cells such as the LIF can start at an arbitrarily low rate (book p. 141). Honest caveat: many cortical neurons are type I, so both behaviours are real.",
                    "predict_onset and onset_jump show silence at 620 pA and 52 Hz at 630 pA; predict_lif_slow and lif_slow show the LIF firing at 10 Hz just above its rheobase."),
               ["Measure the onset of repetitive firing and its rate.",
                "See the abrupt jump to about 52 Hz and the narrow frequency range.",
                "Compare with the LIF, whose f-I curve starts at 0 Hz.",
                "Name type I and type II excitability."],
               [HH, LIF], [ch4("140-141"), REF_HH], net, rec, steps,
               ["Rheobase: 230 pA gives a single spike.",
                "Steady firing starts near 630 pA, abruptly, at about 52 Hz.",
                "A narrow f-I range with an abrupt start is type II.",
                "The LIF can fire arbitrarily slowly: type I-like."],
               [quiz("The Hodgkin-Huxley patch's lowest steady rate is about...", ["1 Hz", "50 Hz", "500 Hz"], 1,
                     "At 630 pA it fires at about 52 Hz; just below, it does not fire steadily at all."),
                quiz("Type II neurons start firing...", ["At a low rate", "Abruptly, at a finite rate"], 1,
                     "That jump is the signature of type II excitability.")],
               {"items": ["4.11", "4.12"], "figures": ["4.10"], "pages": [140, 141]},
               instruments=[{"kind": "raster", "pops": ["h620", "h630", "h1890", "lif_190"]}])
    sweep_step = checkpoint("fi_sweep", "The whole curve",
                            [], "Reload the lesson to restore the patch.",
                            "The f-I curve is zero up to about 620 pA, then jumps to about 52 Hz and climbs slowly: a type II curve.",
                            sweep={"pop": "h630", "name": "i_e", "range": {"from": 0, "to": 2000, "n": 41},
                                   "y": xq("mean_rate", "h630", (200, 1000)), "label": "f-I curve",
                                   "conditions": [{"kind": "y_at", "x": 600, "test": approx(0, 0)},
                                                  {"kind": "first_above", "level": 0.5, "test": approx(P["t04_07.sweep_first_above"], 0.1)},
                                                  {"kind": "y_at", "x": P["t04_07.sweep_first_above"], "test": ge(45)},
                                                  {"kind": "slope", "x_from": 700, "x_to": 2000, "test": gt(0)}]},
                            instruments=[{"kind": "sweep_curve", "overlays": [{"csv": "book/reference/out/hh_fi_curve.csv", "x_col": "i_uA_cm2", "y_col": "rate_hz", "label": "book scheme (x in µA/cm²)"}]}])
    E = extras(slug, "R0j", ["t04_04_hh_circuit", "t02_07_isi_fi"], ["4.5"], [140, 141], figures=["4.10"],
               steps={"fi_intro": {"reader_anchor": "rheobase"}, "predict_onset": {"reader_anchor": "onset"}, "onset_jump": {"reader_anchor": "onset"},
                      "triple": {"reader_anchor": "range"}, "predict_lif_slow": {"reader_anchor": "lif"},
                      "lif_slow": {"reader_anchor": "lif"}, "why_type2": {"reader_anchor": "why"}},
               deferred=[{"after": "lif_slow", "requires": ["runner:sweep", "instrument:sweep_curve"], "step": sweep_step,
                          "why": "bionet-book-check does not execute sweeps in lessons yet (NEEDS U47-1); the f-I panel waits for L-instruments."}])
    R = """
# Rheobase, repetitive firing and type II neurons

## Rheobase {#rheobase}
The smallest steady current that fires a neuron at all is its **rheobase**. For the book's squid patch it is about 2.3 µA/cm², 230 pA in BioNet. The patch fires one spike right after the current switches on and then stays quiet (Fig 4.10a).

## How slowly can it fire? {#onset}
Raise the current further. Up to about 620 pA the patch still fires only a few spikes at the start, then stops. At 630 pA it suddenly fires forever, at about 52 Hz. Ten picoamps separate silence from 52 spikes per second.

{{figure 4.10}}

:::erratum page=141
The book counts "about 6 spikes over 100 milliseconds" and concludes a lowest rate of 60 Hz. Six spikes in 100 ms include the first spike at 2.6 ms; the intervals are 19 ms, so the steady rate is about 52 Hz. The book's own reference program gives the same six spikes.
:::

## A narrow range {#range}
Triple the current to 1890 pA and the rate rises only to about 85 Hz (the book says about 90 Hz). Big changes in input, small changes in rate. The book calls a neuron with this behaviour **type II**.

:::quote page=141 words=19
This neuron is known as a type II neuron because its biologically observed range of firing frequencies is low
:::

## The LIF is different {#lif}
The leaky integrate-and-fire neuron of Unit 2 behaves the other way. Just above its rheobase (187.5 pA) it charges slowly toward threshold, and the interval

$$ T = t_{ref} + \\tau \\ln\\frac{RI - (V_{reset} - V_{rest})}{RI - (V_{th} - V_{rest})} $$

grows without bound as RI approaches the threshold distance. At 190 pA it fires about 10 times per second; closer to rheobase it fires even slower. Neurons whose rate starts from zero are called **type I**.

## Why does it matter? {#why}
A type II neuron near threshold is a switch: silent, or fast. Weak inputs are not coded by its rate. Unit 7 explains the jump: the resting state loses stability in a Hopf bifurcation, and a large oscillation with a finite frequency takes over.

:::book pages=140-141
Read along: Maida, *Brain Simulation*, §4.5, pp. 140–141, Figure 4.10.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t04_08
def t04_08():
    slug = "t04_08_hh_review"
    LIF, IZ = "bionet.lif", "bionet.izhikevich"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("lif", LIF, [("i_e", 300)]),
        pop("izh", IZ, [("a", 0.02), ("b", 0.2), ("c", -65), ("d", 8), ("c_m", 100), ("i_e", 1000)]),
        pop("hh", HH, [("i_e", 700)])], "projs": []}
    rec = {"duration_ms": 500.0, "probes": [probe("lif", "v"), probe("izh", "v"), probe("hh", "v")]}
    steps = [
        narrative("review_intro", "Three models, one input",
                  "You have met three point-neuron models: integrate-and-fire, Izhikevich and Hodgkin-Huxley. Here they run side by side.\n\n"
                  "Each gets a steady input that makes it fire. Compare how each one draws a spike."),
        prediction("predict_rank", "Which looks most like a real spike?",
                   "Three models get a steady input: a LIF cell, an Izhikevich regular-spiking cell and a Hodgkin-Huxley patch. Whose voltage trace looks most like a real spike?",
                   choice(["The LIF", "The Izhikevich cell", "The Hodgkin-Huxley patch"], 2),
                   "Only Hodgkin-Huxley draws the whole waveform: upstroke, peak, downstroke and after-hyperpolarisation.",
                   observe=[q("v_max", "lif", 100, 500), q("v_max", "izh", 100, 500), q("v_max", "hh", 100, 500)]),
        checkpoint("three_models", "Side by side",
                   [c(q("v_max", "lif", 100, 500), between(*P["t04_08.lif_band"])),
                    c(q("v_max", "izh", 100, 500), between(*P["t04_08.izh_band"])),
                    c(q("v_max", "hh", 100, 500), between(*P["t04_08.hh_band"])),
                    c(q("spike_count", "lif", 0, 500), gt(5)), c(q("spike_count", "izh", 0, 500), gt(5)),
                    c(q("spike_count", "hh", 0, 500), gt(5))],
                   "The three cells need i_e = 300, 1000 and 700 pA. Reload the lesson to restore them.",
                   "The LIF trace never rises above its threshold, -50 mV: its spikes exist only as events. The Izhikevich cell climbs to its cut-off and is reset, so the recorded trace peaks below 30 mV. The Hodgkin-Huxley patch builds the full spike, peaking near +31 mV in steady firing."),
        narrative("costs", "What each costs",
                  "Per neuron and millisecond, Izhikevich estimates: LIF about 5 operations, his model about 13, Hodgkin-Huxley about 1200.\n\n"
                  "BioNet's performance panel shows the real cost on your machine. Watch ns per neuron-step while each model runs. The numbers vary from machine to machine."),
        narrative("reading", "Further reading",
                  "For more on channels, the book recommends Hille's classic book. For the physics, Hobbie and Koch.\n\n"
                  "For the history of how Hodgkin and Huxley reasoned, Schiff. Dayan and Abbott describe the numerical method you used."),
        reflection("choose", "Choose a model",
                   "Pick a model for each task. (1) A million-neuron network of regular cells. (2) Testing a drug that blocks sodium channels. (3) Bursting cells in a cortical rhythm.",
                   "(1) LIF, because it is cheapest. (2) Hodgkin-Huxley, because it has a sodium conductance to block. (3) Izhikevich, which bursts cheaply with the right parameters."),
    ]
    L = lesson(slug, "Review: IF, Izhikevich and HH side by side",
               "Run the three point-neuron models of this course side by side. Compare how they make a spike, how fast they fire and what they cost, and pick the right model for a task.",
               misc("The most detailed model is always the best.",
                    "More detail sounds like more truth, and the Hodgkin-Huxley model won a Nobel Prize.",
                    "The right model depends on the question. Detail costs computer time and adds parameters you may not know. Honest caveat: when the question is about channels, nothing simpler will do.",
                    "three_models shows that each model captures different parts of the spike; costs and choose make the price of detail explicit."),
               ["Compare the three point-neuron models on mechanism, f-I shape and cost.",
                "Pick a model for a given task."],
               [LIF, IZ, HH], [ch4("141"), MAIDA + " Chapter 2, p. 69.", "Izhikevich EM (2004) Which model to use for cortical spiking neurons? IEEE Trans Neural Netw 15:1063-1070.", REF_HILLE],
               net, rec, steps,
               ["LIF: cheap, keeps spike timing only.",
                "Izhikevich: cheap, rich firing patterns, fitted parameters.",
                "Hodgkin-Huxley: mechanistic and expensive.",
                "Choose the simplest model that answers your question."],
               [quiz("Which model can show the effect of a sodium-channel blocker directly?", ["The LIF", "Hodgkin-Huxley"], 1,
                     "Only Hodgkin-Huxley has a sodium conductance whose value you can lower."),
                quiz("Roughly how much more expensive is Hodgkin-Huxley than LIF per step?", ["2 times", "200 times"], 1,
                     "About 1200 against 5 operations per millisecond, a factor of a few hundred.")],
               {"items": ["4.5"], "pages": [69, 141]},
               instruments=[{"kind": "trace", "title": "Three models", "traces": [{"pop": p, "state": "v"} for p in ("lif", "izh", "hh")]}])
    E = extras(slug, "R0j", ["t04_07_fi_type2", "t02_10_izhikevich_model"], ["4.6", "2.4.3"], [69, 141],
               steps={"review_intro": {"reader_anchor": "side-by-side"}, "predict_rank": {"reader_anchor": "side-by-side"}, "three_models": {"reader_anchor": "side-by-side"},
                      "costs": {"reader_anchor": "costs"}, "reading": {"reader_anchor": "reading"}, "choose": {"reader_anchor": "choose"}},
               labs=["12_book_ch4_hh"])
    R = """
# Review: IF, Izhikevich and HH side by side

## Three ways to make a spike {#side-by-side}
You now know three point-neuron models.

- **Integrate-and-fire:** one equation plus a threshold rule and reset. It starts firing at rheobase at any low rate.
- **Izhikevich:** two equations; a quadratic upswing is cut off and reset. Its onset depends on the parameters (type I for the RS cell).
- **Hodgkin-Huxley:** four equations; sodium and potassium channels make the spike. It starts abruptly at about 52 Hz (type II), and its parameters can be measured in a lab.

Run them together with steady inputs. The LIF trace never goes above −50 mV; its spikes are only events in the raster. The Izhikevich cell climbs to its cut-off at 30 mV and is reset in the same step, so the recorded trace peaks lower. Only Hodgkin-Huxley draws the whole waveform. Its first spike from rest peaks near +40 mV; later spikes start from the after-hyperpolarisation, with some sodium channels still inactivated, and peak near +31 mV.

## What each costs {#costs}
Izhikevich (2004) counted operations per neuron and millisecond: about 5 for a LIF cell, 13 for his model, about 1200 for Hodgkin-Huxley. The book quotes these numbers when it introduces the Izhikevich model (p. 69). BioNet's performance panel shows the real cost on your computer, in nanoseconds per neuron-step.

## Further reading {#reading}
The book's annotated bibliography (§4.6) points to these works. Sterratt et al. explain the physics of diffusion and drift. Hille is the classic book on channels. Hobbie and Koch stress the physics, and Schiff retraces how Hodgkin and Huxley reasoned.

:::further
- Sterratt D, Graham B, Gillies A, Willshaw D (2011) Principles of Computational Modelling in Neuroscience.
- Hille B (2001) Ion Channels of Excitable Membranes.
- Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology.
- Hobbie RK (1997) Intermediate Physics for Medicine and Biology.
- Koch C (1999) Biophysics of Computation.
- Schiff SJ (2012) Neural Control Engineering.
- Gerstner W, Kistler WM (2002) Spiking Neuron Models.
- Wilson HR (1999) Spikes, Decisions, and Actions.
- Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve.
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
:::

## Choose a model {#choose}
There is no best model, only a best model for a question. A million cells in a network: the cheapest that keeps timing. A drug that blocks sodium channels: a model with a sodium conductance. Bursting cells in a rhythm: a cheap model with rich patterns.

For more practice, open the lab lesson *The squid axon: why firing starts at 52 Hz, never lower* (`lessons/12_book_ch4_hh`).

:::book pages=141
Read along: Maida, *Brain Simulation*, §4.6, p. 141, and §2.4.3, p. 69.
:::
"""
    write_lesson(U, slug, L, E, R)


ALL = [t04_01, t04_02, t04_03, t04_04, t04_05, t04_06, t04_07, t04_08]

if __name__ == "__main__":
    for f in ALL:
        f()
