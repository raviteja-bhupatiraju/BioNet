#!/usr/bin/env python3
"""Generates lessons/14_book_ch5_cable and lessons/15_book_ch6_compartments (lane L-ch56).

Usage: gen_lessons56.py <repo root>
Numbers in conditions were measured with ref56.py (lesson_measure*.py) and confirmed on the Julia engine.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen56 import _ser, seg, inj, merge, PASSIVE, HH, ALPHA_AMP, rnd

def pairs(d):
    return [[k, float(v)] for k, v in d.items()]

def W(t0, t1):
    return {"t_start_ms": float(t0), "t_end_ms": float(t1)}

def q(metric, pop, neurons=None, window=None, **kw):
    d = {"metric": metric, "pop": pop}
    if neurons is not None:
        d["neurons"] = [int(n) for n in neurons]
    if window is not None:
        d["window"] = window
    d.update(kw)
    return d

def cond(query, test):
    return {"kind": "metric", "query": query, "test": test}

def ratio(num, den, test):
    return {"kind": "ratio", "num": num, "den": den, "test": test}

def diffc(a, b, test):
    return {"kind": "difference", "a": a, "b": b, "test": test}

def approx(v, tol):
    return {"op": "approx", "value": float(v), "tol": float(tol)}

def between(lo, hi):
    return {"op": "between", "lo": float(lo), "hi": float(hi)}

def ge(v):
    return {"op": "ge", "value": float(v)}

def le(v):
    return {"op": "le", "value": float(v)}

def narrative(id_, title, text, **kw):
    s = {"id": id_, "title": title, "body": {"type": "narrative", "text": text}}
    s.update(kw)
    return s

def write(root, slug, lesson):
    d = os.path.join(root, "lessons", slug)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "lesson.json"), "w") as f:
        f.write(_ser(lesson, 0) + "\n")
    print("wrote", slug, len(lesson["steps"]), "steps")

# ------------------------------------------------------------------ lesson 14

def heat_pairs(theta):
    return merge({"heat_mode": 1.0, "nseg": 2.0, "theta": theta, "v_init": 0.0, "spike_thresh": 200.0},
                 seg(1, ncomp=11, len_um=0.55, vi0=0.0, vi1=0.5, bc0=1), seg(2, parent=1, ncomp=10, len_um=0.5, vi0=0.45, vi1=0.0, bc1=1))

def lesson14(root):
    dend = merge(PASSIVE, {"theta": 0.5}, seg(1, ncomp=401, len_um=10025.0, radius_um=2.0, bc0=1, bc1=1), inj(1, comp=200, amp=100.0))
    axon = merge(HH, seg(1, ncomp=101, len_um=4040.0, radius_um=1.0, bc0=3, bc1=3))
    rod = heat_pairs(0.5)
    ax_probe = [0, 12, 25, 37, 50, 75, 100]
    T = 150.0
    steps = []
    steps.append(narrative("intro", "A dendrite is a leaky cable",
        "Until now every neuron was a single point with one voltage. Real dendrites and axons are long thin tubes, and the voltage differs from place to place. Chapter 5 of the book treats such a tube as a cable: a core of salty cytoplasm that conducts along its length, wrapped in a membrane that leaks current out and stores charge like a capacitor.\n\n"
        "In BioNet a cable is one population of the native component bionet.cable_passive (or bionet.cable_hh with ion channels). Each neuron of the population is one compartment, a short cylinder with a single voltage. Here the population dend is a 10 mm dendrite of radius 2 um cut into 401 compartments of 25 um, clamped at 0 mV at both ends. A steady 100 pA flows in at the middle compartment, number 200.\n\n"
        "Voltages in this lesson are measured from rest: 0 mV means resting potential. Honesty check: the membrane here is purely passive, with no channels that open or close."))
    steps.append({"id": "predict_lambda", "title": "Predict: how far does the voltage reach?", "run_ms": T,
        "body": {"type": "prediction",
                 "prompt": "The book's dendrite has a length constant lambda = sqrt(a rm / (2 rL)) = 1 mm. One millimetre from the input (compartment 240), what fraction of the voltage at the input remains once everything has settled?",
                 "answer": {"kind": "numeric", "value": 0.37, "tol": 0.05, "unit": "of the peak"},
                 "explanation": "About 37 percent, that is 1/e. In steady state the voltage falls off as exp(-|x|/lambda) on both sides of the input (book eq. 5.32): a factor e per length constant."},
        "extra_observe": [q("trace_at", "dend", [200], t_ms=T), q("trace_at", "dend", [240], t_ms=T)]})
    steps.append({"id": "lambda_check", "title": "Check: one length constant", "run_ms": T,
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With the original settings the voltage 1 mm from the input should be 37 percent of the voltage at the input. Reload the lesson.",
                 "explanation": "The input compartment reaches 7.96 mV. A millimetre away the voltage is 2.93 mV, a ratio of 0.368. The clamped ends 5 mm away hardly matter: they are five length constants away."},
        "extra_conditions": [ratio(q("trace_at", "dend", [240], t_ms=T), q("trace_at", "dend", [200], t_ms=T), approx(0.3677, 0.005)),
                             cond(q("trace_at", "dend", [200], t_ms=T), approx(7.956, 0.05))]})
    steps.append({"id": "thicker", "title": "Try: a thicker dendrite", "run_ms": T,
        "controls": {"visible": [{"pop": "dend", "name": "seg1_radius_um"}],
                     "changeable": [{"pop": "dend", "name": "seg1_radius_um", "min": 0.5, "max": 8.0, "step": 0.5}]},
        "body": {"type": "manipulation",
                 "instruction": "Double the radius seg1_radius_um from 2 to 4 um and run. The length constant grows with the square root of the radius, so expect lambda = 1.41 mm.",
                 "expect_params": [{"pop": "dend", "name": "seg1_radius_um", "value": 4.0, "tol": 0.01}],
                 "conditions": [],
                 "explanation": "Now 1 mm away 49 percent remains, exp(-1/1.41). A thicker core conducts better, so the signal spreads farther. The peak itself drops to 2.8 mV: the same current now leaks out through a larger membrane area."},
        "extra_conditions": [ratio(q("trace_at", "dend", [240], t_ms=T), q("trace_at", "dend", [200], t_ms=T), approx(0.4917, 0.005))],
        "solution": [{"pop": "dend", "name": "seg1_radius_um", "value": 4.0}]})
    steps.append(narrative("heat", "From the cable to a grid of numbers",
        "To solve the cable equation on a computer the book first strips it down to dV/dt = d2V/dx2, the heat equation, on a rod from 0 to 1 cut into 21 grid points (dx = 0.05). The population rod does exactly that (heat_mode = 1, all numbers dimensionless). It starts as a triangle with peak 0.5 and is clamped at 0 at both ends.\n\n"
        "Forward Euler updates each point from its two neighbours: V(new) = V + eta (V(left) - 2 V + V(right)), with the mesh ratio eta = dt / dx2 (book eq. 5.59). The parameter theta chooses the method: 0 is forward Euler, 1 is backward Euler, 0.5 is Crank-Nicolson."))
    steps.append({"id": "predict_cliff", "title": "Predict: a slightly bigger step", "dt_ms": 0.0013, "run_ms": 0.104,
        "setup": [{"pop": "rod", "name": "theta", "value": 0.0}],
        "body": {"type": "prediction",
                 "prompt": "Forward Euler works well at dt = 0.0012 (eta = 0.48). What happens at dt = 0.0013 (eta = 0.52) after 80 steps?",
                 "answer": {"kind": "choice", "options": ["Practically the same smooth decay", "A slightly less accurate but smooth decay",
                                                          "A growing zig-zag that ends above the starting peak", "The rod freezes at its starting shape"], "correct": 2},
                 "explanation": "The zig-zag of book Fig 5.5b. Forward Euler on this grid is stable only for eta at most one half (book eq. 5.62). Above it, the shortest wiggle of the grid is amplified a little at every step."},
        "extra_observe": [q("trace_max", "rod", [10], window=W(0.0, 0.104))]})
    steps.append({"id": "cliff_check", "title": "Check: just below and just above the cliff", "dt_ms": 0.0013, "run_ms": 0.104,
        "setup": [{"pop": "rod", "name": "theta", "value": 0.0}],
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With theta = 0 and dt = 0.0013 the middle of the rod should overshoot 0.5 within 80 steps.",
                 "explanation": "The middle point goes above the starting peak and its neighbour below zero. The answer is useless, and nothing warned you: that is why stability matters."},
        "extra_conditions": [cond(q("trace_max", "rod", [10], window=W(0.0, 0.104)), ge(0.5)),
                             cond(q("trace_min", "rod", [9], window=W(0.0, 0.104)), le(0.0))]})
    steps.append({"id": "cn_fix", "title": "Try: Crank-Nicolson at the same step", "dt_ms": 0.0013, "run_ms": 0.104,
        "setup": [{"pop": "rod", "name": "theta", "value": 0.0}],
        "controls": {"visible": [{"pop": "rod", "name": "theta"}],
                     "changeable": [{"pop": "rod", "name": "theta", "min": 0.0, "max": 1.0, "step": 0.5}]},
        "body": {"type": "manipulation",
                 "instruction": "Set theta to 0.5 (Crank-Nicolson) and run again with the same step dt = 0.0013.",
                 "expect_params": [{"pop": "rod", "name": "theta", "value": 0.5, "tol": 0.01}],
                 "conditions": [],
                 "explanation": "Smooth again. Crank-Nicolson averages the forward and the backward Euler step and is stable at any step size. The price is a linear system per step, solved by the Thomas algorithm in a single sweep down and back up (book section 5.8.5)."},
        "extra_conditions": [cond(q("trace_max", "rod", [10], window=W(0.0, 0.104)), le(0.5)),
                             cond(q("trace_min", "rod", [9], window=W(0.0, 0.104)), ge(0.0))],
        "solution": [{"pop": "rod", "name": "theta", "value": 0.5}]})
    steps.append(narrative("thomas", "Solving the system in one sweep",
        "Backward Euler and Crank-Nicolson need the new voltages of all points at once: A V(new) = D V(old). Each row of A links a point only to its two neighbours, so A is tridiagonal. The Thomas algorithm (book Fig 5.25) eliminates the entry below the diagonal row by row from top to bottom, then solves from the bottom row back up. That costs a handful of operations per row, O(n), instead of the O(n3) of general elimination.\n\n"
        "It is safe because every row is diagonally dominant (book eq. 5.131): the diagonal 1 + 2 theta eta is larger than the sum of the two off-diagonals 2 theta eta. Rounding errors then cannot grow."))
    steps.append({"id": "predict_collision", "title": "Predict: two action potentials meet", "dt_ms": 0.02, "run_ms": 8.0,
        "body": {"type": "prediction",
                 "prompt": "The population axon is a 4 mm squid-type axon with Hodgkin-Huxley channels in each of its 101 compartments (book Fig 5.16). Both ends are kicked at t = 0, so two action potentials start towards each other. What happens when they meet in the middle?",
                 "answer": {"kind": "choice", "options": ["They pass through each other and reach the opposite ends", "They add up to one big spike that travels on",
                                                          "They annihilate and the axon falls silent", "They bounce back towards the ends"], "correct": 2},
                 "explanation": "They annihilate. Behind each action potential the sodium channels are inactivated, so neither wave can enter the stretch the other has just used. Every compartment fires exactly once."},
        "extra_observe": [q("crossing_count", "axon", [50], window=W(0.0, 8.0), level=0.0)]})
    steps.append({"id": "speed_check", "title": "Check: speed and annihilation", "dt_ms": 0.02, "run_ms": 8.0,
        "instruments": [{"kind": "space_time", "pop": "axon", "state": "v"}],
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With the original axon the AP should travel at about 0.47 mm/ms and the middle compartment should fire once.",
                 "explanation": "0.47 mm/ms, the same between 0.5 and 1.5 mm as anywhere else: constant speed. The book reads about 1 mm per 2.5 ms off its figure, which includes the start-up at the ends."},
        "extra_conditions": [cond(q("crossing_velocity", "axon", [12, 37], window=W(0.0, 8.0), level=0.0, distance=1.0), approx(0.4726, 0.005)),
                             cond(q("crossing_count", "axon", [50], window=W(0.0, 8.0), level=0.0), approx(1.0, 0.0)),
                             cond(q("crossing_count", "axon", [100], window=W(0.0, 8.0), level=0.0), approx(1.0, 0.0))]})
    steps.append({"id": "faster_axon", "title": "Challenge: a faster axon", "dt_ms": 0.02, "run_ms": 8.0,
        "controls": {"visible": [{"pop": "axon", "name": "seg1_radius_um"}],
                     "changeable": [{"pop": "axon", "name": "seg1_radius_um", "min": 0.5, "max": 4.0, "step": 0.5}]},
        "body": {"type": "challenge",
                 "goal": "Make the action potential travel at more than 0.6 mm/ms by changing only the radius of the axon.",
                 "conditions": [],
                 "hints": ["The speed of an unmyelinated axon grows with the square root of its diameter.", "Try a radius of 2 um."],
                 "explanation": "At a radius of 2 um the speed is 0.67 mm/ms, the square root of 2 times faster. The squid's giant axon, half a millimetre thick, uses exactly this trick for its escape reflex."},
        "extra_conditions": [cond(q("crossing_velocity", "axon", [12, 37], window=W(0.0, 8.0), level=0.0, distance=1.0), ge(0.6))],
        "solution": [{"pop": "axon", "name": "seg1_radius_um", "value": 2.0}]})
    steps.append({"id": "wrap_up", "title": "Reflect: where does the speed come from?",
        "body": {"type": "reflection",
                 "prompt": "Nothing pushes the action potential along the axon. Using the cable and the sodium channels, explain why it moves at all, and why a thicker axon is faster.",
                 "model_answer": "Where the membrane is depolarised, sodium channels open and current flows in. This current spreads along the core into the neighbouring compartments, the passive cable part, and charges them up to threshold, so they fire in turn. A thicker core has a smaller axial resistance, so the current spreads farther and charges the neighbours faster; the length constant grows with the square root of the radius and so does the speed."}})
    lesson = {
        "schema": 1, "id": "bionet.lesson.14_book_ch5_cable", "engine": "julia", "version": "0.1.0",
        "title": "Cables: how voltage spreads and how action potentials travel",
        "summary": "Treat a dendrite as a leaky cable and measure its length constant, see why forward Euler falls off a stability cliff while Crank-Nicolson does not, and watch two action potentials collide and annihilate on a squid-type axon.",
        "misconception": {"statement": "A neuron has one voltage, and an input anywhere on it is felt everywhere almost equally.",
                          "why_plausible": "Point-neuron models, used in most network simulations, give the whole cell one voltage, and they work well for many questions.",
                          "correct_view": "Dendrites and axons are leaky cables. A steady input decays by a factor e every length constant (about 1 mm for a thin cortical dendrite), and fast signals decay even faster. Action potentials are the exception: they regenerate themselves as they travel.",
                          "how_attacked": "You measure the decay along a dendrite directly and change it with the radius, then compare it with an action potential that keeps its full size over 4 mm."},
        "learning_goals": ["State the length constant lambda = sqrt(a rm / (2 rL)) and use it to predict how far a steady input spreads (37 percent at one lambda).",
                           "Explain why forward Euler on the cable is stable only while dt/dx2 stays at most one half, and why Crank-Nicolson is stable at any step.",
                           "Describe the Thomas algorithm as one sweep down and one back up a tridiagonal matrix.",
                           "Measure the conduction speed of an unmyelinated axon (0.47 mm/ms) and explain annihilation of colliding action potentials."],
        "components": ["bionet.cable_hh", "bionet.cable_passive"],
        "references": ["Maida AS (2025 draft) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience. Chapter 5, pp. 145-202.",
                       "Rall W (1977) Core conductor theory and cable properties of neurons. Handbook of Physiology, The Nervous System I, 39-97.",
                       "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 6.",
                       "Morton KW, Mayers DF (2005) Numerical Solution of Partial Differential Equations. Cambridge University Press, chapter 2."],
        "book": {"items": ["5.1", "5.2", "5.5", "5.7", "5.10", "5.14", "5.15", "5.16"], "figures": ["5.2", "5.5", "5.16"], "pages": [145, 153, 158, 165, 184, 195]},
        "network": {"dt_ms": 0.025, "seed": 1, "projs": [],
                    "pops": [{"id": "dend", "size": 401, "component": "bionet.cable_passive", "params": pairs(dend)},
                             {"id": "rod", "size": 21, "component": "bionet.cable_passive", "params": pairs(rod)},
                             {"id": "axon", "size": 101, "component": "bionet.cable_hh", "params": pairs(axon)}]},
        "record": {"duration_ms": T, "probes": [{"pop": "dend", "state": "v", "neurons": [200, 240]},
                                                {"pop": "rod", "state": "v", "neurons": list(range(21))},
                                                {"pop": "axon", "state": "v", "neurons": ax_probe}]},
        "steps": steps,
        "recap": ["A passive cable spreads a steady input as exp(-|x|/lambda); lambda = 1 mm for the book's dendrite and grows with the square root of the radius.",
                  "Forward Euler on the cable needs dt/dx2 at most 1/2; Crank-Nicolson and backward Euler are stable at any step.",
                  "Implicit methods solve a tridiagonal system per step, in O(n) with the Thomas algorithm.",
                  "Action potentials travel at constant speed and shape (0.47 mm/ms here) and annihilate when they collide."],
        "quiz": [{"question": "A dendrite has lambda = 1 mm. A steady input gives 10 mV at its site. What remains 2 mm away?",
                  "options": ["5 mV", "3.7 mV", "1.4 mV", "0 mV"], "correct": 2,
                  "why": "Two length constants: 10 mV times exp(-2) = 1.35 mV."},
                 {"question": "You halve dx in a forward-Euler cable simulation. What must happen to dt to stay stable?",
                  "options": ["Nothing", "Halve it", "Divide it by four", "Double it"], "correct": 2,
                  "why": "The stability limit is dt <= dx2/2 (in the book's units), so halving dx divides the allowed dt by four (book Fig 5.8)."},
                 {"question": "Why do two colliding action potentials annihilate?",
                  "options": ["Their currents cancel", "The membrane behind each is refractory", "The axon runs out of sodium", "The boundary conditions absorb them"], "correct": 1,
                  "why": "Sodium inactivation behind each wave leaves no excitable membrane for the other to enter."}],
        "layout": {"axon": [700.0, 120.0], "dend": [100.0, 120.0], "rod": [400.0, 120.0]},
    }
    write(root, "14_book_ch5_cable", lesson)

# ------------------------------------------------------------------ lesson 15

def lesson15(root):
    big = merge(HH, {"nseg": 3.0}, seg(1, ncomp=24, len_um=960.0, radius_um=1.0, bc0=3), seg(2, parent=1, ncomp=1, len_um=200.0, radius_um=1.0),
                seg(3, parent=2, ncomp=75, len_um=3000.0, radius_um=1.0, bc1=3))
    my = merge(HH, {"nseg": 21.0}, seg(1, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=2, gk_scale=2, gl_scale=2, bc0=3))
    K = 1
    for i in range(1, 11):
        K += 1
        my.update(seg(K, parent=K - 1, ncomp=10, len_um=2000.0, radius_um=2.0, cm_scale=0.005, gna_scale=0, gk_scale=0, gl_scale=0.005))
        if i < 10:
            K += 1
            my.update(seg(K, parent=K - 1, ncomp=1, len_um=3.0, radius_um=2.0, gna_scale=10, gk_scale=10, gl_scale=10))
    my.update(seg(21, parent=20, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=2, gk_scale=2, gl_scale=2))
    tree = merge(PASSIVE, {"theta": 0.5, "nseg": 4.0},
                 seg(1, ncomp=40, len_um=1000.0, radius_um=2.0, bc0=1), seg(2, parent=3, attach=0, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),
                 seg(3, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0), seg(4, parent=3, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),
                 inj(1, comp=60, kind=1, amp=rnd(ALPHA_AMP, 7), tau=0.5))
    neuron = merge(HH, {"nseg": 4.0}, seg(1, ncomp=1, len_um=20.0, radius_um=10.0),
                   seg(2, parent=1, attach=0, ncomp=40, len_um=1000.0, radius_um=1.0, gna_scale=0, gk_scale=0),
                   seg(3, parent=1, attach=0, ncomp=40, len_um=1000.0, radius_um=1.0, gna_scale=0, gk_scale=0),
                   seg(4, parent=1, attach=1, ncomp=100, len_um=4000.0, radius_um=1.0), inj(1, comp=0, kind=3, amp=2000.0, t0=1.0, tau=2.0))
    T = 15.0
    steps = []
    steps.append(narrative("intro", "From grid points to compartments",
        "Chapter 6 of the book changes the point of view. Instead of grid points spaced dx apart, a neuron is cut into compartments: short cylinders, each with its own length, radius and membrane, and each with one voltage at its centre. Neighbours are coupled through the axial resistance between their centres. Compartments of different size are allowed (book eq. 6.11), and so are branches.\n\n"
        "How long may a compartment be? The d-lambda rule (book eq. 6.1) computes the length constant for a 100 Hz signal, lambda_100 = 0.399 mm for a 1 um axon, and asks for compartments of at most a tenth of it: 40 um.\n\n"
        "This lesson has four populations: axon_big (a 4 mm axon with one oversized compartment), myelin (a partially myelinated axon), tree (a branched dendrite) and neuron (soma, dendrites and axon together)."))
    steps.append({"id": "big_check", "title": "Check: one oversized compartment", "run_ms": 8.0,
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "The 200 um compartment (index 24) and its mirror image (index 73) should differ by more than 5 mV at some moment.",
                 "explanation": "Action potentials start at both ends of axon_big and collide, as in chapter 5. Compartment 24 is 200 um long instead of 40 um (book Fig 6.8). Its voltage should equal that of its mirror image at 3.10 mm, but it is off by up to 15 mV and its spike comes 0.06 ms late. One coarse compartment is enough to distort the wave locally."},
        "extra_conditions": [diffc(q("crossing_time", "axon_big", [24], window=W(0.0, 8.0), level=0.0),
                                   q("crossing_time", "axon_big", [73], window=W(0.0, 8.0), level=0.0), between(0.03, 0.1)),
                             cond(q("crossing_count", "axon_big", [24], window=W(0.0, 8.0), level=0.0), approx(1.0, 0.0))]})
    steps.append(narrative("myelin_intro", "Myelin: insulation with booster stations",
        "Fast long-distance axons are wrapped in myelin, many layers of glial membrane. Myelin cuts the membrane capacitance and leak about 200-fold, so voltage spreads quickly and far along the wrapped stretch. Every 2 mm or so the myelin has a gap, a node of Ranvier, packed with sodium channels that regenerate the spike.\n\n"
        "The population myelin is the book's model (Tables 6.1 and 6.2): 1.6 mm of bare axon, ten 2 mm myelinated stretches (capacitance and leak times 0.005, no channels) with nine 3 um nodes (ten times the channel density) between them, and 1.6 mm of bare axon. An action potential is started at the left end."))
    steps.append({"id": "predict_myelin", "title": "Predict: how much faster?", "run_ms": 8.0,
        "body": {"type": "prediction",
                 "prompt": "The bare axon conducts at about 0.73 mm/ms. Across the myelinated part the spike jumps from node to node. How many times faster is it there?",
                 "answer": {"kind": "choice", "options": ["About the same", "About 2 times", "About 12 times", "About 1000 times"], "correct": 2},
                 "explanation": "About 12 times: 8.7 mm/ms across the nodes against 0.73 mm/ms in the bare part. Real myelinated fibres reach up to 100 m/s, that is 100 mm/ms."},
        "extra_observe": [q("crossing_velocity", "myelin", [50, 138], window=W(0.0, 8.0), level=0.0, distance=16.024),
                          q("crossing_velocity", "myelin", [10, 30], window=W(0.0, 8.0), level=0.0, distance=0.8)]})
    steps.append({"id": "myelin_check", "title": "Check: saltatory conduction", "run_ms": 8.0,
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With the book's parameters the myelinated part should conduct at least 5 times faster than the bare part, and the spike should reach the far end.",
                 "explanation": "The ratio is about 12. The spike also re-enters the bare end and reaches compartment 188, which is why the book doubles the channel density in the bare parts."},
        "extra_conditions": [ratio(q("crossing_velocity", "myelin", [50, 138], window=W(0.0, 8.0), level=0.0, distance=16.024),
                                   q("crossing_velocity", "myelin", [10, 30], window=W(0.0, 8.0), level=0.0, distance=0.8), ge(5.0)),
                             cond(q("crossing_count", "myelin", [188], window=W(0.0, 8.0), level=0.0), approx(1.0, 0.0))]})
    steps.append({"id": "demyelinate", "title": "Try: strip the myelin from one internode", "run_ms": 8.0,
        "controls": {"visible": [{"pop": "myelin", "name": "seg8_cm_scale"}],
                     "changeable": [{"pop": "myelin", "name": "seg8_cm_scale", "min": 0.005, "max": 1.0, "step": 0.005}]},
        "body": {"type": "manipulation",
                 "instruction": "Segment 8 is the fourth myelinated stretch. Set its capacitance scale seg8_cm_scale from 0.005 to 1, as if the myelin there were lost, and run.",
                 "expect_params": [{"pop": "myelin", "name": "seg8_cm_scale", "value": 1.0, "tol": 0.001}],
                 "conditions": [],
                 "explanation": "The spike dies. The third node (compartment 72) now has to charge 2 mm of full-capacitance membrane and cannot reach threshold, so nothing beyond it fires. Loss of myelin blocks conduction, as in demyelinating diseases such as multiple sclerosis."},
        "extra_conditions": [cond(q("crossing_count", "myelin", [61], window=W(0.0, 8.0), level=0.0), approx(1.0, 0.0)),
                             cond(q("crossing_count", "myelin", [83], window=W(0.0, 8.0), level=0.0), approx(0.0, 0.0)),
                             cond(q("crossing_count", "myelin", [188], window=W(0.0, 8.0), level=0.0), approx(0.0, 0.0))],
        "solution": [{"pop": "myelin", "name": "seg8_cm_scale", "value": 1.0}]})
    steps.append(narrative("hines", "Branches and the Hines numbering",
        "The population tree is the branched dendrite of book Fig 6.13: four 1 mm segments of 40 compartments, with segments 1 and 2 meeting segment 3 at a branch point and segment 4 continuing it. Its free ends are clamped at 0.\n\n"
        "With branches the matrix of the implicit step is no longer tridiagonal. Hines found that if you number the compartments by a depth-first walk that numbers every child before its parent, each row has at most one entry to the right of the diagonal, its parent (book Figs 6.11 and 6.16). One elimination pass from the leaves to the root and one back substitution then solve it, still in O(n) operations (Fig 6.17). The engine does this numbering for you; the population index stays in the order of your segment table."))
    steps.append({"id": "tree_check", "title": "Check: across the branch point", "run_ms": 10.0,
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With the alpha current in compartment 60 the branch point should be continuous and the clamped ends at 0.",
                 "explanation": "Compartments 39 (end of segment 1) and 80 (start of segment 3) meet at the branch point and carry the same voltage within 1 percent. The clamped end, compartment 0, stays at 0 mV."},
        "extra_conditions": [ratio(q("trace_at", "tree", [39], t_ms=10.0), q("trace_at", "tree", [80], t_ms=10.0), between(0.98, 1.02)),
                             cond(q("trace_max", "tree", [0], window=W(0.0, 10.0)), le(0.0)),
                             cond(q("trace_max", "tree", [60], window=W(0.0, 10.0)), approx(8.93, 0.05))]})
    steps.append({"id": "move_input", "title": "Try: inject on the far branch", "run_ms": 10.0,
        "controls": {"visible": [{"pop": "tree", "name": "inj1_comp"}],
                     "changeable": [{"pop": "tree", "name": "inj1_comp", "min": 0.0, "max": 159.0, "step": 1.0}]},
        "body": {"type": "manipulation",
                 "instruction": "Move the injection from compartment 60 (segment 2) to compartment 140 (segment 4) and run.",
                 "expect_params": [{"pop": "tree", "name": "inj1_comp", "value": 140.0, "tol": 0.1}],
                 "conditions": [],
                 "explanation": "The peak at the new site is the same 8.93 mV, but only a tenth of a millivolt reaches the middle of segments 1 and 2. In a branched dendrite the place of a synapse decides how much of it the rest of the cell sees."},
        "extra_conditions": [cond(q("trace_max", "tree", [140], window=W(0.0, 10.0)), approx(8.93, 0.05)),
                             cond(q("trace_max", "tree", [20], window=W(0.0, 10.0)), le(0.2))],
        "solution": [{"pop": "tree", "name": "inj1_comp", "value": 140.0}]})
    steps.append({"id": "neuron_check", "title": "Check: a whole neuron", "run_ms": T,
        "body": {"type": "checkpoint", "conditions": [],
                 "on_fail": "With 2000 pA for 2 ms into the soma the neuron should fire one spike that reaches the end of the axon.",
                 "explanation": "The population neuron puts it together (book section 6.10): a soma, a 20 um cylinder with the area of a 20 um sphere, two passive 1 mm dendrites and a 4 mm Hodgkin-Huxley axon. A 2 nA pulse into the soma fires it; the spike runs down the axon and reaches the end (compartment 180) about 8 ms later. The passive dendrites only feel a small echo."},
        "extra_conditions": [cond(q("crossing_count", "neuron", [0], window=W(0.0, T), level=0.0), approx(1.0, 0.0)),
                             cond(q("crossing_count", "neuron", [180], window=W(0.0, T), level=0.0), approx(1.0, 0.0)),
                             cond(q("trace_max", "neuron", [40], window=W(0.0, T)), le(-40.0))]})
    steps.append({"id": "threshold", "title": "Challenge: find a current too weak to fire", "run_ms": T,
        "controls": {"visible": [{"pop": "neuron", "name": "inj1_amp"}],
                     "changeable": [{"pop": "neuron", "name": "inj1_amp", "min": 0.0, "max": 3000.0, "step": 50.0}]},
        "body": {"type": "challenge",
                 "goal": "Lower the soma current inj1_amp until the neuron no longer fires.",
                 "conditions": [],
                 "hints": ["The soma also has to charge the dendrites and the axon next to it.", "Try 100 pA."],
                 "explanation": "Somewhere between 100 and 200 pA the 2 ms pulse stops being enough. Part of the current flows away into the dendrites and the axon, so a compartmental neuron needs more current than an isolated soma of the same size."},
        "extra_conditions": [cond(q("crossing_count", "neuron", [0], window=W(0.0, T), level=0.0), approx(0.0, 0.0))],
        "solution": [{"pop": "neuron", "name": "inj1_amp", "value": 100.0}]})
    steps.append({"id": "wrap_up", "title": "Reflect: why compartments?",
        "body": {"type": "reflection",
                 "prompt": "Why does a myelinated axon need two kinds of compartment, and what goes wrong if you model each myelinated stretch as a single compartment?",
                 "model_answer": "Nodes and internodes have different membranes: nodes are short and packed with channels, internodes are long, passive and have tiny capacitance. A compartment assumes one voltage, but over a 2 mm internode the voltage changes a lot while the spike passes, so one compartment cannot represent the spread from node to node. The book therefore cuts each internode into ten 0.2 mm compartments and uses a single 3 um compartment per node."}})
    lesson = {
        "schema": 1, "id": "bionet.lesson.15_book_ch6_compartments", "engine": "julia", "version": "0.1.0",
        "title": "Compartments: myelin, branches and a whole neuron",
        "summary": "Build neurons from compartments of different size and membrane: see how one coarse compartment distorts a spike, how myelin makes spikes jump from node to node, how branches are solved with the Hines numbering, and fire a neuron made of soma, dendrites and axon.",
        "misconception": {"statement": "A spike travels down any axon at the same speed, and the shape of the neuron does not matter for what it computes.",
                          "why_plausible": "Network models usually replace axons by a fixed delay and neurons by points, and that is often good enough.",
                          "correct_view": "Myelin speeds conduction about tenfold and losing it can block conduction completely; in a branched dendrite the place of an input decides how much of it reaches the rest of the cell.",
                          "how_attacked": "You measure saltatory conduction, strip the myelin from one internode and watch the spike die, and move an input between branches."},
        "learning_goals": ["Choose compartment lengths with the d-lambda rule (40 um for a 1 um axon) and recognise the error of an oversized compartment.",
                           "Explain saltatory conduction and measure the speed-up of a myelinated axon (about 12 times here).",
                           "Describe the Hines numbering and why it keeps the solve O(n) on a branched tree.",
                           "Assemble a neuron from soma, dendrites and axon and find its firing threshold."],
        "components": ["bionet.cable_hh", "bionet.cable_passive"],
        "references": ["Maida AS (2025 draft) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience. Chapter 6, pp. 203-251.",
                       "Hines M (1984) Efficient computation of branched nerve equations. Int J Biomed Comput 15:69-76.",
                       "Moore JW, Joyner RW, Brill MH, Waxman SD, Najar-Joa M (1978) Simulations of conduction in uniform myelinated fibers. Biophys J 21:147-160.",
                       "Carnevale NT, Hines ML (2006) The NEURON Book. Cambridge University Press."],
        "book": {"items": ["6.1", "6.2", "6.6", "6.7", "6.8", "6.9", "6.10", "6.12"], "figures": ["6.8", "6.10", "6.13", "6.15", "6.16"], "pages": [204, 207, 219, 220, 225, 231, 233, 237]},
        "network": {"dt_ms": 0.025, "seed": 1, "projs": [],
                    "pops": [{"id": "axon_big", "size": 100, "component": "bionet.cable_hh", "params": pairs(big)},
                             {"id": "myelin", "size": 189, "component": "bionet.cable_hh", "params": pairs(my)},
                             {"id": "tree", "size": 160, "component": "bionet.cable_passive", "params": pairs(tree)},
                             {"id": "neuron", "size": 181, "component": "bionet.cable_hh", "params": pairs(neuron)}]},
        "record": {"duration_ms": T, "probes": [{"pop": "axon_big", "state": "v", "neurons": [12, 24, 73, 87]},
                                                {"pop": "myelin", "state": "v", "neurons": [10, 30, 50, 61, 72, 83, 138, 188]},
                                                {"pop": "tree", "state": "v", "neurons": [0, 20, 39, 60, 80, 140, 159]},
                                                {"pop": "neuron", "state": "v", "neurons": [0, 40, 106, 156, 180]}]},
        "steps": steps,
        "recap": ["Compartments should be at most a tenth of lambda_100; one 200 um compartment visibly distorts a spike.",
                  "Myelin makes the spike jump from node to node, about 12 times faster here; losing it from one internode blocks conduction.",
                  "The Hines numbering keeps the implicit solve O(n) on any tree.",
                  "A neuron is soma plus dendrites plus axon; current leaking into them raises the soma's threshold."],
        "quiz": [{"question": "What does myelin change in the membrane of an internode?",
                  "options": ["It adds sodium channels", "It lowers capacitance and leak", "It raises the axial resistance", "It shortens the axon"], "correct": 1,
                  "why": "Many wrapped layers act like capacitors and resistors in series: capacitance and leak drop about 200-fold (book section 6.5.2)."},
                 {"question": "In a Hines-numbered tree, how many entries right of the diagonal does a row have?",
                  "options": ["None", "At most one", "Exactly two", "As many as the compartment has children"], "correct": 1,
                  "why": "Children are numbered before their parent, and every compartment has at most one parent."},
                 {"question": "Why does the compartmental neuron need more current to fire than its soma alone would?",
                  "options": ["The axon has fewer channels", "Current leaks into the dendrites and axon", "The soma is too small", "The electrode is too slow"], "correct": 1,
                  "why": "The soma is coupled to the dendrites and axon, which draw part of the injected current."}],
        "layout": {"axon_big": [100.0, 120.0], "myelin": [400.0, 120.0], "neuron": [400.0, 380.0], "tree": [100.0, 380.0]},
    }
    write(root, "15_book_ch6_compartments", lesson)

if __name__ == "__main__":
    lesson14(sys.argv[1])
    lesson15(sys.argv[1])
