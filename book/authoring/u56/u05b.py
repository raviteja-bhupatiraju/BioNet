"""Unit 5 lessons t05_05 .. t05_08 (the heat equation: FE, stability, BE, CN and boundaries)."""
from common import *

U = "u05_cables"
EXACT_048 = 0.2538220971264156   # semi-discrete exact v[10] at t = 0.048 (Dirichlet, 21 points)
EXACT_06 = 0.22515214915162074   # ... at t = 0.06


def rod(id, theta, sealed_left=False, fine=False):
    """Book PC problem: heat mode, triangle IC (peak 0.5), Dirichlet right end, left Dirichlet or ghost-sealed."""
    if fine:
        a, b = seg(1, ncomp=21, len_um=0.525, vi0=0.0, vi1=0.5), seg(2, parent=1, ncomp=20, len_um=0.5, vi0=0.475, vi1=0.0, bc1=1)
        size = 41
    else:
        a, b = seg(1, ncomp=11, len_um=0.55, vi0=0.0, vi1=0.5), seg(2, parent=1, ncomp=10, len_um=0.5, vi0=0.45, vi1=0.0, bc1=1)
        size = 21
    a[f"seg1_bc0"] = 2 if sealed_left else 1
    return cable(id, size, merge({"heat_mode": 1.0, "nseg": 2.0, "theta": theta, "v_init": 0.0, "spike_thresh": 200.0}, a, b))


def stencil_widget(d):
    widget(d, {"schema": 1, "kind": "stepper", "id": "w_stencil", "title": "Three points make a curvature",
               "caption": "Each point moves toward the average of its two neighbours. Press Next to take one forward-Euler step.",
               "algorithm": "stencil", "data": {"nx": 21, "eta": 0.48, "u0": [min(i, 20 - i) * 0.05 for i in range(21)], "n": 40},
               "predictions": [{"at_step": 1, "prompt": "The tip of the triangle sits above both neighbours. Will it go up or down?",
                                "answer": {"options": ["Up", "Down"], "correct": 1},
                                "explanation": "Above the neighbours' average means negative curvature, so it goes down."}]})


def matrix_widget(d, theta, wid="w_matrix", title="The update matrix"):
    widget(d, {"schema": 1, "kind": "stepper", "id": wid, "title": title,
               "caption": "The matrix behind one time step. Change the mesh ratio eta and see the entries change.",
               "algorithm": "matrix_fd", "data": {"nx": 21, "eta": 0.48, "theta": theta}})


# ======================================================================== t05_05
def t05_05():
    net = {"dt_ms": 0.0012, "seed": 1, "pops": [rod("rod", 0.0)], "projs": []}
    rec = {"duration_ms": 0.0492, "probes": [{"pop": "rod", "state": "v", "neurons": list(range(21))}]}
    steps = [
        narr("pc_problem", "The test problem",
             "Strip the cable equation to its core: dV/dt = d2V/dx2. The book calls this the passive cable problem.\n\n"
             "The rod has length 1 and its ends are held at 0. It starts as a triangle of voltage with a peak of 0.5 in the middle. "
             "All numbers are dimensionless here: no mV, no ms."),
        narr("second_difference", "Curvature from three points",
             "The curvature d2V/dx2 at a point is approximated by (left - 2 x middle + right) / dx squared.\n\n"
             "A point above its neighbours' average goes down. A point below goes up. "
             "Forward Euler then moves every point by dt times its curvature."),
        pred_choice("predict_steady", "Guess: where does it end?",
                    "The ends are held at 0. After a long time, what shape remains on the rod?",
                    ["The same triangle", "A flat line at 0", "A flat line at 0.25"], 1,
                    "Charge seeps out through the clamped ends until nothing is left. The profile sinks to 0 everywhere."),
        check("fe_run", "Run forward Euler",
              [C(at("rod", 10, 0.018), between(0.33, 0.36), pin=True),
               C(at("rod", 10, 0.048), between(0.24, 0.27), pin=True),
               D(at("rod", 5, 0.048), at("rod", 15, 0.048), approx(0.0, 1e-6))],
              "Run the lesson network as it is: 40 steps of size 0.0012.",
              "The tip drops to 0.35 after 15 steps and to 0.25 after 40. The corners round off first. "
              "Left and right stay mirror images, as they must. Compare with the book's Fig 5.5a.",
              run_ms=0.0492, instruments=[i_profile("rod", [0.0, 0.018, 0.048], "Profiles after 0, 15 and 40 steps")]),
        check("flat", "Mission: wait for the end",
              [C(q("trace_max", "rod", window=(0.5, 0.6)), lt(0.02), pin=True)],
              "Run the lesson network for 500 steps.",
              "After 500 steps the highest point is below 0.02. The rod is almost flat at 0, as you predicted.",
              run_ms=0.6, instruments=[i_space_time("rod", "The rod over 500 steps")]),
        narr("matrix", "One matrix multiply per step",
             "Write all the updates at once: V(new) = D V(old). D has 1 - 2 eta on the diagonal and eta beside it. "
             "The clamped ends get rows that just copy the end value.\n\n"
             "eta = dt / dx squared is the mesh ratio. Here eta = 0.0012 / 0.0025 = 0.48."),
        narr("typo", "A small typo",
             "The book's text gives the grid spacing as 0.5 on page 164. It means 0.05: 21 points on a rod of length 1. "
             "The reader has an erratum box."),
        reflect("charge_leaks", "Where does the charge go?",
                "The ends are fixed at 0. How can the voltage on the rod keep falling?",
                "Near the ends the profile slopes, so current flows out through the clamped ends. Clamping fixes the voltage, not the current."),
    ]
    mis = {"statement": "Clamping the ends at 0 stops current flowing out.",
           "why_plausible": "A clamped end sounds like a closed door.",
           "correct_view": "A Dirichlet end holds the voltage, not the current. Charge flows out through it, so the profile decays to 0 (Maida p. 159).",
           "how_attacked": "predict_steady asks for the final shape; flat runs 500 steps and finds the rod nearly empty."}
    meta = {"pc_problem": ms(["S1"], "pc-problem"),
            "second_difference": ms(["S2"], "stencil", widgets=["w_stencil"], figures=["5.6"]),
            "predict_steady": ms(["S3"], "pc-problem"),
            "fe_run": ms(["S4"], "fe-run", figures=["5.5"], requires=["instrument:profile"]),
            "flat": ms(["S3"], "fe-run", note="Added run so the prediction of S3 is checked."),
            "matrix": ms(["S5"], "matrix", widgets=["w_matrix"], figures=["5.7"]),
            "typo": ms(["S6"], "matrix"),
            "charge_leaks": ms(["S7"], "pc-problem")}
    d = build("t05_05_fe_heat", U, "Forward Euler on a grid",
              "Put the cable equation on a grid of 21 points and step it forward in time. You run the book's triangle problem and watch the charge drain out.",
              mis, ["Approximate the curvature with the centred second difference.",
                    "Step the grid forward with forward Euler: V(new) = D V(old).",
                    "Run the book's triangle problem and explain why clamped ends leak charge."],
              ["bionet.cable_passive"], net, rec, {"rod": [300.0, 0.0]},
              {"items": ["5.5"], "figures": ["5.5", "5.6", "5.7"], "pages": [158, 164]}, steps,
              ["d2V/dx2 is approximated by (V(j+1) - 2 V(j) + V(j-1)) / dx squared.",
               "Forward Euler: V(new) = D V(old), with mesh ratio eta = dt / dx squared.",
               "Dirichlet ends hold the voltage but leak charge; the profile decays to 0."],
              [quiz("eta for dt = 0.0012 and dx = 0.05 is...", ["0.024", "0.48", "2.4"], 1, "0.0012 / 0.0025 = 0.48."),
               quiz("A point higher than both neighbours will...", ["Rise", "Fall", "Stay put"], 1, "Its curvature is negative, so forward Euler lowers it.")],
              meta, ["t05_02_cable_equation", "t02_08_euler_methods"], references=["Chapter 5, pp. 158-164."], labs=["14_book_ch5_cable"])
    stencil_widget(d)
    matrix_widget(d, 0.0)


# ======================================================================== t05_06
def t05_06():
    fine = rod("fine", 1.0, fine=True)
    net = {"dt_ms": 0.0012, "seed": 1, "pops": [rod("rod", 0.0), fine], "projs": []}
    rec = {"duration_ms": 0.104, "probes": [{"pop": "rod", "state": "v", "neurons": list(range(21))},
                                             {"pop": "fine", "state": "v", "neurons": list(range(41))}]}
    sweep = {"name": "dt_ms", "values": [0.0011, 0.00115, 0.0012, 0.00125, 0.0013, 0.00135, 0.0014],
             "y": q("trace_max", "rod", window=(0.0, 0.3)), "label": "highest value vs step size",
             "conditions": [{"kind": "first_above", "level": 0.6, "test": approx(0.0013, 1e-9)},
                            {"kind": "y_at", "x": 0.00125, "test": le(0.5)}]}
    steps = [
        narr("intro", "A cliff in step size",
             "Forward Euler worked at dt = 0.0012. A bigger step would be faster. How far can you push it?\n\n"
             "The rod on the canvas is last lesson's triangle problem. fine is the same rod with twice as many points."),
        pred_choice("predict_0013", "Guess: a tiny change",
                    "dt = 0.0012 worked. Now try 0.0013, only 8% larger. What happens over 80 steps?",
                    ["Almost the same picture", "A zig-zag that grows until it tops the starting peak"], 1,
                    "Past the limit the shortest wiggle on the grid is amplified at every step.",
                    observe=[O(tmax("rod", 10, 0, 0.104))], dt_ms=0.0013, run_ms=0.104),
        check("unstable", "The zig-zag",
              [C(tmax("rod", 10, 0, 0.104), gt(0.5), pin=True),
               C(q("trace_min", "rod", window=(0.0, 0.104)), lt(-0.1), pin=True)],
              "Run with dt = 0.0013 for 80 steps (the step sets this for you).",
              "The middle climbs to 0.55, above the starting peak of 0.5. Its neighbour dives below 0. "
              "The true solution never does either. Nothing warned you: the numbers are simply wrong.",
              dt_ms=0.0013, run_ms=0.104, instruments=[i_profile("rod", [0.0, 0.052, 0.104], "Profiles at dt = 0.0013")]),
        narr("why", "Overshooting",
             "With eta above 1/2, a peak is pushed down so hard that it overshoots below its neighbours. "
             "Next step it overshoots back up, a bit further. The error flips sign and grows every step."),
        pred_num("predict_limit", "Guess: where is the edge?",
                 "Stability needs eta = dt / dx squared <= 1/2. With dx = 0.05, what is the largest stable dt?",
                 0.00125, 0.00002, "dimensionless",
                 "dt <= dx squared / 2 = 0.0025 / 2 = 0.00125."),
        check("find_limit", "Scan for the edge",
              [], "The scan runs seven step sizes for you. Run it again if it did not finish.",
              "Up to 0.00125 the rod decays calmly. At 0.0013 the highest value shoots past 0.6. "
              "The edge sits exactly where eta reaches 1/2.",
              run_ms=0.3, sweep=sweep, instruments=[{"kind": "sweep_curve", "title": "Highest value against dt"}]),
        pred_num("predict_cost", "Guess: a finer grid",
                 "We halve dx for more accuracy. To stay stable, dt must shrink by 4. How many times more work is that in total?",
                 8.0, 0.5, "times",
                 "Twice as many points, four times as many steps: 8 times the work. Forward Euler gets expensive on fine grids."),
        check("fine_unstable", "The fine grid at the old step",
              [C(q("trace_max", "fine", window=(0.0, 0.024)), gt(1.0), pin=True)],
              "Run the fine rod with forward Euler at dt = 0.0012 for 20 steps.",
              "On the fine grid eta is 1.92, far past 1/2. Within 20 steps the values explode.",
              dt_ms=0.0012, run_ms=0.024, setup=[{"pop": "fine", "name": "theta", "value": 0.0}]),
        check("fine_stable", "The fine grid at a quarter step",
              [C(at("fine", 20, 0.048), approx(EXACT_048, 0.003), pin=True),
               C(q("trace_max", "fine", window=(0.0, 0.048)), le(0.5))],
              "Run the fine rod with forward Euler at dt = 0.0003.",
              "At dt = 0.0003 the fine rod is calm again and agrees with the exact answer, 0.254 at t = 0.048. "
              "But it took 160 steps instead of 40.",
              dt_ms=0.0003, run_ms=0.0483, setup=[{"pop": "fine", "name": "theta", "value": 0.0}]),
        reflect("trust", "Trusting a simulator",
                "How can you tell that a simulation went unstable rather than discovered something new?",
                "Instability shows as grid-scale zig-zags that grow and depend on dt. Halving the step changes the answer completely, "
                "while real dynamics converge as dt shrinks."),
    ]
    mis = {"statement": "A slightly bigger time step gives a slightly worse answer.",
           "why_plausible": "For accuracy that is usually true: errors grow smoothly with the step.",
           "correct_view": "Past the stability limit the answer is not slightly worse but meaningless: a zig-zag grows without bound (Maida p. 165).",
           "how_attacked": "predict_0013 asks what an 8% larger step does; unstable shows the runaway zig-zag."}
    meta = {"intro": ms(anchor="cliff"),
            "predict_0013": ms(["S1"], "cliff"),
            "unstable": ms(["S2"], "cliff", figures=["5.5"], requires=["instrument:profile"]),
            "why": ms(["S3"], "why", widgets=["w_stability"], figures=["5.8"]),
            "predict_limit": ms(["S4"], "edge"),
            "find_limit": ms(["S4"], "edge", requires=["instrument:sweep_curve"],
                             note="The learner cannot change dt in this lesson format, so the edge is found by an in-lesson sweep over dt."),
            "predict_cost": ms(["S5"], "cost", figures=["5.8"]),
            "fine_unstable": ms(["S5"], "cost"),
            "fine_stable": ms(["S5"], "cost"),
            "trust": ms(["S6"], "cost")}
    d = build("t05_06_stability", U, "When simulations explode: conditional stability",
              "Push forward Euler's step past its limit and watch the simulation explode. You find the edge with a scan and learn what a finer grid costs.",
              mis, ["Find forward Euler's stability limit eta <= 1/2 by experiment.",
                    "Explain the growing zig-zag.",
                    "Compute the cost of refining the grid (8 times for half the spacing)."],
              ["bionet.cable_passive"], net, rec, {"rod": [300.0, 0.0], "fine": [300.0, 140.0]},
              {"items": ["5.5", "5.6"], "figures": ["5.5", "5.8"], "pages": [165]}, steps,
              ["Forward Euler on the grid is stable only if eta = dt / dx squared <= 1/2.",
               "Instability shows as a zig-zag that flips sign and grows each step.",
               "Halving dx forces dt down by 4: 8 times the work."],
              [quiz("dx = 0.025: the largest stable forward-Euler dt is...", ["0.00125", "0.0003125", "0.005"], 1, "dx squared / 2 = 0.000625 / 2."),
               quiz("An unstable run's error...", ["Shrinks", "Grows every step", "Stays constant"], 1, "The highest grid mode is amplified at each step.")],
              meta, ["t05_05_fe_heat"], references=["Chapter 5, p. 165."], labs=["14_book_ch5_cable"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_stability", "title": "Amplification of each wiggle",
               "caption": "Each wiggle on the grid is multiplied by a factor every step. Above 1 in size, it grows.",
               "vars": [{"name": "eta", "label": "mesh ratio eta", "min": 0.05, "max": 1.0, "step": 0.01, "value": 0.48}],
               "outputs": [{"name": "worst", "label": "factor of the zig-zag mode", "expr": "1 - 4 * eta", "digits": 3},
                           {"name": "grows", "label": "zig-zag grows (1 = yes)", "expr": "abs(1 - 4 * eta) > 1 ? 1 : 0", "digits": 0}],
               "plot": {"type": "line", "x": {"var": "k", "from": 0, "to": 1, "n": 101},
                        "series": [{"label": "factor", "expr": "1 - 4 * eta * sin(pi * k / 2)^2"},
                                   {"label": "-1 line", "expr": "-1", "style": "dashed"}],
                        "x_label": "wiggle frequency (1 = zig-zag)", "y_label": "factor per step", "y_range": [-3, 1]},
               "questions": [{"id": "edge", "prompt": "Find the largest eta at which the zig-zag factor stays at or above -1.",
                              "answer": {"value": 0.5, "tol": 0.01}}]})


# ======================================================================== t05_07
def t05_07():
    net = {"dt_ms": 0.0012, "seed": 1, "pops": [rod("fe", 0.0), rod("be", 1.0)], "projs": []}
    rec = {"duration_ms": 0.048, "probes": [{"pop": "fe", "state": "v", "neurons": list(range(21))},
                                             {"pop": "be", "state": "v", "neurons": list(range(21))}]}
    steps = [
        narr("implicit", "Use the future",
             "Backward Euler evaluates the curvature at the new time instead of the old one. "
             "The unknown new values then appear on both sides of the update.\n\n"
             "So each step solves a set of linear equations: A V(new) = V(old). A has 1 + 2 eta on its diagonal and -eta beside it.\n\n"
             "On the canvas: fe runs forward Euler, be runs backward Euler, on the same rod."),
        pred_choice("predict_be_large", "Guess: a huge step",
                    "Both rods take steps of dt = 0.01, eight times the forward-Euler limit. Which one explodes?",
                    ["Both", "Only forward Euler", "Neither"], 1,
                    "Backward Euler is stable at any step. Forward Euler is far past eta = 1/2."),
        check("be_stable", "Always stable",
              [C(q("trace_max", "be", window=(0.0, 0.05)), le(0.5)),
               C(q("trace_min", "be", window=(0.0, 0.05)), ge(0.0)),
               C(q("trace_max", "fe", window=(0.0, 0.05)), gt(1.0), pin=True)],
              "Run both rods at dt = 0.01 for 5 steps.",
              "Forward Euler explodes within five steps. Backward Euler stays smooth and positive, even with eta = 4.",
              dt_ms=0.01, run_ms=0.05, instruments=[i_profile("be", [0.01, 0.05], "Backward Euler at dt = 0.01")]),
        check("agree", "Small steps agree",
              [D(at("fe", 10, 0.018), at("be", 10, 0.018), between(-0.01, 0.01), pin=True)],
              "Run both rods at the safe step dt = 0.0012.",
              "At a small step the two methods agree to within 0.004. They differ only in what happens past the limit.",
              dt_ms=0.0012, run_ms=0.018),
        pred_choice("predict_accuracy", "Guess: stable means right?",
                    "Backward Euler never explodes. Is a run with ten-times-larger steps just as accurate?",
                    ["Yes, stable means accurate", "No, big steps smear the answer"], 1,
                    "Stability only promises no explosion. Accuracy still needs small steps."),
        check("accurate_small", "Accuracy at dt = 0.0012",
              [C(at("be", 10, 0.048), approx(EXACT_048 + 0.00086, 0.0002), pin=True)],
              "Run the backward-Euler rod at dt = 0.0012.",
              "At t = 0.048 the exact answer is 0.2538. Backward Euler gives 0.2547: off by less than 0.001.",
              dt_ms=0.0012, run_ms=0.0492),
        check("accurate_big", "Accuracy at dt = 0.012",
              [C(at("be", 10, 0.048), approx(EXACT_048 + 0.0087, 0.001), pin=True)],
              "Run the backward-Euler rod at dt = 0.012.",
              "With ten-times-larger steps the error grows ten times, to 0.009. Calm, but wrong in the third digit. "
              "Backward Euler damps too much: the tip stays too high.",
              dt_ms=0.012, run_ms=0.048, setup=[{"pop": "fe", "name": "theta", "value": 1.0}]),
        narr("solve_not_invert", "Solve, do not invert",
             "Never compute the inverse matrix. Solve the system instead. "
             "For these three-diagonal matrices that takes time proportional to the number of points (lesson t05_13)."),
        reflect("price", "The price of stability",
                "What does backward Euler cost per step that forward Euler does not?",
                "A linear solve every step instead of a simple multiply. For a tridiagonal matrix the solve is cheap, so the large steps usually win."),
    ]
    mis = {"statement": "A stable method is an accurate method.",
           "why_plausible": "Instability was the big failure in the last lesson, so curing it feels like curing everything.",
           "correct_view": "Backward Euler never explodes, but with big steps it is inaccurate: it damps too much (Maida pp. 166-168). Stability and accuracy are different properties.",
           "how_attacked": "predict_accuracy asks whether a stable big step is accurate; accurate_small and accurate_big measure the error at two step sizes."}
    meta = {"implicit": ms(["S1"], "implicit", widgets=["w_matrix"], figures=["5.9"]),
            "predict_be_large": ms(["S2"], "implicit"),
            "be_stable": ms(["S3"], "stable", requires=["instrument:profile"]),
            "agree": ms(["S3"], "stable"),
            "predict_accuracy": ms(["S4"], "accuracy"),
            "accurate_small": ms(["S4"], "accuracy"),
            "accurate_big": ms(["S4"], "accuracy",
                               note="Reference = semi-discrete exact solution of the 21-point rod (0.25382 at t = 0.048), computed by matrix exponential."),
            "solve_not_invert": ms(["S5"], "solve"),
            "price": ms(["S6"], "solve")}
    d = build("t05_07_backward_euler", U, "Backward Euler: stable at any step",
              "Backward Euler takes huge steps without exploding. You test it at eight times the forward-Euler limit, then find out what those big steps cost in accuracy.",
              mis, ["Write the implicit update A V(new) = V(old).",
                    "See backward Euler stay stable at any step.",
                    "Separate stability from accuracy."],
              ["bionet.cable_passive"], net, rec, {"fe": [300.0, 0.0], "be": [300.0, 140.0]},
              {"items": ["5.8"], "figures": ["5.9"], "pages": [166, 168]}, steps,
              ["Backward Euler: A V(new) = V(old), with 1 + 2 eta on the diagonal.",
               "It is stable at any step, but only first-order accurate.",
               "Each step needs a linear solve: cheap for a tridiagonal matrix."],
              [quiz("Backward Euler's matrix A has the diagonal...", ["1 - 2 eta", "1 + 2 eta", "eta"], 1, "The curvature term moves to the left side with a plus sign."),
               quiz("Stable means...", ["Accurate", "Does not blow up", "Fast"], 1, "Stability says nothing about the size of the error.")],
              meta, ["t05_06_stability"], references=["Chapter 5, pp. 166-168."], labs=["14_book_ch5_cable"])
    matrix_widget(d, 1.0, title="Backward Euler's matrix A")


# ======================================================================== t05_08
def t05_08():
    pops = [rod("rod", 0.5, sealed_left=True), rod("fe", 0.0), rod("be", 1.0), rod("cn", 0.5)]
    net = {"dt_ms": 0.0012, "seed": 1, "pops": pops, "projs": []}
    rec = {"duration_ms": 0.6, "probes": [{"pop": "rod", "state": "v", "neurons": list(range(21))}] +
           [{"pop": p, "state": "v", "neurons": list(range(21))} for p in ("fe", "be", "cn")]}
    fe_safe = [{"pop": "fe", "name": "theta", "value": 1.0}]
    steps = [
        narr("theta", "Mix the two",
             "Take a weighted average of the forward and the backward update, with weight theta. "
             "theta = 0 is forward Euler, theta = 1 is backward Euler, theta = 0.5 is Crank-Nicolson.\n\n"
             "The update becomes A V(new) = D V(old), with theta in A and 1 - theta in D."),
        narr("sealed", "A sealed end",
             "Real dendrite tips are sealed: no current leaks out, so the slope there is zero.\n\n"
             "The trick: pretend there is a ghost point beyond the end, equal to the point just inside. "
             "In the matrix this doubles the off-diagonal entry of the end row."),
        pred_choice("predict_sealed_slope", "Guess: the slope at the tip",
                    "The rod's left end is sealed and its right end is clamped at 0. After a while, what is the slope of the profile at the left end?",
                    ["About zero", "Steep", "It depends on dt"], 0,
                    "No current may leave, so the profile meets the sealed end flat."),
        check("cn_sealed", "Crank-Nicolson with a sealed end",
              [D(at("rod", 1, 0.12), at("rod", 0, 0.12), between(-0.002, 0.002), pin=True),
               D(at("rod", 1, 0.6), at("rod", 0, 0.6), between(-0.002, 0.002), pin=True),
               C(at("rod", 0, 0.12), approx(0.2344, 0.001), pin=True),
               C(q("trace_max", "rod", [20], window=(0.0, 0.6)), approx(0.0, 1e-9))],
              "Run the lesson network as it is: 500 Crank-Nicolson steps of 0.0012.",
              "The left end flattens out and keeps its charge longest. The right end stays at 0. "
              "The profiles after 15, 100 and 500 steps match the book's Fig 5.10a.",
              run_ms=0.6, instruments=[i_profile("rod", [0.0, 0.018, 0.12, 0.6], "Sealed left, clamped right")]),
        check("cn_big", "Twice the forward-Euler limit",
              [C(q("trace_max", "rod", window=(0.0, 1.25)), le(0.5)),
               C(at("rod", 0, 0.25), approx(0.1805, 0.001), pin=True)],
              "Run with dt = 0.0025 for 500 steps.",
              "At eta = 1 Crank-Nicolson stays calm and still matches the exact answer at the sealed end to 4 digits (Fig 5.10b).",
              dt_ms=0.0025, run_ms=1.25, setup=fe_safe),
        pred_choice("predict_order", "Guess: halve the step",
                    "You halve dt. By how much does the error shrink for forward Euler, and for Crank-Nicolson?",
                    ["Both by 2", "Forward Euler by 2, Crank-Nicolson by 4", "Both by 4"], 1,
                    "Forward and backward Euler are first order. Crank-Nicolson is second order (the book's Table 5.1)."),
        check("orders_a", "Table 5.1 at dt = 0.0012",
              [C(at("fe", 10, 0.06), approx(EXACT_06 - 0.000832, 0.00008), pin=True),
               C(at("be", 10, 0.06), approx(EXACT_06 + 0.000852, 0.00008), pin=True),
               C(at("cn", 10, 0.06), approx(EXACT_06 - 0.0000027, 0.0000006), pin=True)],
              "Run the three clamped rods at dt = 0.0012 to t = 0.06.",
              "The exact answer is 0.225152. Forward Euler is 0.00083 low, backward Euler 0.00085 high, Crank-Nicolson only 0.0000027 low.",
              dt_ms=0.0012, run_ms=0.06),
        check("orders_b", "Table 5.1 at dt = 0.0006",
              [C(at("fe", 10, 0.06), approx(EXACT_06 - 0.000426, 0.00004), pin=True),
               C(at("be", 10, 0.06), approx(EXACT_06 + 0.000426, 0.00004), pin=True),
               C(at("cn", 10, 0.06), approx(EXACT_06 - 0.00000068, 0.00000025), pin=True)],
              "Run the three clamped rods at dt = 0.0006 to t = 0.06.",
              "Half the step: forward and backward Euler errors halve (0.00043). Crank-Nicolson's error drops four times, to 0.0000007.",
              dt_ms=0.0006, run_ms=0.06),
        narr("stiffness", "Stiff problems",
             "A problem is stiff when things happen on very different time scales. A spike's fast upstroke and its slow recovery are an example.\n\n"
             "Stable methods let you start with a big step for a rough look, then refine where it matters."),
        check("cn_wiggles", "A caveat: Crank-Nicolson wiggles",
              [D(at("cn", 10, 0.025), at("cn", 9, 0.025), lt(0.0), pin=True)],
              "Run the clamped Crank-Nicolson rod for one giant step, dt = 0.025.",
              "At eta = 10 the tip of the triangle dips below its neighbours after one step. "
              "Crank-Nicolson stays stable, but sharp corners ring at huge steps. The book does not discuss this.",
              dt_ms=0.025, run_ms=0.025, setup=fe_safe),
        challenge("theta_hunt", "Challenge: just enough theta",
                  "Run the fe rod at eta = 1 (dt = 0.0025) for 500 steps without exploding. Use as little theta as you can.",
                  [("fe", "theta", 0.0, 1.0, 0.05)],
                  [C(q("trace_max", "fe", window=(0.0, 1.25)), le(0.5))],
                  ["Below theta = 1/2 the method is stable only if eta <= 1 / (2 (1 - 2 theta)).",
                   "With eta = 1 that means theta >= 0.25."],
                  "theta = 0.3 is enough. Any theta of 0.5 or more is stable for every step size.",
                  [("fe", "theta", 0.3)], dt_ms=0.0025, run_ms=1.25),
        reflect("choose_solver", "Which solver?",
                "The rest of the book uses Crank-Nicolson. Why?",
                "It is stable at any step like backward Euler and second-order accurate in time, so it allows large steps with small error."),
    ]
    mis = {"statement": "Halving the step always halves the error.",
           "why_plausible": "That is what happens with forward Euler, the first method everyone learns.",
           "correct_view": "For Crank-Nicolson the time error falls 4 times when the step halves (second order); for forward and backward Euler only 2 times (Maida Table 5.1, p. 171).",
           "how_attacked": "predict_order asks how the errors scale; orders_a and orders_b measure all three at two step sizes."}
    meta = {"theta": ms(["S1"], "theta", widgets=["w_theta"]),
            "sealed": ms(["S2"], "sealed", widgets=["w_ghost"], figures=["5.11"]),
            "predict_sealed_slope": ms(["S3"], "sealed"),
            "cn_sealed": ms(["S4"], "sealed", figures=["5.10"], requires=["instrument:profile"]),
            "cn_big": ms(["S4"], "sealed", figures=["5.10"]),
            "predict_order": ms(["S5"], "orders"),
            "orders_a": ms(["S5"], "orders", note="Table 5.1 measured against the semi-discrete exact solution (matrix exponential), 0.225152 at t = 0.06."),
            "orders_b": ms(["S5"], "orders"),
            "stiffness": ms(["S6"], "quality"),
            "cn_wiggles": ms(["S7"], "quality", note="Plan narrative turned into a lab (user mandate)."),
            "theta_hunt": ms(anchor="theta", note="Bonus lab (user mandate): the theta-method stability bound."),
            "choose_solver": ms(["S8"], "quality")}
    d = build("t05_08_cn_boundaries", U, "Crank-Nicolson and sealed ends",
              "Blend forward and backward Euler into Crank-Nicolson, seal one end of the rod, and measure how fast each solver's error shrinks.",
              mis, ["Blend forward and backward Euler with theta; theta = 0.5 is Crank-Nicolson.",
                    "Model a sealed end with a ghost point.",
                    "Measure first- versus second-order error (Table 5.1) and know what stiffness means."],
              ["bionet.cable_passive"], net, rec, {"rod": [300.0, 0.0], "fe": [560.0, 0.0], "be": [560.0, 140.0], "cn": [560.0, 280.0]},
              {"items": ["5.9", "5.10"], "figures": ["5.10", "5.11"], "pages": [168, 172]}, steps,
              ["theta-method: theta = 0 forward Euler, 1 backward Euler, 0.5 Crank-Nicolson.",
               "A sealed end is a ghost point: the end row's off-diagonal doubles.",
               "Crank-Nicolson is second order: halve dt, quarter the error (Table 5.1)."],
              [quiz("theta = 1 is...", ["Forward Euler", "Backward Euler", "Crank-Nicolson"], 1, "theta weights the new time level fully."),
               quiz("Halving dt in Crank-Nicolson reduces the time error by...", ["2", "4", "8"], 1, "Second order: error proportional to dt squared.")],
              meta, ["t05_07_backward_euler"], references=["Chapter 5, pp. 168-172."], labs=["14_book_ch5_cable"])
    matrix_widget(d, 0.5, wid="w_theta", title="The theta-method matrices")
    widget(d, {"schema": 1, "kind": "stepper", "id": "w_ghost", "title": "A ghost point at the sealed end",
               "caption": "A ghost point beyond the end copies its inner neighbour. Step through and watch the end row's entry double.",
               "algorithm": "ghost_point", "data": {"nx": 21, "eta": 0.48, "n": 15}})


if __name__ == "__main__":
    t05_05(); t05_06(); t05_07(); t05_08()
