"""Unit 5 lessons t05_09 .. t05_13 (full cable solver, Figs 5.12-5.17, tridiagonal solvers)."""
from common import *
from u05a import svg
from u05b import rod

U = "u05_cables"
N401 = merge(PASSIVE_BASE, seg(1, ncomp=401, len_um=10025.0, radius_um=2.0, bc0=1, bc1=1))


# ======================================================================== t05_09
def t05_09():
    cab = cable("cable", 401, merge(N401, inj(1, comp=160, amp=100.0)))
    net = {"dt_ms": 0.31, "seed": 1, "pops": [cab], "projs": []}
    probes = [0, 1, 2, 3, 150, 155, 159, 160, 161, 165, 170, 199, 200, 201, 240, 397, 398, 399, 400]
    rec = {"duration_ms": 150.0, "probes": [{"pop": "cable", "state": "v", "neurons": probes}]}
    T = 150.0
    fe = [{"pop": "cable", "name": "theta", "value": 0.0}]
    steps = [
        narr("add_terms", "Add leak and input",
             "The full cable adds two terms to the heat equation: the leak, -g_m V, and the injected current.\n\n"
             "With real units the update needs two numbers. delta = dt a / (2 r_L c_m dx squared) couples the neighbours. "
             "phi = dt / c_m converts membrane currents into voltage steps.\n\n"
             "The lab cable is the book's Fig 5.12 dendrite: 10 mm, radius 2 um, 401 points 25 um apart, 100 pA at x = -1 mm."),
        pred_num("predict_delta", "Compute delta",
                 "dt = 0.31 ms, dx = 25 um, a = 2 um, r_L = 200 ohm cm, c_m = 1 uF per cm2. What is delta?",
                 24.8, 1.0, "dimensionless",
                 "delta = 0.31 x 0.0002 / (2 x 200 x 1 x 0.0000063) = 24.8. That is 50 times the forward-Euler limit of 1/2. "
                 "Only an implicit method can take this step."),
        check("fe_ok", "Forward Euler just inside the limit",
              [C(at("cable", 160, T), approx(7.96, 0.08), pin=True),
               D(at("cable", 200, T), at("cable", 201, T), between(0.06, 0.09), pin=True)],
              "Run forward Euler (theta = 0) at dt = 0.0062 ms for 150 ms. That is 24,194 steps; give it a moment.",
              "At dt = 0.0062 ms, 4 delta + phi g_m is just below 2. Forward Euler is stable and reaches 7.96 mV under the input. "
              "At x = 0 the voltage falls smoothly away from the input: 0.07 mV from one point to the next.",
              dt_ms=0.0062, run_ms=T, setup=fe),
        check("fe_bad", "Forward Euler just outside the limit",
              [D(at("cable", 200, T), at("cable", 201, T), lt(0.0), pin=True)],
              "Run forward Euler at dt = 0.00625 ms for 150 ms.",
              "One percent more step and 4 delta + phi g_m is 2.0003. At x = 0 the point is now 0.74 mV below its neighbour farther from the input. "
              "The true voltage can never do that. A zig-zag has grown over 24,000 steps, and it keeps growing. The book calls it catastrophic.",
              dt_ms=0.00625, run_ms=T, setup=fe),
        check("cn_big_step", "Crank-Nicolson's big step",
              [C(at("cable", 160, T), approx(7.96, 0.08), pin=True),
               C(q("trace_min", "cable", [397, 398, 399, 400], window=(100, 150)), ge(-0.01))],
              "Run Crank-Nicolson at dt = 0.31 ms for 150 ms: only 484 steps.",
              "The same 7.96 mV with 50 times fewer steps. The analytic peak on an infinite cable is I R_lambda / 2 = 7.96 mV.",
              dt_ms=0.31, run_ms=T, instruments=[i_trace([("cable", [160, 200, 240])], "Voltage at -1, 0 and +1 mm")]),
        narr("inputs_both_levels", "Inputs at both time levels",
             "In Crank-Nicolson the input is averaged over the old and the new time: (1 - theta) i(old) + theta i(new). "
             "With a steady input that makes no difference. With a changing input it matters (lesson t05_11)."),
        reflect("units_care", "Units",
                "The book warns you to be careful with units here. Name one quantity that must come out dimensionless.",
                "delta, and also phi times g_m. They multiply voltages to give voltages, so they must have no units."),
    ]
    mis = {"statement": "The heat-equation stability rule carries over unchanged.",
           "why_plausible": "The cable equation looks like the heat equation plus small extra terms.",
           "correct_view": "With physical units the limit is on delta = dt a / (2 r_L c_m dx squared) and the leak: 4 delta + phi g_m <= 2 (Maida pp. 172-174). Thin cables with low r_L need much smaller steps.",
           "how_attacked": "predict_delta computes delta for the book's step; fe_ok and fe_bad straddle the real limit at 0.0062 versus 0.00625 ms."}
    meta = {"add_terms": ms(["S1"], "add-terms", widgets=["w_delta_phi"]),
            "predict_delta": ms(["S2"], "add-terms", widgets=["w_delta_phi"]),
            "fe_ok": ms(["S3"], "fe-limit"),
            "fe_bad": ms(["S3"], "fe-limit"),
            "cn_big_step": ms(["S4"], "cn-step", note="Compared at 150 ms (steady state) with the forward-Euler run of fe_ok; cross-run comparison is not expressible."),
            "inputs_both_levels": ms(["S5"], "cn-step"),
            "units_care": ms(["S6"], "cn-step")}
    d = build("t05_09_full_cable_solver", U, "A solver for the full cable",
              "Add the leak and the input to the grid solver. You compute the coupling number delta, straddle forward Euler's real limit, and let Crank-Nicolson take 50 times bigger steps.",
              mis, ["Add leak and injection to the grid update.",
                    "Identify delta and phi, and use 4 delta + phi g_m <= 2 for forward Euler.",
                    "Assemble the Crank-Nicolson update with theta-weighted inputs."],
              ["bionet.cable_passive"], net, rec, {"cable": [300.0, 0.0]},
              {"items": ["5.11"], "figures": [], "pages": [172, 176]}, steps,
              ["The full update needs delta (coupling) and phi = dt / c_m (membrane).",
               "Forward Euler needs 4 delta + phi g_m <= 2.",
               "Crank-Nicolson averages inputs over both time levels and takes big steps safely."],
              [quiz("phi = ...", ["dt / c_m", "c_m / dt", "dt / dx squared"], 0, "phi turns a current density into a voltage change over one step."),
               quiz("Forward Euler needs roughly delta <= ...", ["1/2", "50", "24.8"], 0, "With a small leak, 4 delta <= 2.")],
              meta, ["t05_08_cn_boundaries"], references=["Chapter 5, pp. 172-176."], labs=["14_book_ch5_cable"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_delta_phi", "title": "The constants of the cable update (Table 5.2)",
               "caption": "Change the step and the grid. See eta, delta and phi, and whether forward Euler would survive.",
               "vars": [{"name": "dtm", "label": "time step", "unit": "ms", "min": 0.001, "max": 1.0, "step": 0.0001, "value": 0.31, "log": True},
                        {"name": "dx_um", "label": "grid spacing", "unit": "um", "min": 5, "max": 100, "step": 1, "value": 25},
                        {"name": "a_um", "label": "radius", "unit": "um", "min": 0.5, "max": 10, "step": 0.5, "value": 2},
                        {"name": "rL", "label": "r_L", "unit": "ohm cm", "min": 30, "max": 400, "step": 1, "value": 200}],
               "consts": [{"name": "cm", "value": 1.0, "unit": "uF/cm2", "label": "c_m"}, {"name": "gm", "value": 0.05, "unit": "mS/cm2", "label": "g_m"}],
               "outputs": [{"name": "eta", "label": "eta = dt / dx squared", "unit": "ms/cm2", "expr": "dtm / (dx_um * 1e-4)^2", "digits": 1},
                           {"name": "delta", "label": "delta", "expr": "dtm * a_um * 1e-4 / (2 * rL * cm * (dx_um * 1e-4)^2) * 1e3", "digits": 3},
                           {"name": "phig", "label": "phi g_m", "expr": "dtm / cm * gm", "digits": 4},
                           {"name": "fe_ok", "label": "forward Euler stable (1 = yes)", "expr": "4 * delta + phig <= 2 ? 1 : 0", "digits": 0}],
               "questions": [{"id": "limit", "prompt": "Find the largest step (ms) that keeps forward Euler stable on the book's grid.",
                              "answer": {"value": 0.0062, "tol": 0.0002, "unit": "ms"}}]})


# ======================================================================== t05_10
def t05_10():
    i1 = cable("input1", 401, merge(N401, inj(1, comp=160, amp=100.0)))
    i2 = cable("input2", 401, merge(N401, inj(1, comp=240, amp=100.0)))
    bo = cable("both", 401, merge(N401, inj(1, comp=160, amp=100.0), inj(2, comp=240, amp=100.0)))
    net = {"dt_ms": 0.31, "seed": 1, "pops": [i1, i2, bo], "projs": []}
    rec = {"duration_ms": 150.0, "probes": [{"pop": "input1", "state": "v", "neurons": [160, 200, 240]},
                                             {"pop": "input2", "state": "v", "neurons": [160, 200, 240]},
                                             {"pop": "both", "state": "v", "neurons": list(range(401))}]}
    T = 150.0
    steps = [
        narr("intro", "The book's Fig 5.12, live",
             "Three copies of the book's dendrite: input1 gets 100 pA at x = -1 mm, input2 at x = +1 mm, both gets the two together.\n\n"
             "Crank-Nicolson with dt = 0.31 ms runs them for 150 ms. Watch the voltage build up from rest."),
        pred_choice("predict_time", "Guess: how long to settle?",
                    "The membrane time constant is 20 ms. Roughly when is the cable at its steady state?",
                    ["At 20 ms", "At about 100 ms", "Never"], 1,
                    "A cable settles more slowly than a single RC circuit. After about 5 tau, 100 ms, it is within a few percent."),
        check("steady", "Steady state (Fig 5.12)",
              [C(at("both", 240, T), approx(9.03, 0.09), pin=True),
               C(at("both", 200, T), approx(5.86, 0.06), pin=True)],
              "Run the lesson network as it is.",
              "9.03 mV under each input and 5.86 mV between them: the analytic answer of lesson t05_04, now from a time-stepping solver.",
              run_ms=T, instruments=[i_profile("both", [10, 30, 150], "Voltage along the dendrite")]),
        check("time_courses", "Time courses (Fig 5.13)",
              [D(at("input1", 200, T), at("input2", 200, T), approx(0.0, 1e-5)),
               C(at("input2", 240, T), approx(7.96, 0.08), pin=True),
               C(at("input1", 240, T), approx(1.08, 0.03), pin=True),
               R(at("both", 240, 100), at("both", 240, T), ge(0.95), pin=True),
               R(at("input2", 240, 20), at("input2", 240, T), ge(0.75), pin=True),
               R(at("input1", 240, 20), at("input1", 240, T), le(0.6), pin=True)],
              "Run the lesson network as it is.",
              "At x = +1 mm the local input gives 7.96 mV and the remote one 1.08 mV. By 20 ms the local response is past 80% of its final value. "
              "The remote one is not even halfway. Distance slows a signal as well as shrinking it.",
              run_ms=T, instruments=[i_space_time("both", "Voltage along the dendrite over time"),
                                     i_trace([("input1", [240]), ("input2", [240])], "Remote and local input at +1 mm")]),
        narr("cost", "50 times fewer steps",
             "Crank-Nicolson took 484 steps. Forward Euler would need 24,194 steps of 0.0062 ms for the same 150 ms. "
             "Same answer, 50 times less work."),
        narr("erratum", "Caption slip",
             "The caption of Fig 5.13 says the cable settles after 100 sec. It means 100 ms. "
             "The appendix code also mixes up the units of g_m and the area. We use g_m = 0.05 mS per cm2 and area 2 pi a dx = 314 um2."),
        reflect("remote_slow", "Why is the remote input slower?",
                "Why does the voltage from the far input rise more slowly?",
                "Its current must first charge the membrane along the way. The capacitance of the cable in between delays and smooths the signal."),
    ]
    mis = {"statement": "A distant input never reaches the other site.",
           "why_plausible": "The steady profile looks like two separate bumps.",
           "correct_view": "It does arrive, but small (about 1 mV 2 mm away versus 8 mV locally) and slower (Maida Figs 5.12-5.13, pp. 177-178).",
           "how_attacked": "time_courses compares the local and the remote input at the same place over time."}
    meta = {"intro": ms(anchor="fig-512"),
            "predict_time": ms(["S1"], "fig-512"),
            "steady": ms(["S2"], "fig-512", figures=["5.12"], requires=["instrument:profile"]),
            "time_courses": ms(["S3"], "fig-513", figures=["5.12", "5.13"], requires=["instrument:space_time"]),
            "cost": ms(["S4"], "cost"),
            "erratum": ms(["S5"], "cost"),
            "remote_slow": ms(["S6"], "fig-513")}
    build("t05_10_constant_input", U, "Two steady inputs on a real dendrite",
          "Reproduce the book's Figs 5.12 and 5.13 with Crank-Nicolson. You watch two inputs build up, compare a near and a far input, and count the steps saved.",
          mis, ["Reproduce Figs 5.12 and 5.13 with a time-stepping solver.",
                "See the approach to steady state in about 5 tau.",
                "Compare the costs of Crank-Nicolson and forward Euler."],
          ["bionet.cable_passive"], net, rec, {"input1": [300.0, 0.0], "input2": [300.0, 140.0], "both": [300.0, 280.0]},
          {"items": ["5.11", "5.12"], "figures": ["5.12", "5.13"], "pages": [176, 178]}, steps,
          ["The numerical steady state matches the analytic one: 9.03 and 5.86 mV.",
           "The cable settles in about 5 tau.",
           "Remote inputs arrive smaller and later; Crank-Nicolson needs 50 times fewer steps here."],
          [quiz("Steady state needs about...", ["1 tau", "5 tau", "50 tau"], 1, "After 5 tau, 100 ms here, the cable is within a few percent of its final state."),
           quiz("The voltage 2 mm from a 100 pA input on this dendrite is about...", ["8 mV", "1 mV", "0 mV"], 1,
                "7.96 mV times exp(-2) = 1.08 mV.")],
          meta, ["t05_09_full_cable_solver", "t05_04_superposition"], needs=("L-cable", "L-instruments"), references=["Chapter 5, pp. 176-178."], labs=["14_book_ch5_cable"])


# ======================================================================== t05_11
ALPHA_AMP = 551.8192


def t05_11():
    n = 241
    cab = cable("cable", n, merge(PASSIVE_BASE, seg(1, ncomp=n, len_um=6025.0, radius_um=2.0, bc0=1, bc1=1),
                                  inj(1, comp=120, kind=1, amp=ALPHA_AMP, tau=0.5)))
    net = {"dt_ms": 0.05, "seed": 1, "pops": [cab], "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": "cable", "state": "v", "neurons": list(range(n))}]}
    T = 10.0
    wb = (0, 9.9)
    steps = [
        narr("intro", "A brief input",
             "So far the inputs were steady. A synapse gives a brief pulse of current instead. "
             "Here an alpha-shaped current, peaking at 0.5 ms, enters the middle of a 6 mm dendrite.\n\n"
             "Probes sit at the input (0 mm), 1 mm and 2 mm away."),
        pred_choice("predict_far", "Guess: one millimetre away",
                    "The input current peaks at 0.5 ms. When does the voltage 1 mm away reach its peak?",
                    ["At 0.5 ms", "At about 1 ms", "At about 7 ms"], 2,
                    "The pulse must charge 1 mm of membrane on its way. The peak there comes many milliseconds later."),
        check("fig514a", "Later and smaller (Fig 5.14a)",
              [C(tmax("cable", 120, *wb), approx(8.93, 0.1), pin=True),
               D(tmax("cable", 120, *wb), tmax("cable", 160, *wb), gt(7.0), pin=True),
               D(tmax("cable", 160, *wb), tmax("cable", 200, *wb), gt(0.5), pin=True),
               C(xtime("cable", 160, *wb, level=0.05), between(1.4, 1.9), pin=True),
               C(xtime("cable", 200, *wb, level=0.05), between(5.5, 6.5), pin=True),
               D(at("cable", 160, 7.0), at("cable", 160, 4.0), gt(0.0), pin=True),
               D(at("cable", 160, 7.0), at("cable", 160, 9.9), gt(0.0), pin=True),
               D(at("cable", 200, 9.9), at("cable", 200, 8.0), gt(0.0), pin=True)],
              "Run the lesson network as it is.",
              "The input site peaks at 8.9 mV at 1.1 ms. At 1 mm the voltage starts to move after about 1.6 ms and peaks near 7 ms at only 1 mV. "
              "At 2 mm it starts after 6 ms and is still rising at 10 ms. Farther means later, smaller and broader.",
              run_ms=T, instruments=[i_trace([("cable", [120, 160, 200])], "Voltage at 0, 1 and 2 mm")]),
        check("fig514b", "Spreading out (Fig 5.14b)",
              [C(at("cable", 120, 2.5), approx(6.2, 0.2), pin=True),
               C(at("cable", 120, 9.9), approx(1.6, 0.1), pin=True),
               R(at("cable", 160, 2.5), at("cable", 120, 2.5), lt(0.4), pin=True),
               R(at("cable", 160, 9.9), at("cable", 120, 9.9), gt(0.5), pin=True)],
              "Run the lesson network as it is.",
              "At 2.5 ms the profile is a tall, narrow hill. By 10 ms it is low and wide: 1 mm away the voltage is now over half of the centre's.",
              run_ms=T, instruments=[i_profile("cable", [2.5, 9.9], "Profiles at 2.5 and 10 ms")]),
        narr("outlasts", "The voltage lingers",
             "The input current is nearly over by 2.5 ms, but the voltage lingers to 10 ms and beyond. "
             "The membrane capacitance stores the charge and releases it slowly."),
        pred_choice("predict_big_step", "Guess: a lazy step",
                    "dt = 0.31 ms was fine for steady inputs. Will it also catch the 8.9 mV peak of this brief input?",
                    ["Yes, Crank-Nicolson is accurate", "No, the peak comes out clearly too low"], 1,
                    "A step of 0.31 ms is too coarse for a current that rises and falls within about 2 ms."),
        check("big_step", "Too big a step for a fast input",
              [C(tmax("cable", 120, 0, 9.9), lt(8.8), pin=True)],
              "Run with dt = 0.31 ms.",
              "The peak comes out 8.69 instead of 8.93 mV, about 3% too low. Stable, yes. But a 0.31 ms step cannot follow an input that peaks at 0.5 ms.",
              dt_ms=0.31, run_ms=9.92),
        challenge("reach_far", "Challenge: be felt 1 mm away",
                  "Make the voltage 1 mm from the input peak at 2 mV or more within 10 ms. Change only the input amplitude.",
                  [("cable", "inj1_amp", 100.0, 3000.0, 50.0)],
                  [C(tmax("cable", 160, *wb), ge(2.0))],
                  ["The cable is linear: every voltage scales with the amplitude.",
                   "The 1 mm peak was about 1 mV at 552 pA, so you need about twice the current."],
                  "About 1150 pA does it. A synapse 1 mm out must be strong to be noticed at all.",
                  [("cable", "inj1_amp", 1150.0)], run_ms=T),
        reflect("dendrite_distance", "Far synapses",
                "What does this mean for a synapse far out on a dendrite?",
                "Its effect at the soma is smaller, later and spread out in time. Distant inputs sum over a longer window but count less."),
    ]
    mis = {"statement": "A synaptic input arrives everywhere at once with the same shape.",
           "why_plausible": "Wires carry signals almost instantly and unchanged.",
           "correct_view": "Farther away the response is later, smaller and broader (Maida Fig 5.14, p. 179). The cable filters brief inputs.",
           "how_attacked": "predict_far asks when the 2 mm peak comes; fig514a measures the peaks and their timing at 0, 1 and 2 mm."}
    meta = {"intro": ms(anchor="brief"),
            "predict_far": ms(["S1"], "brief"),
            "fig514a": ms(["S2"], "brief", figures=["5.14"]),
            "fig514b": ms(["S3"], "spread", figures=["5.14"], requires=["instrument:profile"]),
            "outlasts": ms(["S4"], "spread"),
            "predict_big_step": ms(["S5"], "step"),
            "big_step": ms(["S5"], "step", note="Plan manipulation realised as a checkpoint: dt is set by the step (learners cannot change dt)."),
            "reach_far": ms(anchor="brief", note="Bonus lab (user mandate)."),
            "dendrite_distance": ms(["S6"], "spread")}
    build("t05_11_alpha_input", U, "A brief input spreading along a cable",
          "A brief synaptic current enters a dendrite. You watch the voltage arrive later, smaller and broader with distance, and find out why brief inputs need small steps.",
          mis, ["See delay and attenuation grow with distance.",
                "See the voltage outlast the input.",
                "Explain why time-varying input needs smaller steps."],
          ["bionet.cable_passive"], net, rec, {"cable": [300.0, 0.0]},
          {"items": ["5.13"], "figures": ["5.14"], "pages": [178, 179]}, steps,
          ["Attenuation and delay grow with distance from the input.",
           "Responses broaden and outlast the input.",
           "The time step must resolve the input: 0.05 ms here, not 0.31 ms."],
          [quiz("1 mm from this input the peak is about...", ["8.9 mV", "1 mV", "6 mV"], 1, "It drops to about 1 mV, and comes near 7 ms."),
           quiz("Why does the voltage outlast the current?", ["The capacitance stores charge", "Channels stay open", "The ends reflect it"], 0,
                "The cable is passive: only the membrane capacitance can hold the charge.")],
          meta, ["t05_10_constant_input", "t03_03_alpha_conductance"], needs=("L-cable", "L-instruments"), references=["Chapter 5, pp. 178-179."], labs=["14_book_ch5_cable"])


# ======================================================================== t05_12
def hh_axon(id, pulse=2000.0, n=101):
    return cable(id, n, merge(HH_BASE, seg(1, ncomp=n, len_um=40.0 * n, radius_um=1.0, bc0=2, bc1=2),
                              inj(1, comp=0, kind=3, amp=pulse, t0=0.0, tau=0.5),
                              inj(2, comp=n - 1, kind=3, amp=pulse, t0=0.0, tau=0.5)), hh=True)


def t05_12():
    net = {"dt_ms": 0.02, "seed": 1, "pops": [hh_axon("axon")], "projs": []}
    rec = {"duration_ms": 8.0, "probes": [{"pop": "axon", "state": "v", "neurons": list(range(101))}]}
    T = 8.0
    w = (0, 8)
    steps = [
        narr("active_cable", "Add the channels",
             "Replace the passive leak with the full Hodgkin-Huxley currents at every point. Each point gets its own gates m, h and n.\n\n"
             "The equation becomes nonlinear, so the matrices change every step. "
             "BioNet updates the gates first and then solves the cable with Crank-Nicolson.\n\n"
             "The lab axon: 4 mm, radius 1 um, 101 compartments, with a short kick at both ends at t = 0."),
        pred_choice("predict_decouple", "Guess: cut the core",
                    "Make the core resistance enormous so neighbours cannot talk. The two end compartments still get a kick. What happens?",
                    ["The spike still travels", "Only the two kicked compartments fire; the rest stay at rest", "Nothing fires at all"], 1,
                    "With no coupling every compartment is a separate Chapter 4 patch. Only kicked patches fire."),
        check("decouple", "A sanity check: 101 separate patches",
              [C(xcount("axon", 0, *w), approx(1, 0)), C(xcount("axon", 50, *w), approx(0, 0)), C(xcount("axon", 1, *w), approx(0, 0))],
              "Run with r_L = 1,000,000 ohm cm and gentle 200 pA kicks (the step sets these).",
              "The end compartments fire on their own and nothing else moves. Setting the coupling to zero is a handy test of any cable code.",
              run_ms=T, setup=[{"pop": "axon", "name": "rL", "value": 1000000.0},
                               {"pop": "axon", "name": "inj1_amp", "value": 200.0}, {"pop": "axon", "name": "inj2_amp", "value": 200.0}]),
        pred_choice("predict_collision", "Guess: head-on",
                    "Back to the normal axon. Spikes start at both ends and run toward the middle. When they meet, what happens?",
                    ["They pass through each other", "They annihilate", "They bounce back"], 1,
                    "Behind each spike the sodium channels are inactivated. Neither spike can enter the stretch the other just used."),
        check("propagation", "Speed and shape",
              [C(xvel("axon", 12, 37, 1.0, *w), approx(0.473, 0.01), pin=True),
               D(tmax("axon", 25, *w), tmax("axon", 37, *w), approx(0.0, 2.0), pin=True),
               C(tmin("axon", 25, 3, 8), between(-78, -72), pin=True)],
              "Run the lesson network as it is.",
              "0.47 mm per ms between 0.5 and 1.5 mm, with the same peak (about 38 mV) everywhere: constant speed and shape. "
              "Behind the spike the voltage undershoots to about -76 mV.",
              run_ms=T, instruments=[i_space_time("axon", "Two spikes on a collision course"),
                                     i_trace([("axon", [25, 50])], "Voltage at 1 and 2 mm")]),
        check("annihilation", "They vanish",
              [C(xcount("axon", 0, *w), approx(1, 0)), C(xcount("axon", 100, *w), approx(1, 0)),
               C(xcount("axon", 50, *w), approx(1, 0)),
               C(xtime("axon", 50, *w), between(4.0, 5.0), pin=True),
               D(tmax("axon", 50, *w), tmax("axon", 25, *w), gt(0.0), pin=True)],
              "Run the lesson network as it is.",
              "The spikes meet in the middle at about 4.4 ms and both disappear. Every compartment fires exactly once. "
              "The collision point peaks a little higher, because it is charged from both sides.",
              run_ms=T, instruments=[i_profile("axon", [3.0, 4.5], "Profiles at 3 and 4.5 ms")]),
        check("bigger_step", "A bigger step: dt = 0.1 ms",
              [C(xvel("axon", 12, 37, 1.0, *w), between(0.425, 0.52), pin=True)],
              "Run with dt = 0.1 ms.",
              "The speed changes by about 2%. A spike's upstroke takes about 0.5 ms, so 0.1 ms steps still resolve it. Much larger steps would not.",
              dt_ms=0.1, run_ms=T),
        challenge("thicker_faster", "Challenge: thicker is faster",
                  "Make the spike travel at 0.55 mm per ms or faster. You may change the radius and the kicks.",
                  [("axon", "seg1_radius_um", 0.5, 3.0, 0.25), ("axon", "inj1_amp", 500.0, 8000.0, 250.0), ("axon", "inj2_amp", 500.0, 8000.0, 250.0)],
                  [C(xvel("axon", 12, 37, 1.0, *w), ge(0.55))],
                  ["Speed grows roughly with the square root of the radius (standard cable theory, not derived in the book).",
                   "A thicker axon has more membrane to charge: if nothing fires, give it a bigger kick."],
                  "A radius of 1.5 um gives about 0.58 mm per ms. The squid's giant axon is half a millimetre thick for exactly this reason.",
                  [("axon", "seg1_radius_um", 1.5)], run_ms=T),
        reflect("one_way", "One way only",
                "Spikes can travel both ways along an axon. Why do they normally go only one way?",
                "They start at the axon's initial segment, and the membrane just behind a moving spike is refractory, so it cannot re-ignite backwards."),
    ]
    mis = {"statement": "Two spikes meeting head-on pass through each other like waves.",
           "why_plausible": "Water waves and sound waves pass through each other.",
           "correct_view": "They annihilate: behind each spike the membrane is refractory because sodium channels are inactivated (Maida p. 186).",
           "how_attacked": "predict_collision asks what happens; annihilation counts exactly one crossing in every compartment."}
    meta = {"active_cable": ms(["S1"], "active-cable", figures=["5.15", "5.22", "5.23", "5.24"]),
            "predict_decouple": ms(["S2"], "decouple"),
            "decouple": ms(["S2"], "decouple", note="Plan narrative turned into a lab (user mandate): coupling ~0 via r_L = 1e6."),
            "predict_collision": ms(["S3"], "collision"),
            "propagation": ms(["S4"], "collision", figures=["5.16"], requires=["instrument:space_time"]),
            "annihilation": ms(["S5"], "collision", figures=["5.16", "5.17"], requires=["instrument:profile"]),
            "bigger_step": ms(["S6"], "robust", note="Plan manipulation realised as a checkpoint with dt_ms 0.1."),
            "thicker_faster": ms(["S7"], "robust"),
            "one_way": ms(["S8"], "robust")}
    build("t05_12_ap_propagation", U, "The action potential travels",
          "Put Hodgkin-Huxley channels on the cable and the spike travels by itself. You measure its speed, crash two spikes into each other, and race a thicker axon.",
          mis, ["Combine the cable with Hodgkin-Huxley channels.",
                "Measure constant speed and shape, and see two spikes annihilate.",
                "Check robustness to the step size, and speed up the spike with a thicker axon."],
          ["bionet.cable_hh"], net, rec, {"axon": [300.0, 0.0]},
          {"items": ["5.14", "5.15"], "figures": ["5.15", "5.16", "5.17"], "pages": [179, 186]}, steps,
          ["Hodgkin-Huxley channels plus the cable give a travelling spike.",
           "It keeps constant speed (0.47 mm per ms here) and shape.",
           "Refractoriness makes colliding spikes annihilate; thicker axons conduct faster."],
          [quiz("Colliding spikes...", ["Annihilate", "Double in size", "Pass through"], 0, "Each one runs into membrane the other has just made refractory."),
           quiz("On this axon the speed is about...", ["0.47 mm per ms, about 0.5 m/s", "40 m/s", "0.005 mm per ms"], 0,
                "Measured between 0.5 and 1.5 mm.")],
          meta, ["t05_08_cn_boundaries", "t04_06_hh_numerics"], needs=("L-cable", "L-instruments"), references=["Chapter 5, pp. 179-186."], labs=["14_book_ch5_cable"])


# ======================================================================== t05_13
def t05_13():
    net = {"dt_ms": 0.0012, "seed": 1, "pops": [rod("rod", 1.0)], "projs": []}
    rec = {"duration_ms": 0.0492, "probes": [{"pop": "rod", "state": "v", "neurons": list(range(21))}]}
    steps = [
        narr("three_diagonals", "Only three diagonals",
             "Every implicit step solves A V(new) = b. Our matrices have numbers only on the main diagonal and its two neighbours. "
             "Every other entry is zero. That makes them easy to solve."),
        narr("thomas_by_hand", "Eliminate, then substitute",
             "The Thomas algorithm works in two sweeps. Down: use each row to remove the entry below the diagonal in the next row. "
             "Up: the last row now has one unknown; solve it, then work back to the top.\n\n"
             "Step through a 5 by 5 example in the widget and predict the middle unknown."),
        pred_choice("predict_cost", "Guess: how does the cost grow?",
                    "Doubling the number of points doubles the work of the Thomas algorithm. What does general Gaussian elimination on a full matrix do?",
                    ["Doubles too", "About 8 times the work", "Stays the same"], 1,
                    "Full elimination costs about n cubed: doubling n gives 8 times the work."),
        narr("dominance", "Why it is safe",
             "Rounding errors could build up during elimination. They do not here. "
             "Each row's diagonal is at least as big as the rest of the row combined: the matrix is diagonally dominant."),
        check("huge_step", "Mission: an absurd step",
              [C(q("trace_max", "rod", window=(0.0, 5.0)), le(0.5)), C(q("trace_min", "rod", window=(0.0, 5.0)), ge(0.0)),
               C(at("rod", 10, 1.0), between(0.0, 0.5), pin=True)],
              "Run backward Euler at dt = 1.0, an eta of 400.",
              "Even at eta = 400 the solve stays calm: every value stays between 0 and 0.5. Diagonal dominance keeps the elimination safe.",
              dt_ms=1.0, run_ms=5.0),
        check("scaling", "Measured cost",
              [C(q("trace_max", "rod", window=(0.0, 0.048)), le(0.5))],
              "Run the rod as it is.",
              "The engine's statistics show the time per compartment and step staying flat from 100 to 10,000 compartments: linear cost.",
              run_ms=0.0492),
        narr("appendix_code", "Reading the book's code",
             "The book's appendices give Python and MATLAB versions of every solver. "
             "In the Python listing of Fig 5.18 the last diagonal entry of A should be 1, not -2 eta theta, to keep the right end clamped."),
        reflect("gpu", "What to parallelise",
                "On a graphics card, which part of an active-cable step runs easily in parallel, and which does not?",
                "Gate updates are independent per compartment and parallelise easily. The tridiagonal solve is sequential along the cable and becomes the bottleneck."),
    ]
    mis = {"statement": "Solving a matrix equation always costs n cubed.",
           "why_plausible": "That is the cost of general Gaussian elimination taught in every linear-algebra course.",
           "correct_view": "A tridiagonal system needs only O(n) work and memory with the Thomas algorithm (Maida pp. 195-201).",
           "how_attacked": "predict_cost contrasts the two growth rates; the w_thomas widget performs the O(n) sweeps by hand."}
    meta = {"three_diagonals": ms(["S1"], "three", widgets=["w_thomas"]),
            "thomas_by_hand": ms(["S2"], "thomas", widgets=["w_thomas"], figures=["5.25", "5.26"], requires=["widget:stepper"],
                                 note="Plan manipulation graded by the widget; the lesson format has no widget-graded metric, so it is a narrative plus widget predictions."),
            "predict_cost": ms(["S3"], "big-o", widgets=["w_big_o"]),
            "dominance": ms(["S4"], "dominance"),
            "huge_step": ms(["S4"], "dominance", note="Added lab (user mandate): diagonal dominance in action."),
            "scaling": ms(["S5"], "big-o", requires=["lane:L-tutorial-ui"], note="Needs per-population engine statistics shown by the app; skipped by the checker."),
            "appendix_code": ms(["S6"], "code", figures=["5.18", "5.19"]),
            "gpu": ms(["S7"], "code")}
    d = build("t05_13_tridiagonal", U, "Under the hood: tridiagonal solvers",
              "Open the engine room. You run the Thomas algorithm by hand, compare its cost with full elimination, and push a solver to an absurd step to see why it stays safe.",
              mis, ["Run the Thomas algorithm by hand on a small system.",
                    "Explain O(n) time and memory, against n cubed for a full matrix.",
                    "Check diagonal dominance, and know why the solve dominates on parallel hardware."],
              ["bionet.cable_passive"], net, rec, {"rod": [300.0, 0.0]},
              {"items": ["5.16"], "figures": ["5.18", "5.19", "5.25", "5.26"], "pages": [186, 202]}, steps,
              ["Thomas algorithm = forward elimination plus back substitution.",
               "It costs O(n) time and memory instead of n cubed.",
               "Diagonal dominance keeps it stable; on a GPU the solve is the sequential bottleneck."],
              [quiz("The Thomas algorithm's cost for n points grows like...", ["n", "n cubed", "n squared"], 0, "One sweep down and one back up, a fixed amount of work per row."),
               quiz("Diagonal dominance means...", ["Each diagonal entry is at least the sum of the other entries in its row, in size", "All entries are equal", "The matrix is symmetric"], 0,
                    "It is the property that keeps elimination from amplifying rounding errors.")],
              meta, ["t05_07_backward_euler"], needs=("L-tutorial-ui", "L-cable"), references=["Chapter 5, pp. 186-202."], labs=["14_book_ch5_cable"])
    # backward-Euler matrix of Fig 5.26 style: 5 x 5 with eta = 0.48
    eta = 0.48
    widget(d, {"schema": 1, "kind": "stepper", "id": "w_thomas", "title": "The Thomas algorithm, step by step",
               "caption": "A 5 by 5 backward-Euler system. Each Next performs one elimination or one substitution.",
               "algorithm": "thomas",
               "data": {"a": [-eta] * 4, "b": [1 + 2 * eta] * 5, "c": [-eta] * 4, "r": [0.1, 0.2, 0.3, 0.2, 0.1]},
               "predictions": [{"at_step": 7, "prompt": "What is the middle unknown x3? (Round to 3 decimals.)",
                                "answer": {"value": 0.2439, "tol": 0.001}}]})
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_big_o", "title": "Counting operations",
               "caption": "Two ways to count work. The book's example: 100 n + 20 n squared against n cubed.",
               "vars": [{"name": "nmax", "label": "largest n shown", "min": 10, "max": 200, "step": 1, "value": 60}],
               "outputs": [{"name": "cross", "label": "n where n cubed overtakes", "expr": "10 + 10 * sqrt(2)", "digits": 1}],
               "plot": {"type": "line", "x": {"var": "n", "from": 1, "to": "nmax", "n": 200},
                        "series": [{"label": "100 n + 20 n squared", "expr": "100 * n + 20 * n^2"}, {"label": "n cubed", "expr": "n^3", "style": "dashed"}],
                        "x_label": "n", "y_label": "operations"},
               "questions": [{"id": "cross", "prompt": "Where do the two curves cross?", "answer": {"value": 24.1, "tol": 1.0}}]})


if __name__ == "__main__":
    t05_09(); t05_10(); t05_11(); t05_12(); t05_13()
