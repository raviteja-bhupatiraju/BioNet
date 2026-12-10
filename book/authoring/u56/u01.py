from lib import *

U = "u01_brain_as_computer"
CH1 = BOOK + ", chapter 1 (The Brain as Computer)"

# ---------------------------------------------------------------- t01_01
def t01_01():
    lid = "t01_01_computing_element"
    network = net([pop("patch_a", "bionet.hh", i_e=700.0), pop("patch_b", "bionet.hh", i_e=1000.0)], dt=0.025)
    record = {"duration_ms": 100.0, "probes": [probe("patch_a"), probe("patch_b")]}
    vis = [("patch_a", "i_e"), ("patch_b", "i_e")]
    insts = [inst_trace(tr("patch_a"), tr("patch_b"), title="Membrane voltage"), inst_raster("patch_a", "patch_b")]
    steps = [
        narrative("parts", "Three parts of a neuron",
                  "A neuron has three main parts. Dendrites collect input from other cells. "
                  "The cell body, or soma, adds that input up. The axon carries the answer far away. "
                  "The spot where the axon leaves the soma is the trigger zone."),
        narrative("numbers", "How many?",
                  "An adult human brain has about 86 billion neurons. About 16 billion of them sit in the cerebral cortex. "
                  "Each one talks to thousands of others. A cell body is only 10 to 20 micrometres wide. "
                  "Yet one axon can reach a metre long."),
        predict_choice("predict_spike_size", "Stronger push, bigger spike?",
                       "Here is a small patch of nerve membrane. Patch A gets a steady push of 700 pA. "
                       "Patch B gets 1000 pA. Will each spike of patch B be taller?",
                       ["Yes, much taller.", "Almost the same height, but more of them.", "Patch B will not fire at all."], 1,
                       "Look at the traces. Spike for spike, the peaks of the two patches differ by less than 1 mV. "
                       "The stronger push adds one spike in 100 ms and shortens the gaps. The size stays; the timing carries the message.",
                       observe=[q("v_max", "patch_a", 0, 100), q("v_max", "patch_b", 0, 100),
                                q("spike_count", "patch_a", 0, 100), q("spike_count", "patch_b", 0, 100)],
                       controls=controls(vis), instruments=insts),
        checkpoint("all_or_none", "The same spike, again and again",
                   [cond(q("v_max", "patch_a", 0, 10), between(39.0, 40.3)),
                    cond(q("v_max", "patch_b", 0, 10), between(39.6, 40.9)),
                    cond(q("v_max", "patch_a", 50, 100), between(30.0, 31.3)),
                    cond(q("v_max", "patch_b", 50, 100), between(29.8, 31.1)),
                    cond(q("spike_count", "patch_a", 0, 100), approx(6, 0)),
                    cond(q("spike_count", "patch_b", 0, 100), approx(7, 0))],
                   "The first spike of each patch should peak near +40 mV and the later ones near +31 mV. Patch A fires 6 times and patch B 7 times in 100 ms.",
                   "Each spike shoots up and falls back within about 2 ms. The book shows such a pulse in Fig. 1.1. "
                   "The very first spike starts from rest and peaks near +40 mV. Every later spike peaks near +31 mV in both patches. "
                   "Raising the input from 700 to 1000 pA changed the count, not the height.",
                   controls=controls(vis), instruments=insts,
                   extra_conditions=[xdiff(xq("trace_max", "patch_a", 50, 100), xq("trace_max", "patch_b", 50, 100), between(-1, 1))]),
        manipulation("below_threshold", "Too weak to fire",
                     "Set the push on patch A to 200 pA and run again. What happens now?",
                     [expect("patch_a", "i_e", 200, 1)],
                     [cond(q("spike_count", "patch_a", 0, 100), le(0)),
                      cond(q("v_max", "patch_a", 0, 100), between(-61, -59))],
                     "Below a threshold the membrane only bends a little. It bumps up to -60 mV and settles near -63.5 mV. "
                     "Above the threshold, the full spike appears. There is no half-spike.",
                     controls=controls(vis, [pctl("patch_a", "i_e", 0, 1000, 10)]), instruments=insts,
                     extra_conditions=[xcond(xq("trace_last", "patch_a", 90, 100), between(-64.1, -62.9))]),
        narrative("trigger_zone", "Where the decision happens",
                  "Inputs spread from the dendrites to the soma. If the voltage at the trigger zone gets high enough, a spike starts. "
                  "It runs down the axon without shrinking. Where the axon branches, every branch gets a full copy."),
        reflection("why_rate", "Why does the message live in timing?",
                   "If every spike looks the same, how can a neuron say 'a little' or 'a lot'?",
                   "By how often and exactly when it fires. A stronger input gives more spikes per second, or earlier spikes. "
                   "The spike itself is just a standard pulse."),
    ]
    L = lesson(lid, "The neuron and its all-or-none spike",
               "Meet the neuron: dendrites, soma, axon and trigger zone. Then push a patch of membrane with two "
               "currents and see that its spikes keep the same height while their number changes.",
               ["A bigger input makes a bigger spike.",
                "In most physical systems a harder push gives a bigger response, and analog electronics work that way.",
                "In a given neuron the action potential has nearly the same shape and height every time (Maida pp. 12, 18, 38; "
                "Adrian 1928). Input strength changes how often and when the cell fires. Honest caveat: amplitude does vary a "
                "little. In the model the first spike from rest peaks about 9 mV higher than the spikes of the steady train, "
                "real cells show similar effects in fast bursts, and the Hodgkin-Huxley patch used here is a squid-axon model.",
                "In predict_spike_size and all_or_none the learner sees matching peaks at 700 and 1000 pA (40 vs 40 mV for "
                "the first spike, 31 vs 31 mV later) while the count rises from 6 to 7; below_threshold shows there is no half-spike."],
               ["Name dendrites, soma, axon and trigger zone and say what each does.",
                "Describe the action potential as a brief, stereotyped voltage pulse.",
                "Explain that information is carried by spike rate and timing, not spike size."],
               ["bionet.hh"],
               [CH1 + ", section 1.1, pp. 11-14, and 'The neural code', p. 38.",
                "Adrian ED (1928) The Basis of Sensation. Norton.",
                "Hodgkin AL, Huxley AF (1952) J Physiol 117:500-544."],
               network, record, steps,
               ["A neuron collects input in its dendrites, adds it up in the soma and sends spikes down its axon.",
                "A spike is a brief pulse of about +40 mV that looks the same every time.",
                "A stronger input changes how often the cell fires, not how big the spike is."],
               [quiz("Which part of a neuron sends the spike on to other cells?", ["The dendrite", "The axon", "The nucleus"], 1,
                     "The axon carries the spike away from the soma to other cells."),
                quiz("Raising the input from 700 to 1000 pA mostly changes...", ["the spike height", "the spike rate", "the resting voltage"], 1,
                     "The peaks stayed near +40 mV; the number of spikes in 100 ms went up.")],
               engine="julia", book={"figures": ["1.1", "1.2", "1.4"], "pages": [11, 14]},
               layout={"patch_a": [0.0, 0.0], "patch_b": [0.0, 120.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_02
def lif_d(**kw):
    p = dict(LIF_DEFAULTS)
    p.update(kw)
    return p


def t01_02():
    lid = "t01_02_synapse_dale"
    network = net([lif("sender", 10, **lif_d(i_e=250.0)), lif("listener_e", 1, **lif_d()), lif("listener_i", 1, **lif_d())],
                  [proj("sender_to_e", "sender", "listener_e", "bionet.exp_cond", 1.0, 1.0, tau_syn=5.0, e_rev=0.0),
                   proj("sender_to_i", "sender", "listener_i", "bionet.exp_cond", 2.0, 1.0, tau_syn=5.0, e_rev=-80.0)])
    record = {"duration_ms": 60.0, "probes": [probe("listener_e"), probe("listener_i")]}
    insts = [inst_trace(tr("listener_e"), tr("listener_i"), title="Listener voltages"), inst_raster("sender")]
    steps = [
        narrative("cleft", "A gap, not a wire",
                  "Neurons do not touch. A gap about 20 nanometres wide separates them. This gap is the synaptic cleft. "
                  "A spike arriving at the end of an axon lets calcium in. Tiny bags of a chemical then empty into the gap. "
                  "The chemical crosses and opens channels in the next cell."),
        predict_choice("predict_sign", "Up or down?",
                       "Ten sender cells fire at the same moment onto two listeners. One synapse type pulls the voltage toward 0 mV. "
                       "The other pulls it toward -80 mV. Both listeners rest at -65 mV. What happens to each?",
                       ["Both go up.", "The 0 mV one goes up, the -80 mV one goes down.", "Both go down."], 1,
                       "A synapse pulls the voltage toward its own battery, its reversal potential. "
                       "Above rest means excitatory. Below rest means inhibitory.",
                       observe=[q("v_max", "listener_e", 28.75, 60), q("v_max", "listener_i", 35, 42)], instruments=insts),
        checkpoint("epsp_ipsp", "Measure both",
                   [cond(q("v_max", "listener_e", 0, 28.75), approx(-65.0, 0.01)),
                    cond(q("v_max", "listener_e", 28.75, 60), approx(-57.339, 0.05)),
                    cond(q("v_max", "listener_i", 28.75, 60), lt(-65.0)),
                    cond(q("v_max", "listener_i", 35, 42), approx(-68.059, 0.05))],
                   "The excitatory listener should peak near -57.3 mV. The inhibitory one should dip below -65 mV.",
                   "The excitatory listener rose by 7.7 mV. This bump is an excitatory postsynaptic potential (EPSP). "
                   "The inhibitory listener fell by about 3.3 mV, an IPSP. Even ten synapses together stay below the -50 mV threshold.",
                   instruments=insts, extra_conditions=[xcond(xq("trace_min", "listener_i", 28.75, 60), approx(-68.284, 0.05))]),
        narrative("dale", "Dale's law",
                  "A neuron releases the same chemical at all its endings. So all its outgoing synapses are excitatory, or all are inhibitory. "
                  "This rule is called Dale's law. It is why we can speak of excitatory and inhibitory neurons."),
        predict_choice("predict_learning_sign", "Can learning flip it?",
                       "Learning makes synapses stronger or weaker. Can learning turn an excitatory synapse into an inhibitory one?",
                       ["Yes, the weight can go negative.", "No, the strength can shrink toward zero but keeps its sign."], 1,
                       "Right. The book stresses this point (p. 16). Many artificial networks let weights change sign. Real synapses do not. "
                       "In BioNet a conductance weight can never be negative.",
                       observe=[q("v_max", "listener_e", 28.75, 60)], instruments=insts),
        manipulation("weaker_not_negative", "Turn it down to zero",
                     "Lower the strength of each excitatory synapse to 0 nS and run. Can you make it go below zero?",
                     [],
                     [cond(q("v_max", "listener_e", 0, 60), approx(-65.0, 0.01))],
                     "At 0 nS the listener does not move at all. The control stops at zero. A weaker synapse is still excitatory, just silent.",
                     instruments=insts,
                     controls={"proj_visible": [{"proj": "sender_to_e", "name": "weight"}],
                               "proj_changeable": [{"proj": "sender_to_e", "name": "weight", "min": 0.0, "max": 5.0, "step": 0.1}]},
                     expect_proj=[{"proj": "sender_to_e", "name": "weight", "value": 0.0, "tol": 0.01}]),
        narrative("ltp_ltd_preview", "Strength can change",
                  "Some synapses get stronger with use. This is long-term potentiation, LTP. Others get weaker: long-term depression, LTD. "
                  "A famous model, the BCM rule, uses a sliding threshold to keep this stable. Unit 3 returns to it."),
        reflection("ann_vs_brain", "Compare",
                   "Name one way a real synapse differs from a weight in an artificial network.",
                   "It cannot change sign. It works by opening channels that pull the voltage toward a reversal potential. "
                   "So its effect also depends on the cell's present voltage."),
    ]
    L = lesson(lid, "Synapses: excite or inhibit, never both",
               "See how a chemical synapse crosses the gap between cells. Fire ten senders onto two listeners and watch one "
               "synapse type push the voltage up and the other pull it down. Then meet Dale's law.",
               ["A learning rule can turn an excitatory synapse into an inhibitory one, like a negative weight in an artificial network.",
                "Artificial neural networks routinely let weights change sign, and textbooks draw synapses as plus or minus weights.",
                "A biological synapse keeps its sign: its reversal potential is set by which channels it opens, and Dale's law makes all "
                "outputs of one neuron the same type (Maida pp. 16, 77). Learning changes the strength only. Honest caveat: some neurons "
                "co-release more than one transmitter, and a synapse's effect depends on the membrane voltage.",
                "In epsp_ipsp the learner measures an upward EPSP and a downward IPSP from the same senders; in predict_learning_sign "
                "and weaker_not_negative the strength goes to zero but no further."],
               ["Describe chemical transmission across a 20 nm cleft.",
                "Tell an excitatory from an inhibitory synapse by what it does to the voltage.",
                "State Dale's law and that synapses never change sign."],
               ["bionet.lif", "bionet.exp_cond"],
               [CH1 + ", section 1.1.1, pp. 14-17.",
                "Abbott LF, Nelson SB (2000) Synaptic plasticity: taming the beast. Nat Neurosci 3:1178-1183.",
                "Bienenstock EL, Cooper LN, Munro PW (1982) J Neurosci 2:32-48."],
               network, record, steps,
               ["Chemical synapses cross a gap of about 20 nm.",
                "The reversal potential sets the sign: above rest excites, below rest inhibits.",
                "Dale's law: one neuron's outgoing synapses are all of one type.",
                "Learning can change a synapse's strength, never its sign."],
               [quiz("A synapse with reversal potential -80 mV on a cell resting at -65 mV is...", ["excitatory", "inhibitory", "neither"], 1,
                     "It pulls the voltage down, below rest, so it inhibits."),
                quiz("Dale's law says that one neuron's outgoing synapses are...", ["all the same type", "random", "half and half"], 0,
                     "A neuron releases the same transmitter at all its endings.")],
               book={"figures": ["1.3", "1.16"], "pages": [14, 17]},
               layout={"sender": [0.0, 60.0], "listener_e": [200.0, 0.0], "listener_i": [200.0, 120.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_03
def t01_03():
    lid = "t01_03_speed_limits"
    network = net([lif("cell_a", 1, **lif_d(c_m=25.0, i_e=5000.0)),
                   pop("single", "bionet.poisson", 1, rate=0.05), pop("crowd", "bionet.poisson", 100, rate=0.05)])
    record = {"duration_ms": 1000.0, "probes": [probe("cell_a")]}
    steps = [
        narrative("slow_parts", "Slow parts",
                  "A computer chip switches in about a billionth of a second. A spike lasts about 1 ms, a million times longer. "
                  "After a spike, a neuron cannot fire again for 1 to 2 ms. This rest time is the refractory period. "
                  "Axons also conduct slowly, at 1 to 100 metres per second."),
        predict_num("predict_ceiling", "The speed limit",
                    "Cell A gets an enormous input. After each spike it must rest for 2 ms. What is the highest rate it could ever reach, in spikes per second?",
                    500, 50, "Hz",
                    "At most one spike every 2 ms. That is 1/0.002 s = 500 spikes per second.",
                    observe=[q("mean_rate", "cell_a", 200, 1000)],
                    controls=controls([("cell_a", "t_ref"), ("cell_a", "i_e")]),
                    instruments=[inst_raster("cell_a"), inst_trace(tr("cell_a"))]),
        checkpoint("ceiling", "Close to, never above",
                   [cond(q("mean_rate", "cell_a", 200, 1000), approx(455.0, 3)),
                    cond(q("mean_rate", "cell_a", 200, 1000), lt(500))],
                   "Cell A should fire about 455 times per second, just under the 500 Hz ceiling.",
                   "455 Hz. Each cycle is 2 ms of rest plus a tiny climb back to threshold, 2.2 ms in all. "
                   "The cell gets close to 500 Hz but never passes it.",
                   controls=controls([("cell_a", "t_ref"), ("cell_a", "i_e")]),
                   instruments=[inst_raster("cell_a"), inst_trace(tr("cell_a"))]),
        challenge("move_ceiling", "Move the ceiling",
                  "Make cell A fire between 180 and 200 spikes per second. Change only its refractory period.",
                  [cond(q("mean_rate", "cell_a", 200, 1000), between(180, 200))],
                  ["The ceiling is about 1/t_ref.", "A 5 ms rest allows at most 200 spikes per second."],
                  "With t_ref = 5 ms the cell reaches 192.5 Hz, just under its new 200 Hz ceiling. "
                  "Real cortical neurons usually stay at 50 to 100 Hz.",
                  controls=controls([("cell_a", "i_e")], [pctl("cell_a", "t_ref", 0.5, 10, 0.5)]),
                  solution=[pset("cell_a", "t_ref", 5.0)], instruments=[inst_raster("cell_a")]),
        predict_num("predict_reading_time", "How long to read a rate?",
                    "A neuron fires at random, 50 times per second on average. You may listen for only 20 ms. How many spikes do you expect to hear?",
                    1, 0.5, "spikes",
                    "About one spike. One spike cannot tell 40 Hz from 60 Hz. Listening to one cell, you need hundreds of ms.",
                    observe=[q("spike_count", "single", 0, 20), q("mean_rate", "single", 0, 20), q("mean_rate", "crowd", 0, 20)],
                    instruments=[inst_raster("single", "crowd")]),
        checkpoint("crowd_reads_fast", "A crowd answers quickly",
                   [cond(q("mean_rate", "crowd", 0, 20), between(36, 64)),
                    cond(q("mean_rate", "single", 0, 1000), between(35, 65))],
                   "The crowd's rate in the first 20 ms should be near 50 Hz. One cell needs a whole second to come that close.",
                   "100 neurons heard for 20 ms give about 100 spikes. That is enough for a good estimate. "
                   "One neuron needs a whole second for the same accuracy. This is the book's argument for massive parallelism (p. 18).",
                   instruments=[inst_raster("single", "crowd"), {"kind": "rate", "pops": ["crowd"], "bin_ms": 20.0}]),
        narrative("threshold_unit", "The first neuron model",
                  "In 1943 Warren McCulloch and Walter Pitts described a neuron as a threshold unit. Add up weighted inputs. "
                  "If the sum passes a threshold, output 1, else 0. The rest of this course adds time, voltage and biology to that idea."),
        reflection("hundred_steps", "The 100-step puzzle",
                   "You can recognise a scene in about 300 ms. A neuron needs roughly 1 to 10 ms per step. What does that say about how the brain computes?",
                   "There is time for only about a hundred steps in a row. So the brain must work massively in parallel. "
                   "It uses populations or precise timing, not long serial programs."),
    ]
    L = lesson(lid, "A slow computer: refractory ceiling and rate reading",
               "Neurons are slow parts. Measure the speed limit that the refractory period puts on firing, move it, and see why "
               "a crowd of neurons can report a rate far faster than a single cell.",
               ["Give a neuron enough input and it fires as fast as you like.",
                "In the integrate-and-fire picture a bigger current means a faster climb, so the rate seems to grow without end.",
                "The refractory period puts a hard ceiling at 1/t_ref, 500 Hz for 2 ms; real cells sustain only 50-100 Hz (Maida "
                "pp. 17-18). Honest caveat: in real neurons the ceiling comes from sodium channel recovery, which the model "
                "replaces with a fixed dead time.",
                "In ceiling the learner sees 455 Hz under 5000 pA, never above 500 Hz; move_ceiling moves the ceiling with t_ref."],
               ["Explain why the refractory period sets a ceiling of 1/t_ref.",
                "Measure the ceiling and move it.",
                "Explain why reading a rate from one neuron takes long and from a population is fast."],
               ["bionet.lif", "bionet.poisson"],
               [CH1 + ", section 1.1.2, pp. 17-18, and 'The nature of neural computation', p. 38.",
                "McCulloch WS, Pitts W (1943) Bull Math Biophys 5:115-133.",
                "Thorpe S, Fize D, Marlot C (1996) Nature 381:520-522."],
               network, record, steps,
               ["The refractory period caps the rate at 1/t_ref.",
                "Reading a rate from one neuron takes hundreds of ms; a population gives it in a few ms.",
                "The brain uses rate codes, population codes and timing codes."],
               [quiz("A refractory period of 2 ms gives a ceiling of...", ["50 Hz", "500 Hz", "5000 Hz"], 1, "1/(2 ms) = 500 per second."),
                quiz("Why does the brain use many neurons for one quantity?", ["To read rates quickly", "To save energy", "Because neurons are fast"], 0,
                     "Many noisy neurons together give a good rate estimate within a few ms.")],
               book={"pages": [17, 18]},
               layout={"cell_a": [0.0, 0.0], "single": [0.0, 120.0], "crowd": [0.0, 240.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_04
def t01_04():
    lid = "t01_04_cortex_map"
    network = net([pop("lgn", "bionet.poisson", 50, rate=0.02), lif("v1", 50, **lif_d(i_e=150.0)), lif("v2", 50, **lif_d(i_e=150.0))],
                  [proj("lgn_to_v1", "lgn", "v1", "bionet.exp_cond", 2.0, 1.0, conn={"FixedInDegree": 20}, tau_syn=5.0, e_rev=0.0),
                   proj("v1_to_v2", "v1", "v2", "bionet.exp_cond", 2.0, 1.0, conn={"FixedInDegree": 20}, tau_syn=5.0, e_rev=0.0)])
    record = {"duration_ms": 1000.0, "probes": [probe("v1"), probe("v2")]}
    insts = [inst_raster("lgn", "v1", "v2"), {"kind": "rate", "pops": ["lgn", "v1", "v2"], "bin_ms": 10.0}]
    steps = [
        narrative("sheets", "Two crumpled sheets",
                  "The cerebral cortex is two sheets of grey matter, one per hemisphere. Each is about 2 to 3 mm thick. "
                  "Together they cover about 2600 square centimetres, a bit more than four sheets of printer paper. "
                  "They are folded into ridges and grooves to fit inside the skull."),
        narrative("areas", "Areas, not lobes",
                  "The big lobes are landmarks, like districts on a map. Around 1909 Korbinian Brodmann found about 50 areas by looking at cells under a microscope. "
                  "Later work showed that areas do different jobs. Area 17, the first visual area, is called V1."),
        narrative("layers", "Six layers",
                  "Neocortex has six layers, numbered from the surface (I) to the deep side (VI). Layer IV is the main input layer. "
                  "Pyramidal cells in the other layers send outputs to different targets. Layer V talks to structures below the cortex."),
        narrative("pyramidal", "The pyramidal neuron",
                  "Most cortical neurons, 70 to 80 percent, are pyramidal cells. Each has one long apical dendrite and several basal ones. "
                  "They are covered with tiny spines. A pyramidal cell receives 5,000 to 10,000 excitatory inputs. "
                  "Its axon is the only way out of a cortical area."),
        predict_choice("predict_feedforward", "Where does input go?",
                       "Area V2 receives a feedforward connection from V1. Which layer of V2 does it enter?",
                       ["Layer I", "Layer IV", "Layer VI"], 1,
                       "Feedforward connections enter layer IV. Feedback connections enter layers I and VI (Fig. 1.9, p. 27).",
                       observe=[q("first_spike_time", "v1", 0, 1000), q("first_spike_time", "v2", 0, 1000)], instruments=insts),
        checkpoint("two_areas", "Activity flows up the hierarchy",
                   [cond(q("mean_rate", "v1", 200, 1000), between(48.75, 56.1)),
                    cond(q("first_spike_time", "v2", 0, 1000), between(13.8, 23.3))],
                   "V1 should fire first, driven by the input, and V2 a little later.",
                   "Spikes enter V1 first and reach V2 a few ms later. This toy has only one path. "
                   "Real visual areas form a large network with many paths in both directions (Fig. 1.10).",
                   instruments=insts,
                   extra_conditions=[xdiff(xq("first_spike_time", "v2", 0, 1000), xq("first_spike_time", "v1", 0, 1000), between(4.0, 8.0))]),
        narrative("networks", "Cortical networks",
                  "Areas join into networks. One stream, the 'what' pathway, recognises objects. Another, the 'where' pathway, guides action. "
                  "Areas talk in both directions. How the brain binds colour, motion and form into one object is still an open question."),
        reflection("binding", "The binding problem",
                   "Area V4 handles colour and area V5 handles motion. Why is it surprising that you see one red ball rolling?",
                   "The features are computed in separate places. Something must bind them into one object. We do not fully know how."),
    ]
    L = lesson(lid, "A tour of the cortex: sheets, areas, layers",
               "Tour the neocortex: two folded sheets, many areas with different jobs, six layers and the pyramidal cell. "
               "Then watch activity flow from an input through a toy V1 to V2.",
               ["The lobes are the brain's modules.",
                "Lobes are the first brain regions people learn, and popular accounts assign functions to them.",
                "Lobes are anatomical landmarks. Computation happens in many smaller areas joined into networks with feedforward "
                "and feedback paths (Maida p. 20). Honest caveat: area borders are themselves debated, and the toy two-area "
                "network here has only one feedforward path.",
                "areas and networks replace lobes with areas; two_areas shows activity passing from area to area."],
               ["Describe the cortex as two folded sheets 2-3 mm thick.",
                "Tell lobes from functional areas and name V1.",
                "List the six layers and the input layer IV; describe a pyramidal neuron.",
                "Describe feedforward (into IV) and feedback (into I and VI) connections."],
               ["bionet.lif", "bionet.poisson", "bionet.exp_cond"],
               [CH1 + ", sections 1.2-1.2.4, pp. 18-29.",
                "Mountcastle VB (1998) Perceptual Neuroscience: The Cerebral Cortex. Harvard University Press.",
                "Felleman DJ, Van Essen DC (1991) Cereb Cortex 1:1-47."],
               network, record, steps,
               ["The cortex is two folded sheets of grey matter.",
                "Areas, not lobes, do specific jobs; V1 is the first visual area.",
                "Six layers; layer IV receives feedforward input; pyramidal cells carry the output.",
                "Feedforward paths enter layer IV, feedback paths enter layers I and VI."],
               [quiz("Which layer is the main input layer of a cortical area?", ["I", "IV", "VI"], 1, "Feedforward input arrives in layer IV."),
                quiz("Which neurons send their axons out of a cortical area?", ["Pyramidal cells", "Basket cells", "Chandelier cells"], 0,
                     "Pyramidal axons are the only way out; basket and chandelier cells are local inhibitory cells.")],
               book={"figures": ["1.5", "1.6", "1.7", "1.8", "1.9", "1.10"], "pages": [18, 29]},
               layout={"lgn": [0.0, 0.0], "v1": [200.0, 0.0], "v2": [400.0, 0.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_05
def t01_05():
    lid = "t01_05_columns_maps"
    ex = proj
    network = net([pop("external", "bionet.poisson", 400, rate=0.02), lif("exc", 400, **lif_d()), lif("inh", 100, **lif_d())],
                  [ex("exc_to_exc", "exc", "exc", "bionet.exp_cond", 0.5, 1.5, conn={"FixedInDegree": 40}, tau_syn=5.0, e_rev=0.0),
                   ex("exc_to_inh", "exc", "inh", "bionet.exp_cond", 0.5, 1.5, conn={"FixedInDegree": 40}, tau_syn=5.0, e_rev=0.0),
                   ex("external_to_exc", "external", "exc", "bionet.exp_cond", 1.0, 1.5, conn={"FixedInDegree": 40}, tau_syn=5.0, e_rev=0.0),
                   ex("external_to_inh", "external", "inh", "bionet.exp_cond", 1.0, 1.5, conn={"FixedInDegree": 40}, tau_syn=5.0, e_rev=0.0),
                   ex("inh_to_exc", "inh", "exc", "bionet.exp_cond", 4.0, 1.5, conn={"FixedInDegree": 10}, tau_syn=10.0, e_rev=-80.0),
                   ex("inh_to_inh", "inh", "inh", "bionet.exp_cond", 4.0, 1.5, conn={"FixedInDegree": 10}, tau_syn=10.0, e_rev=-80.0)])
    record = {"duration_ms": 1000.0, "probes": [probe("exc")]}
    insts = [inst_raster("exc", "inh"), inst_trace(tr("exc"))]
    vis = controls([("inh", "v_th")])
    steps = [
        narrative("columns", "A vertical unit",
                  "Push an electrode straight down through V1. Every cell you meet prefers the same edge orientation. "
                  "Move sideways and the preference turns slowly, about 10 degrees every 50 micrometres. "
                  "A full half-turn of 180 degrees takes 0.5 to 1 mm. Such a vertical group is a column."),
        narrative("minicolumns", "Minicolumns",
                  "Columns are built from minicolumns. A minicolumn is a thin cylinder 40 to 50 micrometres wide. "
                  "It holds 80 to 100 neurons spanning layers II to VI. Vernon Mountcastle proposed it is the repeating unit of the cortex. "
                  "About 15 to 20 percent of its neurons are inhibitory."),
        predict_choice("predict_no_brakes", "Remove inhibition",
                       "This network has 400 excitatory and 100 inhibitory cells. They all get random outside input. "
                       "We silence the inhibitory cells. The excitatory cells now fire...",
                       ["a little more", "more than ten times faster", "less"], 1,
                       "Firing explodes and becomes clock-like. When every cell fires flat out, the activity carries little information (p. 33).",
                       setup=[pset("inh", "v_th", 20.0)], controls=vis,
                       observe=[q("mean_rate", "exc", 200, 1000), q("isi_cv", "exc", 200, 1000)], instruments=insts),
        checkpoint("balanced", "With brakes",
                   [cond(q("mean_rate", "exc", 200, 1000), between(6, 14)),
                    cond(q("mean_rate", "inh", 200, 1000), between(6, 14)),
                    cond(q("isi_cv", "exc", 200, 1000), between(0.45, 0.8))],
                   "With inhibition on, both groups should fire about 6 to 14 times per second, irregularly.",
                   "With inhibition the cells fire about 10 times per second, at irregular moments. Excitation and inhibition balance.",
                   setup=[pset("inh", "v_th", -50.0)], controls=vis, instruments=insts),
        checkpoint("no_brakes", "Without brakes",
                   [cond(q("spike_count", "inh", 0, 1000), le(0)),
                    cond(q("mean_rate", "exc", 200, 1000), ge(100)),
                    cond(q("isi_cv", "exc", 200, 1000), le(0.15))],
                   "With the inhibitory cells silenced, the excitatory cells should run away to over 100 Hz and fire like clocks.",
                   "Without inhibition the excitatory cells fire well over 100 times per second, like clocks. "
                   "In a real brain such runaway activity is a seizure.",
                   setup=[pset("inh", "v_th", 20.0)], controls=vis, instruments=insts),
        narrative("maps", "Maps of the world",
                  "Neighbouring cells in the retina see neighbouring points of the world. This order is kept in the thalamus and in V1. "
                  "It is called a topographic map. The centre of gaze gets far more space, like a magnifying glass."),
        narrative("center_surround", "Centre and surround",
                  "A retinal ganglion cell likes a bright spot with a dark ring around it. This is an on-centre cell. "
                  "An off-centre cell likes the opposite: a dark spot in a bright ring. Uniform light hardly excites either."),
        narrative("explore_rf", "Explore a receptive field",
                  "Use the explorer to grow a spot of light on an on-centre cell. Watch the response rise, peak and fall again. "
                  "The best spot just fills the centre. A bigger spot also lights the surround, which cancels part of the response."),
        reflection("why_columns", "Why repeat a unit?",
                   "In ferrets, eye input was rewired to the auditory cortex. That cortex learned to process vision (p. 30). What does this suggest about minicolumns?",
                   "They may be general-purpose circuits that adapt to whatever input they get. The cortex could grow by adding more of the same unit."),
    ]
    L = lesson(lid, "Columns, minicolumns and maps",
               "Columns and minicolumns are the cortex's repeating units, and about one cell in five is inhibitory. "
               "Remove inhibition from a 500-cell network and watch activity run away; then meet maps and centre-surround fields.",
               ["More excitation always means more useful activity.",
                "Excitation is what makes neurons fire, so more of it seems to mean more signal.",
                "Without inhibition, recurrent excitation runs away and saturates, and saturated firing carries little information "
                "(Maida p. 33). Inhibition keeps firing irregular and informative. Honest caveat: the network here is a random "
                "balanced network, not a model of a real minicolumn's wiring.",
                "balanced and no_brakes compare the same network with and without its inhibitory cells."],
               ["Describe columns, hypercolumns and minicolumns.",
                "Explain why inhibition (15-20 percent of neurons) is needed.",
                "Describe topographic maps and centre-surround receptive fields."],
               ["bionet.lif", "bionet.poisson", "bionet.exp_cond"],
               [CH1 + ", sections 1.3-1.3.3, pp. 29-37.",
                "Mountcastle VB (1997) The columnar organization of the neocortex. Brain 120:701-722.",
                "Brunel N (2000) J Comput Neurosci 8:183-208.",
                "Hubel DH, Wiesel TN (1962) J Physiol 160:106-154."],
               network, record, steps,
               ["Cells in a column share response properties.",
                "A minicolumn holds 80-100 neurons; about 15-20 percent of cortical neurons are inhibitory.",
                "Without inhibition, excitation runs away.",
                "Maps keep neighbours next to each other; retinal cells have centre-surround fields."],
               [quiz("About what share of neocortical neurons are inhibitory?", ["1-2 percent", "15-20 percent", "50 percent"], 1,
                     "The book gives 15-20 percent inhibitory cells."),
                quiz("An on-centre cell fires most for...", ["a bright spot with a dark ring", "uniform light", "darkness"], 0,
                     "Light in the centre excites it; light in the ring inhibits it.")],
               book={"figures": ["1.11", "1.12", "1.13", "1.14", "1.15"], "pages": [29, 37]},
               layout={"external": [0.0, 60.0], "exc": [200.0, 0.0], "inh": [200.0, 160.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_06
ADRIAN = [150, 250, 400, 1000, 5000]


def t01_06():
    lid = "t01_06_population_code"
    pops = [pop("pop", "bionet.poisson", 100, rate=0.2)] + [lif(f"adrian_{i}", 1, **lif_d(i_e=float(i))) for i in ADRIAN]
    network = net(pops)
    record = {"duration_ms": 1000.0, "probes": [probe("adrian_250"), probe("adrian_5000")]}
    adr = [f"adrian_{i}" for i in ADRIAN]
    steps = [
        narrative("slow_but_many", "Slow parts, many of them",
                  "One neuron is slow. To know its firing rate, you must listen for a long time. "
                  "But the brain has many neurons doing the same job side by side. Can a crowd answer faster?"),
        predict_num("predict_snapshot", "One millisecond",
                    "100 neurons each fire about once every 5 ms, at random moments. You take a 1 ms snapshot of all of them. How many spikes do you count?",
                    20, 6, "spikes",
                    "About 20 spikes: 20 percent of the cells. 20 spikes from 100 cells in 1 ms means one spike per 5 ms per cell. "
                    "You read that rate in a single millisecond.",
                    observe=[q("spike_count", "pop", 500, 501), q("mean_rate", "pop", 500, 501)],
                    instruments=[inst_raster("pop")]),
        checkpoint("snapshot_rate", "Population rate",
                   [cond(q("mean_rate", "pop", 500, 501), between(120, 300)),
                    cond(q("mean_rate", "pop", 0, 1000), between(190, 205))],
                   "The 1 ms snapshot should already give a rate of the right size, 200 Hz give or take.",
                   "One millisecond already gives the right order of magnitude. Averaging ten snapshots removes most of the noise.",
                   instruments=[inst_raster("pop"), {"kind": "rate", "pops": ["pop"], "bin_ms": 1.0}]),
        narrative("adrian", "Adrian's discovery",
                  "In the 1920s Edgar Adrian recorded from sensory nerves. A stronger stimulus made the nerve fire faster. "
                  "The spike size stayed the same. The rate rose, then levelled off near a maximum."),
        predict_choice("predict_curve", "Five strengths",
                       "Five model cells get 150, 250, 400, 1000 and 5000 pA. 5000 is five times 1000. "
                       "Will the 5000 pA cell fire five times faster than the 1000 pA cell?",
                       ["Yes, five times.", "Faster, but much less than five times.", "Slower."], 1,
                       "The 5000 pA cell fires about 2.4 times faster, not 5 times. The rate bends toward a ceiling.",
                       observe=[q("mean_rate", "adrian_1000", 200, 1000), q("mean_rate", "adrian_5000", 200, 1000)],
                       instruments=[inst_raster(*adr)]),
        checkpoint("adrian_curve", "A saturating curve",
                   [cond(q("spike_count", "adrian_150", 0, 1000), le(0)),
                    cond(q("mean_rate", "adrian_250", 200, 1000), approx(28.75, 1.5)),
                    cond(q("mean_rate", "adrian_400", 200, 1000), approx(57.5, 1.5)),
                    cond(q("mean_rate", "adrian_1000", 200, 1000), approx(135.0, 2)),
                    cond(q("mean_rate", "adrian_5000", 200, 1000), approx(322.5, 3))],
                   "Expected: no spikes at 150 pA, then about 29, 58, 135 and 323 Hz.",
                   "Zero below a threshold, then a steep rise, then a slow bend toward the 500 Hz ceiling. "
                   "This S-like shape is what artificial neurons borrow as their activation function (p. 38).",
                   instruments=[inst_raster(*adr)]),
        narrative("codes", "Rate, population, timing",
                  "Rate codes alone are too slow for fast decisions. The brain also uses populations and precise spike timing. "
                  "Networks of spiking, or 'pulsed', model neurons try to capture this."),
        reflection("sigmoid", "From spikes to sigmoids",
                   "Why do artificial networks often use an S-shaped activation function?",
                   "It summarises a neuron's average rate. The rate is low below threshold, rises with input and saturates at a maximum, as Adrian measured."),
    ]
    L = lesson(lid, "Fast answers from slow neurons: population coding",
               "Read a firing rate from a 1 ms snapshot of 100 neurons. Then give five model cells five input strengths and "
               "rebuild Adrian's saturating rate curve.",
               ["To know a neuron's rate you must wait for many of its spikes.",
                "For a single neuron that is true, and rates are usually defined as spikes per second.",
                "A population doing the same job gives the rate within about 1 ms (Maida p. 38). Honest caveat: this needs many "
                "neurons that carry the same signal independently, and real populations are partly correlated.",
                "predict_snapshot and snapshot_rate read 200 Hz from a 1 ms window of 100 cells; adrian_curve shows the saturating rate code."],
               ["Compute a population rate from a 1 ms snapshot.",
                "Describe Adrian's monotonic, saturating rate-intensity curve and see it in a model."],
               ["bionet.lif", "bionet.poisson"],
               [CH1 + ", section 1.4, pp. 37-39.",
                "Adrian ED (1928) The Basis of Sensation. Norton.",
                "Recce M (1999) Encoding information in neuronal activity. In: Maass W, Bishop CM (eds) Pulsed Neural Networks. MIT Press."],
               network, record, steps,
               ["A 1 ms snapshot of 100 neurons estimates their rate.",
                "Rate rises with input strength and saturates.",
                "Rate, population and timing codes all play a part."],
               [quiz("20 of 100 neurons spike in 1 ms. Each fires about once every...", ["1 ms", "5 ms", "20 ms"], 1,
                     "20 percent per ms means once per 5 ms per neuron."),
                quiz("At very high input, the rate...", ["grows without limit", "levels off", "falls to zero"], 1,
                     "The refractory period caps it; Adrian saw the rate saturate.")],
               book={"figures": ["1.16", "1.17"], "pages": [37, 39]},
               layout={"pop": [0.0, 0.0], **{f"adrian_{i}": [250.0, 60.0 * k] for k, i in enumerate(ADRIAN)}})
    write(U, lid, L)


# ---------------------------------------------------------------- t01_07
def t01_07():
    lid = "t01_07_learning_memory"
    stdp = dict(tau_syn=5.0, e_rev=0.0, tau_plus=20.0, tau_minus=20.0, a_plus=0.05, a_minus=0.06, w_min=0.0, w_max=3.0)
    network = net([lif("teacher", 1, **lif_d(i_e=212.5)), lif("early", 10, **lif_d(v_rest=-62.0, i_e=175.0)),
                   lif("late", 10, **lif_d(v_rest=-73.4, i_e=317.5)), lif("student_a", 1, **lif_d(i_e=100.0)),
                   lif("student_b", 1, **lif_d(i_e=100.0))],
                  [proj("teacher_to_a", "teacher", "student_a", "bionet.exp_cond", 20.0, 1.0, tau_syn=5.0, e_rev=0.0),
                   proj("teacher_to_b", "teacher", "student_b", "bionet.exp_cond", 20.0, 1.0, tau_syn=5.0, e_rev=0.0),
                   proj("early_to_a", "early", "student_a", "bionet.exp_cond_stdp", 0.3, 1.0, **stdp),
                   proj("late_to_b", "late", "student_b", "bionet.exp_cond_stdp", 0.3, 1.0, **stdp)])
    record = {"duration_ms": 3000.0, "probes": [probe("student_a"), probe("student_b")]}
    insts = [inst_raster("teacher", "early", "late", "student_a", "student_b"), inst_trace(tr("student_a"), tr("student_b"))]
    vis = controls([("teacher", "i_e")])
    steps = [
        narrative("hebb", "Hebb's idea",
                  "In 1949 the psychologist Donald Hebb guessed how brains learn. Suppose cell A keeps helping to fire cell B. "
                  "Then the link from A to B grows stronger. Memories would be stored in many such links, the synapses."),
        predict_choice("predict_who_learns", "Before or after?",
                       "A teacher cell makes two students fire 20 times per second. Student A also hears helpers that fire 4 ms before the teacher. "
                       "Student B hears helpers that fire 8 ms after it. All helper synapses start weak. "
                       "After 2.5 s, whose helpers can fire their student without waiting for the teacher?",
                       ["Both", "Only the early helpers", "Only the late helpers"], 1,
                       "The early helpers predicted the teacher. Their synapses grew to the maximum. The late helpers came too late and were weakened.",
                       observe=[q("first_spike_time", "student_a", 2500, 2550), q("first_spike_time", "student_b", 2500, 2550)],
                       controls=vis, instruments=insts),
        checkpoint("learned", "Timing decided",
                   [cond(q("first_spike_time", "teacher", 2500, 2550), approx(2542.9, 0.05)),
                    cond(q("first_spike_time", "student_a", 2500, 2550), approx(2541.3, 0.3)),
                    cond(q("first_spike_time", "student_b", 2500, 2550), approx(2545.9, 0.3)),
                    cond(q("spike_count", "student_a", 2500, 3000), ge(15)),
                    cond(q("spike_count", "student_b", 2500, 3000), approx(10, 0))],
                   "Late in the run, student A should fire about 1.6 ms before the teacher, and student B about 3 ms after it.",
                   "Student A now fires on the helpers' cue, before the teacher. It also fires extra spikes. "
                   "Student B still only follows the teacher. That is learning by timing.",
                   setup=[pset("teacher", "i_e", 212.5)], controls=vis, instruments=insts),
        manipulation("no_teacher", "Use without success",
                     "Switch the teacher off by setting its current to 0 pA. The early helpers still fire 600 spikes. Will anything be learned?",
                     [expect("teacher", "i_e", 0, 0.01)],
                     [cond(q("spike_count", "teacher", 0, 3000), le(0)),
                      cond(q("spike_count", "early", 0, 3000), approx(600, 0)),
                      cond(q("spike_count", "student_a", 0, 3000), le(0)),
                      cond(q("spike_count", "student_b", 0, 3000), le(0))],
                     "Lots of use, no learning. The students never fired, so there was nothing to link the helpers to.",
                     controls=controls([], [pctl("teacher", "i_e", 0, 400, 0.5)]), instruments=insts),
        narrative("ltp_history", "LTP in the lab",
                  "In the 1970s scientists recorded from the hippocampus. After strong stimulation, synapses stayed stronger for hours. "
                  "This long-term potentiation fits Hebb's idea. How much of real learning it explains is still being studied."),
        narrative("associative_memory", "Memories as outer products",
                  "In 1972 James Anderson and Teuvo Kohonen built memories from Hebb's rule. To store a pair of patterns, "
                  "add the product of their activities to every weight. Show one pattern later and its partner comes back."),
        narrative("explore_memory", "Store and recall",
                  "Store two pattern pairs in the little memory below. Each one adds a Hebbian outer product to the weights. "
                  "Then show it a noisy version of a pattern. Step through the recall and see which partner comes back."),
        narrative("model_neuron", "What is a model neuron?",
                  "A model neuron is a mathematical description of a real neuron, simplified on purpose. Real neurons are too complex to copy fully. "
                  "The next chapters build three: integrate-and-fire, Izhikevich and Hodgkin-Huxley."),
        reflection("use_vs_cause", "Use or cause?",
                   "Explain why 'used a lot' is not enough for a synapse to grow under a Hebbian rule.",
                   "The receiving cell must fire soon after the input. Growth needs a correlation or causal link between the two cells, not activity alone."),
    ]
    L = lesson(lid, "Learning lives in synapses",
               "Hebb proposed that a synapse grows when it helps to fire its target. Watch a timing-based rule strengthen an early "
               "input and weaken a late one, then see that use alone teaches nothing.",
               ["A synapse gets stronger just because it is used a lot.",
                "Practice makes perfect, and 'use it or lose it' is a familiar slogan about the brain.",
                "Under Hebbian rules what matters is that the input helps fire the cell: correlation and timing, not use alone (Maida "
                "p. 40). Honest caveat: real synapses also have non-Hebbian, homeostatic and short-term changes, and the timing rule "
                "here (STDP) is one model among several.",
                "learned shows the early input strengthened and the late one weakened; no_teacher shows 600 input spikes without learning."],
               ["State Hebb's hypothesis.",
                "Know what LTP and LTD are.",
                "See a timing-based learning rule decide which input drives a cell.",
                "Say what a model neuron is."],
               ["bionet.lif", "bionet.exp_cond", "bionet.exp_cond_stdp"],
               [CH1 + ", section 1.4 'Learning and memory' and 'Model neurons', sections 1.4.1, 1.5 and 1.5.1, pp. 39-40.",
                "Hebb DO (1949) The Organization of Behavior. Wiley.",
                "Anderson JA (1972) Math Biosci 14:197-220. Kohonen T (1972) IEEE Trans Comput C-21:353-359.",
                "Bliss TVP, Lomo T (1973) J Physiol 232:331-356."],
               network, record, steps,
               ["Hebb: a synapse grows when its input helps fire the cell.",
                "LTP and LTD are lasting increases and decreases of synaptic strength.",
                "Timing matters: inputs just before the output strengthen, inputs just after weaken.",
                "Model neurons simplify on purpose."],
               [quiz("Under a timing rule, an input that arrives just after the output spike tends to...", ["strengthen", "weaken", "not change"], 1,
                     "It could not have caused the spike, so the rule weakens it."),
                quiz("Anderson and Kohonen's memories store patterns in...", ["neurons", "weights, as outer products", "spikes"], 1,
                     "Each weight adds the product of the two activities, a Hebbian outer product.")],
               book={"pages": [39, 40]},
               layout={"teacher": [200.0, 120.0], "early": [0.0, 0.0], "late": [0.0, 240.0], "student_a": [400.0, 0.0], "student_b": [400.0, 240.0]})
    write(U, lid, L)


if __name__ == "__main__":
    for f in [t01_01, t01_02, t01_03, t01_04, t01_05, t01_06, t01_07]:
        f()
    print("ok")
