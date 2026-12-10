"""Unit 6 lessons t06_01 .. t06_05."""
from common import *
from u05a import svg

U = "u06_isolated_neuron"


def myelin_params(right_scale=2.0):
    """Tables 6.1/6.2: bare 1.6 mm (40 x 40 um) at both ends with 2x HH, ten 2 mm internodes (10 compartments,
    cm x0.005, no Na/K, leak x0.005), nine 3 um nodes (10x HH). AP drive at the left end (book Fig 6.20 rows)."""
    p = merge(HH_BASE, {"nseg": 21.0},
              seg(1, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=2.0, gk_scale=2.0, gl_scale=2.0, bc0=3))
    k = 2
    for i in range(10):
        p.update(seg(k, parent=k - 1, ncomp=10, len_um=2000.0, radius_um=2.0, cm_scale=0.005, gna_scale=0.0, gk_scale=0.0, gl_scale=0.005))
        k += 1
        if i < 9:
            p.update(seg(k, parent=k - 1, ncomp=1, len_um=3.0, radius_um=2.0, gna_scale=10.0, gk_scale=10.0, gl_scale=10.0))
            k += 1
    p.update(seg(21, parent=20, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=right_scale, gk_scale=right_scale, gl_scale=right_scale))
    return p


NODES = [50, 61, 72, 83, 94, 105, 116, 127, 138]


def hh_line(id, n, length, radius=1.0, both=False, extra=None):
    p = merge(HH_BASE, seg(1, ncomp=n, len_um=length, radius_um=radius, bc0=3), extra or {})
    if both:
        p["seg1_bc1"] = 3.0
    return cable(id, n, p, hh=True)


# ======================================================================== t06_01
def t06_01():
    bare = hh_line("bare", 100, 4000.0, radius=2.0, extra=dict(seg1_gna_scale=2.0, seg1_gk_scale=2.0, seg1_gl_scale=2.0))
    my = cable("myelin", 189, myelin_params(), hh=True)
    net = {"dt_ms": 0.02, "seed": 1, "pops": [bare, my], "projs": []}
    rec = {"duration_ms": 8.0, "probes": [{"pop": "bare", "state": "v", "neurons": [10, 30, 99]},
                                           {"pop": "myelin", "state": "v", "neurons": list(range(189))}]}
    w = (0, 8)
    T = 8.0
    steps = [
        narr("wrapping", "Wrapped in fat",
             "Glial cells wrap many axons in myelin, like layers of tape. Between the wraps are short gaps, the nodes of Ranvier. "
             "They are packed with sodium channels.\n\n"
             "On the canvas: bare is a 4 mm axon without myelin. myelin is the book's 23 mm myelinated axon with nine nodes. Both are 2 um in radius."),
        narr("jumping", "Hop from node to node",
             "Under the myelin, voltage spreads quickly and passively, like on a good cable. "
             "At the next node it is still above threshold, so a new spike fires there. The spike seems to jump."),
        pred_choice("predict_speedup", "Guess: how much faster?",
                    "Same width, same channels at the nodes. How much faster does the spike cross the myelinated stretch than bare axon?",
                    ["About 10% faster", "Several times faster", "Slower: the myelin gets in the way"], 1,
                    "Myelin cuts the capacitance 200 times, so the voltage races to the next node."),
        check("compare", "The race",
              [R(xvel("myelin", 50, 138, 16.024, *w), xvel("myelin", 10, 30, 0.8, *w), ge(5.0), pin=True),
               C(xvel("bare", 10, 30, 0.8, *w), between(0.6, 0.85), pin=True),
               C(xtime("myelin", 188, *w), lt(8.0), pin=True)],
              "Run the lesson network as it is.",
              "Bare axon conducts at about 0.73 mm per ms. Across the nodes the myelinated axon reaches about 8.7 mm per ms: twelve times faster. "
              "Its spike covers 23 mm in under 8 ms.",
              run_ms=T, instruments=[i_space_time("myelin", "The spike jumps along the myelinated axon")]),
        manip("demyelinate", "Bonus: one bad internode",
              "Multiple sclerosis strips myelin away. Set the capacitance of internode 4 (seg8_cm_scale) back to 1, as if its myelin were gone.",
              [("myelin", "seg8_cm_scale", 0.005, 1.0, 0.005)], [("myelin", "seg8_cm_scale", 1.0, 0.001)],
              [C(xcount("myelin", 61, *w), approx(1, 0)), C(xcount("myelin", 83, *w), approx(0, 0)), C(xcount("myelin", 188, *w), approx(0, 0))],
              "The spike still fires at node 2 but dies before node 4. The stripped internode has 200 times more capacitance to charge. "
              "It even drains node 3 next to it: conduction block.",
              run_ms=T),
        narr("compartments_not_grid", "Pieces of any size",
             "A node is 3 um long, an internode 2000 um. A uniform grid fine enough for the nodes would waste thousands of points on the internodes. "
             "Compartments can each have their own length and properties."),
        narr("scaling", "Width and speed",
             "Bare axons speed up with the square root of their diameter. Myelinated ones speed up in proportion to it. "
             "So a myelinated axon can be much thinner at the same speed. That saves space in the brain's white matter."),
        reflect("white_matter", "Why so much white matter?",
                "About a third of the human brain's volume is white matter. Explain why.",
                "Long-distance connections need fast axons. Myelin makes them fast while keeping them thin, but there are very many of them, and the myelin itself takes room."),
    ]
    mis = {"statement": "Myelin speeds spikes by making them travel inside the insulation.",
           "why_plausible": "Insulated wires carry current along the insulation, so myelin sounds like a wire's plastic coat.",
           "correct_view": "Myelin lowers the capacitance and the leak, so the voltage spreads passively and fast to the next node, which regenerates the spike (Maida pp. 205-206).",
           "how_attacked": "compare measures the speed-up; demyelinate restores one internode's capacitance and conduction fails there."}
    meta = {"wrapping": ms(["S1"], "myelin", widgets=["w_myelin"], figures=["6.1"]),
            "jumping": ms(["S2"], "saltatory", widgets=["w_saltatory"], figures=["6.2"]),
            "predict_speedup": ms(["S3"], "saltatory"),
            "compare": ms(["S4"], "race", requires=["instrument:space_time"],
                          note="Bare velocity from both the bare population and the myelin axon's own bare segment (0.8 mm between compartments 10 and 30)."),
            "demyelinate": ms(anchor="race", note="Bonus lab (user mandate)."),
            "compartments_not_grid": ms(["S5"], "compartments", figures=["6.3"]),
            "scaling": ms(["S6"], "compartments"),
            "white_matter": ms(["S7"], "compartments")}
    d = build("t06_01_myelin", U, "Myelin and the need for compartments",
              "Wrap an axon in myelin and its spike jumps from node to node. You race a bare axon against a myelinated one, then strip one internode to see conduction fail.",
              mis, ["Explain saltatory conduction.",
                    "Contrast grid points with compartments of any size.",
                    "Measure how much faster a myelinated axon conducts."],
              ["bionet.cable_hh"], net, rec, {"bare": [300.0, 0.0], "myelin": [300.0, 140.0]},
              {"items": ["6.1"], "figures": ["6.1", "6.2", "6.3"], "pages": [203, 207]}, steps,
              ["Myelin lowers the membrane's capacitance and leak.",
               "Nodes of Ranvier regenerate the spike: saltatory conduction, here about 12 times faster.",
               "Compartments can have any length and properties, unlike grid points."],
              [quiz("Nodes of Ranvier are rich in...", ["Myelin", "Sodium channels", "Synapses"], 1, "They must regenerate the spike."),
               quiz("Myelinated conduction speed grows with diameter as...", ["The square root of d", "d itself", "d squared"], 1,
                    "Proportional to d; bare axons go with the square root.")],
              meta, ["t05_12_ap_propagation"], references=["Chapter 6, pp. 203-207."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "diagram", "id": "w_myelin", "title": "A myelinated axon",
               "caption": "Myelin wraps the axon. Short gaps, the nodes, carry the sodium channels.",
               "svg": "assets/myelin.svg", "credit": "Original drawing for BioNet, after the idea of Maida Figs. 6.1 and 6.9 (pp. 204, 221).",
               "hotspots": [{"svg_id": "internode", "label": "Internode: axon wrapped in myelin", "glossary": "myelin"},
                            {"svg_id": "node", "label": "Node of Ranvier: bare membrane with many sodium channels", "glossary": "saltatory conduction"},
                            {"svg_id": "axon", "label": "The axon inside", "glossary": "axon"}]})
    svg(d, "myelin.svg",
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 160" font-family="sans-serif" font-size="13">'
        '<rect id="axon" x="10" y="72" width="620" height="16" fill="#5aa9e6"/>'
        '<g id="internode" fill="#e6e6e6" stroke="#999">'
        '<rect x="40" y="52" width="170" height="56" rx="20"/><rect x="230" y="52" width="170" height="56" rx="20"/><rect x="420" y="52" width="170" height="56" rx="20"/></g>'
        '<g id="node" fill="#d55e00"><rect x="212" y="68" width="16" height="24"/><rect x="402" y="68" width="16" height="24"/></g>'
        '<text x="90" y="40">internode</text><text x="190" y="130">node</text><text x="560" y="130">axon</text></svg>')
    widget(d, {"schema": 1, "kind": "diagram", "id": "w_saltatory", "title": "Spread to the next node",
               "caption": "Node B fires. The voltage spreads passively and decays, but at node C it is still above threshold. Node A behind is refractory.",
               "svg": "assets/saltatory.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 6.2 (p. 206).",
               "hotspots": [{"svg_id": "nodeA", "label": "Node A: just fired, refractory", "glossary": "refractory period"},
                            {"svg_id": "nodeB", "label": "Node B: firing now", "glossary": "spike"},
                            {"svg_id": "nodeC", "label": "Node C: reached by passive spread, above threshold", "glossary": "threshold"}],
               "animation": {"duration_s": 3.0, "scrub": True, "keyframes": [
                   {"t_s": 0.0, "show": ["nodeB"], "caption": "Node B fires."},
                   {"t_s": 1.0, "show": ["spread"], "caption": "The voltage spreads and decays under the myelin."},
                   {"t_s": 2.0, "show": ["nodeC"], "caption": "Node C crosses threshold and fires in turn."}]}})
    svg(d, "saltatory.svg",
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 200" font-family="sans-serif" font-size="13">'
        '<line x1="20" y1="150" x2="620" y2="150" stroke="#999"/>'
        '<line x1="20" y1="110" x2="620" y2="110" stroke="#999" stroke-dasharray="6 4"/><text x="540" y="104">threshold</text>'
        '<path id="spread" d="M320 40 C 380 80, 440 100, 520 120 S 600 135, 620 140" stroke="#009e73" stroke-width="3" fill="none"/>'
        '<circle id="nodeA" cx="120" cy="150" r="10" fill="#999"/><circle id="nodeB" cx="320" cy="150" r="10" fill="#d55e00"/>'
        '<circle id="nodeC" cx="520" cy="150" r="10" fill="#e69f00"/>'
        '<text x="112" y="180">A</text><text x="312" y="180">B</text><text x="512" y="180">C</text></svg>')


# ======================================================================== t06_02
PAIRS = {10: (2, 7), 25: (6, 18), 50: (12, 37), 100: (25, 75), 200: (50, 150)}


def t06_02():
    pops = [hh_line(f"n{N}", N, 4000.0) for N in PAIRS]
    net = {"dt_ms": 0.02, "seed": 1, "pops": pops, "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": f"n{N}", "state": "v", "neurons": list(PAIRS[N])} for N in PAIRS]}
    w = (0, 10)
    T = 10.0
    steps = [
        narr("intro", "Five copies, five resolutions",
             "Five copies of the same 4 mm axon lie on the canvas. They differ only in how many compartments they are cut into: "
             "10, 25, 50, 100 or 200. A spike starts at the left end of each."),
        pred_num("predict_lambda100", "Compute lambda at 100 Hz",
                 "a = 1 um, r_L = 100 ohm cm, c_m = 1 uF per cm2, f = 100 Hz. The book's rule: lambda_100 = 1/2 sqrt(2 a / (pi f r_L c_m)). How many mm?",
                 0.40, 0.02, "mm",
                 "2 a = 0.0002 cm; pi f r_L c_m = pi x 100 x 100 x 0.000001 = 0.0314 (in seconds and ohms). "
                 "sqrt(0.0002 / 0.0314) = 0.080 cm, half is 0.040 cm = 0.40 mm."),
        narr("rule", "One tenth of lambda",
             "Rule of thumb: make each compartment at most a tenth of lambda_100. Here that is 0.04 mm, exactly the 40 um compartments used for this axon in Chapter 5."),
        pred_choice("predict_coarse", "Guess: ten big pieces",
                    "The coarsest copy has 10 compartments of 400 um, a whole lambda_100 each. What happens to its spike?",
                    ["Same speed as the others", "It crawls and arrives much later", "It travels faster: fewer pieces to charge"], 1,
                    "Each 400 um compartment must be charged as a whole before it fires. The spike stumbles from piece to piece."),
        check("convergence", "Shrink until it stops changing",
              [D(xtime("n10", 7, *w), xtime("n200", 150, *w), gt(1.0), pin=True),
               R(xvel("n100", 25, 75, 2.0, *w), xvel("n200", 50, 150, 2.0, *w), between(0.98, 1.02), pin=True),
               R(xvel("n50", 12, 37, 2.0, *w), xvel("n200", 50, 150, 2.0, *w), between(0.97, 1.03), pin=True),
               D(xtime("n25", 18, *w), xtime("n200", 150, *w), gt(0.1), pin=True)],
              "Run the lesson network as it is.",
              "With 10 compartments the spike stumbles and reaches 3 mm about 1.5 ms late. With 25 it arrives about 0.3 ms late. "
              "From 50 compartments on, the speed changes by about 1% or less: the answer has converged.",
              run_ms=T, instruments=[i_trace([("n25", [18]), ("n200", [150])], "Arrival at 3 mm: 25 versus 200 compartments")]),
        narr("one_per_internode", "One compartment per internode?",
             "A 2 mm internode as one compartment would pretend the whole internode has one voltage. It does not: the voltage falls along it. "
             "So the book splits each internode into ten 0.2 mm pieces."),
        reflect("trade", "Accuracy versus cost",
                "Why not always use tiny compartments?",
                "Cost grows with the number of compartments, and for explicit methods the step must shrink too. Beyond convergence, more compartments add cost but no accuracy."),
    ]
    mis = {"statement": "Fewer, bigger compartments only cost a little accuracy.",
           "why_plausible": "Coarser grids usually give slightly worse answers, smoothly.",
           "correct_view": "Too-long compartments can distort fast signals badly or stop a spike outright. The d-lambda rule ties the length to the fastest frequencies of interest (Maida pp. 207-208).",
           "how_attacked": "predict_coarse asks what 400 um compartments do; convergence shows the coarsest axon arriving late and the fine ones agreeing."}
    meta = {"intro": ms(anchor="d-lambda"),
            "predict_lambda100": ms(["S1"], "d-lambda", widgets=["w_dlambda"]),
            "rule": ms(["S2"], "d-lambda"),
            "predict_coarse": ms(["S3"], "convergence"),
            "convergence": ms(["S3"], "convergence", note="Five populations instead of runs (population size is fixed per network)."),
            "one_per_internode": ms(["S4"], "convergence"),
            "trade": ms(["S5"], "convergence")}
    d = build("t06_02_compartment_length", U, "How long should a compartment be?",
              "Cut the same axon into 10, 25, 50, 100 and 200 compartments and race them. You compute the d-lambda rule and see when the answer stops changing.",
              mis, ["Compute lambda at 100 Hz (the d-lambda rule).",
                    "Choose a compartment length of at most 0.1 lambda_100.",
                    "Check a simulation for convergence by refining it."],
              ["bionet.cable_hh"], net, rec, {f"n{N}": [300.0, 120.0 * i] for i, N in enumerate(PAIRS)},
              {"items": ["6.2"], "figures": [], "pages": [207, 208]}, steps,
              ["lambda_f = 1/2 sqrt(2 a / (pi f r_L c_m)): 0.4 mm at 100 Hz for this axon.",
               "Compartments should be at most 0.1 lambda_100.",
               "Check convergence by refining until the answer stops changing."],
              [quiz("lambda_100 for a = 1 um here is about...", ["4 um", "0.4 mm", "4 mm"], 1, "The worked example gives 0.399 mm."),
               quiz("The recommended compartment length is...", ["lambda", "0.1 lambda_100", "1 um"], 1, "A tenth of the length constant at 100 Hz.")],
              meta, ["t06_01_myelin"], references=["Chapter 6, pp. 207-208."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_dlambda", "title": "The d-lambda rule",
               "caption": "Pick a radius, a frequency and the core resistance. See lambda at that frequency and the longest sensible compartment.",
               "vars": [{"name": "a_um", "label": "radius a", "unit": "um", "min": 0.25, "max": 10, "step": 0.25, "value": 1},
                        {"name": "f", "label": "frequency f", "unit": "Hz", "min": 10, "max": 1000, "step": 10, "value": 100, "log": True},
                        {"name": "rL", "label": "r_L", "unit": "ohm cm", "min": 30, "max": 400, "step": 1, "value": 100},
                        {"name": "rm", "label": "r_m (for lambda DC)", "unit": "ohm cm2", "min": 1000, "max": 50000, "step": 10, "value": 3340, "log": True}],
               "consts": [{"name": "cm", "value": 1e-6, "unit": "F/cm2", "label": "c_m"}],
               "outputs": [{"name": "lamf", "label": "lambda_f", "unit": "mm", "expr": "0.5 * sqrt(2 * a_um * 1e-4 / (pi * f * rL * cm)) * 10", "digits": 3},
                           {"name": "Lmax", "label": "longest compartment, 0.1 lambda_f", "unit": "um", "expr": "lamf * 100", "digits": 1},
                           {"name": "lamdc", "label": "lambda DC", "unit": "mm", "expr": "10 * sqrt(a_um * 1e-4 * rm / (2 * rL))", "digits": 3}],
               "questions": [{"id": "l100", "prompt": "With the book's values, what is lambda_100?", "answer": {"value": 0.399, "tol": 0.005, "unit": "mm"}}]})


# ======================================================================== t06_03
def t06_03():
    base = merge(PASSIVE_BASE, inj(1, comp=120, kind=1, amp=551.8192, tau=0.5))
    grid = cable("grid", 241, merge(base, seg(1, ncomp=241, len_um=6025.0, radius_um=2.0, bc0=1, bc1=1)))
    pieces = cable("pieces", 241, merge(base, {"nseg": 3.0},
                                        seg(1, ncomp=80, len_um=2000.0, radius_um=2.0, bc0=1),
                                        seg(2, parent=1, ncomp=81, len_um=2025.0, radius_um=2.0),
                                        seg(3, parent=2, ncomp=80, len_um=2000.0, radius_um=2.0, bc1=1)))
    junction = cable("junction", 1400, merge(PASSIVE_BASE, {"theta": 1.0, "nseg": 2.0},
                                             seg(1, ncomp=400, len_um=10000.0, radius_um=2.0, bc0=1),
                                             seg(2, parent=1, ncomp=1000, len_um=10000.0, radius_um=1.0, bc1=1),
                                             inj(1, comp=399, amp=100.0)))
    net = {"dt_ms": 0.05, "seed": 1, "pops": [grid, pieces, junction], "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": "grid", "state": "v", "neurons": [120, 160, 200]},
                                            {"pop": "pieces", "state": "v", "neurons": [120, 160, 200]},
                                            {"pop": "junction", "state": "v", "neurons": [0, 359, 398, 399, 400, 401, 471, 1399]}]}
    w = (0, 9.9)
    steps = [
        narr("centres", "Values at centres",
             "Each compartment has one voltage, at its centre. Shift the grid by half a step and the compartments tile the cable exactly, end to end.\n\n"
             "On the canvas: grid is last unit's 6 mm cable as one segment. pieces is the same cable built from three segments. "
             "junction is a thick cable joined to a thin one."),
        pred_num("predict_g", "A coupling conductance",
                 "a = 1 um, L = 40 um, r_L = 100 ohm cm. The coupling per area between equal compartments is g = a / (2 r_L L squared). How many mS per cm2?",
                 31.25, 0.5, "mS/cm2",
                 "0.0001 cm / (2 x 100 x 0.000016 cm2) = 0.03125 S per cm2 = 31.25 mS per cm2. "
                 "About 100 times the Hodgkin-Huxley leak."),
        narr("asymmetry", "Not a mistake",
             "Between a big and a small compartment, the same current flows both ways. So the conductance G between them is symmetric.\n\n"
             "But per square centimetre, the small compartment feels that current far more. "
             "So the coupling per area from big to small differs from small to big."),
        pred_choice("predict_same", "Guess: same cable, different pieces",
                    "pieces is grid cut into three segments of equal compartments. Will their voltages differ?",
                    ["Yes, the joins add errors", "No, identical compartments give identical answers"], 1,
                    "A segment boundary between equal compartments is just another neighbour pair."),
        check("equals_grid", "Same as the grid (Fig 5.14 again)",
              [C(tmax("grid", 120, *w), approx(8.93, 0.1), pin=True),
               D(tmax("grid", 120, *w), tmax("pieces", 120, *w), approx(0.0, 1e-4)),
               D(at("grid", 160, 5.0), at("pieces", 160, 5.0), approx(0.0, 1e-5)),
               D(at("grid", 200, 9.0), at("pieces", 200, 9.0), approx(0.0, 1e-5))],
              "Run the lesson network as it is.",
              "The two cables agree to the last digit: 8.93 mV at the input, as in Fig 5.14 and the book's Fig 6.19. "
              "Compartments of equal size are the grid of Chapter 5.",
              run_ms=10.0, instruments=[i_trace([("grid", [120, 160]), ("pieces", [120, 160])], "Grid and pieces")]),
        narr("units_note", "Units and slips",
             "Two small slips in the book: it calls g a resistance density, but it is a conductance density. "
             "And its Fig 6.19 cable is 6 mm long, not 5 mm. The reader has erratum boxes."),
        pred_choice("predict_thin", "Guess: thick meets thin",
                    "100 pA enters where a 2 um cable joins a 1 um cable. On which side does the steady voltage fall off over a shorter distance?",
                    ["The thick side", "The thin side", "Both the same"], 1,
                    "lambda grows with the square root of the radius: 1 mm on the thick side, 0.71 mm on the thin side."),
        check("thick_thin", "Mission: the junction",
              [C(at("junction", 399, 300), approx(11.66, 0.2), pin=True),
               R(at("junction", 359, 300), at("junction", 399, 300), approx(0.368, 0.02), pin=True),
               R(at("junction", 471, 300), at("junction", 400, 300), approx(0.368, 0.02), pin=True),
               D(at("junction", 399, 300), at("junction", 400, 300), between(-0.2, 0.2), pin=True)],
              "Run with backward Euler at dt = 5 ms for 300 ms (the step sets this).",
              "The junction sits at 11.7 mV. The voltage drops to 37% after 1 mm on the thick side but after only 0.71 mm on the thin side. "
              "Across the join itself the voltage is continuous.",
              dt_ms=5.0, run_ms=300.0),
        reflect("soma_dendrite", "Thick meets thin",
                "A thick soma joins a thin dendrite. Which one's voltage changes more when current flows between them?",
                "The thin dendrite's. The same current spread over its smaller membrane area gives a larger change per area."),
    ]
    mis = {"statement": "The coupling from A to B must equal the coupling from B to A.",
           "why_plausible": "A resistor between two points conducts equally both ways.",
           "correct_view": "The conductance G between them is symmetric, but per unit area of each compartment it differs when sizes differ (Maida p. 210).",
           "how_attacked": "The w_coupling widget shows both per-area couplings; thick_thin shows the thin side's voltage falling off faster."}
    meta = {"centres": ms(["S1"], "centres", widgets=["w_compartment_grid"], figures=["6.4"]),
            "predict_g": ms(["S2"], "coupling", widgets=["w_coupling"]),
            "asymmetry": ms(["S3"], "coupling", widgets=["w_coupling"], figures=["6.5"]),
            "predict_same": ms(["S4"], "same"),
            "equals_grid": ms(["S4"], "same", figures=["5.14", "6.19"]),
            "units_note": ms(["S5"], "same"),
            "predict_thin": ms(["S6"], "junction"),
            "thick_thin": ms(["S6"], "junction", note="Added lab (user mandate): unequal compartments (book section 6.12.1)."),
            "soma_dendrite": ms(["S6"], "junction")}
    d = build("t06_03_compartment_equation", U, "The compartment equation",
              "Compartments are short cylinders that each carry one voltage. You compute a coupling conductance, rebuild a cable from pieces, and join a thick cable to a thin one.",
              mis, ["Compute a coupling conductance between compartments.",
                    "Explain why the per-area couplings differ while G is symmetric.",
                    "Show that equal compartments reproduce the grid result."],
              ["bionet.cable_passive"], net, rec, {"grid": [300.0, 0.0], "pieces": [300.0, 140.0], "junction": [300.0, 280.0]},
              {"items": ["6.3", "6.4"], "figures": ["5.14", "6.4", "6.5", "6.19"], "pages": [208, 214, 238, 240]}, steps,
              ["Compartments have their own length and radius; their voltage sits at the centre.",
               "G between two compartments is symmetric; the coupling per area is not.",
               "Equal compartments give exactly the grid of Chapter 5."],
              [quiz("g for a = 1 um, L = 40 um, r_L = 100 ohm cm is...", ["31.25 mS per cm2", "3.1 S per cm2", "0.3 mS per cm2"], 0, "a / (2 r_L L squared)."),
               quiz("Which is symmetric?", ["The conductance G between two compartments", "The coupling per area", "Neither"], 0,
                    "The same current flows both ways through the same resistance.")],
              meta, ["t06_02_compartment_length", "t05_11_alpha_input"], references=["Chapter 6, pp. 208-214 and 238-240."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_coupling", "title": "Coupling between two compartments",
               "caption": "Two cylinders side by side. Change their radii and lengths. G is the same both ways; the per-area couplings are not.",
               "vars": [{"name": "a1", "label": "radius 1", "unit": "um", "min": 0.5, "max": 10, "step": 0.5, "value": 1},
                        {"name": "L1", "label": "length 1", "unit": "um", "min": 5, "max": 200, "step": 5, "value": 40},
                        {"name": "a2", "label": "radius 2", "unit": "um", "min": 0.5, "max": 10, "step": 0.5, "value": 1},
                        {"name": "L2", "label": "length 2", "unit": "um", "min": 5, "max": 200, "step": 5, "value": 40},
                        {"name": "rL", "label": "r_L", "unit": "ohm cm", "min": 30, "max": 400, "step": 1, "value": 100}],
               "outputs": [{"name": "g12", "label": "coupling per area of 1", "unit": "mS/cm2",
                            "expr": "1e3 * (a1 * 1e-4) * (a2 * 1e-4)^2 / (rL * (L1 * 1e-4) * ((a2 * 1e-4)^2 * (L1 * 1e-4) + (a1 * 1e-4)^2 * (L2 * 1e-4)))", "digits": 3},
                           {"name": "g21", "label": "coupling per area of 2", "unit": "mS/cm2",
                            "expr": "1e3 * (a2 * 1e-4) * (a1 * 1e-4)^2 / (rL * (L2 * 1e-4) * ((a1 * 1e-4)^2 * (L2 * 1e-4) + (a2 * 1e-4)^2 * (L1 * 1e-4)))", "digits": 3},
                           {"name": "G", "label": "conductance G between them", "unit": "nS",
                            "expr": "g12 * 2 * pi * (a1 * 1e-4) * (L1 * 1e-4) * 1e6", "digits": 3}],
               "questions": [{"id": "book", "prompt": "With equal compartments of a = 1 um and L = 40 um, what is the coupling per area?",
                              "answer": {"value": 31.25, "tol": 0.1, "unit": "mS/cm2"}}]})
    widget(d, {"schema": 1, "kind": "diagram", "id": "w_compartment_grid", "title": "Grid points and compartments",
               "caption": "Top: grid points with spacing dx. Bottom: the same cable as compartments, each centred on a grid point.",
               "svg": "assets/compartments.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 6.4 (p. 209).",
               "hotspots": [{"svg_id": "grid", "label": "Grid points: values at the dots", "glossary": "time step"},
                            {"svg_id": "comps", "label": "Compartments: one voltage per cylinder, at its centre", "glossary": "compartment"}]})
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 180" font-family="sans-serif" font-size="13"><g id="grid">',
             '<line x1="40" y1="50" x2="600" y2="50" stroke="#999"/>']
    for i in range(8):
        parts.append(f'<circle cx="{40 + i * 80}" cy="50" r="6" fill="#5aa9e6"/>')
    parts.append('</g><g id="comps">')
    for i in range(7):
        parts.append(f'<rect x="{40 + i * 80}" y="110" width="80" height="30" fill="none" stroke="#e69f00" stroke-width="2"/>'
                     f'<circle cx="{80 + i * 80}" cy="125" r="5" fill="#e69f00"/>')
    parts.append('</g><text x="40" y="30">grid points</text><text x="40" y="170">compartments</text></svg>')
    svg(d, "compartments.svg", "".join(parts))


# ======================================================================== t06_04
def t06_04():
    p = merge(HH_BASE, {"nseg": 4.0},
              seg(1, ncomp=25, len_um=1000.0, radius_um=1.0, bc0=3),
              seg(2, parent=1, ncomp=26, len_um=1040.0, radius_um=1.0),
              seg(3, parent=2, ncomp=25, len_um=1000.0, radius_um=1.0),
              seg(4, parent=3, ncomp=25, len_um=1000.0, radius_um=1.0, bc1=3))
    axon = cable("axon", 101, p, hh=True)
    net = {"dt_ms": 0.02, "seed": 1, "pops": [axon], "projs": []}
    rec = {"duration_ms": 8.0, "probes": [{"pop": "axon", "state": "v", "neurons": list(range(101))}]}
    w = (0, 8)
    T = 8.0
    steps = [
        narr("backbone", "The backbone",
             "Each compartment has a voltage and three gates. Voltages talk to their neighbours: that is the backbone. "
             "Gates talk only to their own compartment's voltage.\n\n"
             "The lab axon is Chapter 5's 4 mm axon, now built from four segments of 40 um compartments. "
             "Both ends are driven the way the book does it, so spikes start at both ends."),
        pred_choice("predict_same", "Guess: same answer?",
                    "We rebuilt Chapter 5's axon from four segments of compartments. Will the spike travel at the same speed?",
                    ["Yes", "No, the segment joins slow it down"], 0,
                    "Equal compartments across a join are just neighbours. The physics has not changed."),
        check("same_speed", "Same speed (Fig 6.20)",
              [C(xvel("axon", 12, 37, 1.0, *w), approx(0.4726, 0.005), pin=True),
               C(tmax("axon", 25, *w), approx(37.9, 0.5), pin=True),
               C(xcount("axon", 50, *w), approx(1, 0))],
              "Run the lesson network as it is.",
              "0.473 mm per ms and a 37.9 mV peak, the numbers of Chapter 5. The two spikes still annihilate in the middle.",
              run_ms=T, instruments=[i_space_time("axon", "Two spikes on the compartment axon")]),
        narr("parallel_gates", "Parallel gates",
             "Because gates are local, a computer can update all of them at once, for example on a graphics card. "
             "Only the voltage solve links the compartments."),
        pred_choice("predict_ttx", "Guess: poison one segment",
                    "Tetrodotoxin (TTX), a puffer-fish poison, blocks sodium channels. We block them in segment 3 only (2 to 3 mm). What happens?",
                    ["Nothing: the neighbours carry the spike through", "Both spikes stop at the edges of the poisoned stretch", "The whole axon goes silent"], 1,
                    "Gates are local. Without sodium channels, segment 3 cannot regenerate a spike."),
        manip("ttx", "Try: apply TTX",
              "Set seg3_gna_scale to 0 to block the sodium channels of segment 3.",
              [("axon", "seg3_gna_scale", 0.0, 1.0, 0.1)], [("axon", "seg3_gna_scale", 0.0, 0.001)],
              [C(xcount("axon", 63, *w), approx(0, 0)), C(xcount("axon", 25, *w), approx(1, 0)), C(xcount("axon", 88, *w), approx(1, 0))],
              "The spike from the left travels through segments 1 and 2 and dies at the poisoned stretch. The spike from the right stops at its other edge. "
              "Voltage still leaks in a little, but without local sodium channels nothing regenerates it.",
              run_ms=T),
        reflect("code_bugs", "Reading code critically",
                "The book's pseudocode for this part has a few index slips (it is a draft). Why are reference outputs useful when code has bugs?",
                "You can compare your program's output with trusted curves. Matching numbers catch bugs that reading alone misses."),
    ]
    mis = {"statement": "Every variable of every compartment is coupled to every other.",
           "why_plausible": "Everything in a neuron seems to influence everything else.",
           "correct_view": "Only voltages couple to neighbours; gates are local, which is why they can be updated in parallel (Maida Fig 6.7, p. 216).",
           "how_attacked": "predict_ttx and ttx block sodium channels in one segment: the neighbours cannot carry the spike through it."}
    meta = {"backbone": ms(["S1"], "backbone", widgets=["w_coupling_graph"], figures=["6.6", "6.7"]),
            "predict_same": ms(["S2"], "backbone"),
            "same_speed": ms(["S3"], "same-speed", figures=["6.20"], requires=["instrument:space_time"]),
            "parallel_gates": ms(["S4"], "gates"),
            "predict_ttx": ms(anchor="gates"),
            "ttx": ms(anchor="gates", note="Added lab (user mandate): gates are local."),
            "code_bugs": ms(["S5"], "same-speed")}
    d = build("t06_04_active_compartments", U, "Active compartments",
              "Give each compartment Hodgkin-Huxley channels. You rebuild Chapter 5's axon from segments, check the speed, and poison one stretch with TTX.",
              mis, ["Extend compartments with Hodgkin-Huxley currents.",
                    "Explain which variables couple across compartments.",
                    "Reproduce the Chapter 5 propagation with compartments."],
              ["bionet.cable_hh"], net, rec, {"axon": [300.0, 0.0]},
              {"items": ["6.5"], "figures": ["6.6", "6.7", "6.20"], "pages": [214, 218, 240, 242]}, steps,
              ["Each compartment: i_m = sigma_1 V - sigma_2, with its own gates.",
               "Voltages couple neighbours; gates are local and can be updated in parallel.",
               "Equal compartments reproduce the grid model's 0.47 mm per ms."],
              [quiz("Which variables couple neighbouring compartments?", ["m, h and n", "V", "All of them"], 1, "Gates only see their own compartment's voltage."),
               quiz("Gate updates can be done...", ["In parallel", "Only one after another"], 0, "Each depends only on its own compartment.")],
              meta, ["t06_03_compartment_equation", "t05_12_ap_propagation"], references=["Chapter 6, pp. 214-218 and 240-242."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "diagram", "id": "w_coupling_graph", "title": "Who talks to whom",
               "caption": "Five compartments. Voltages link to their neighbours; each gate links only to its own voltage.",
               "svg": "assets/coupling_graph.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 6.7 (p. 216).",
               "hotspots": [{"svg_id": "backbone", "label": "Voltage backbone: neighbours are coupled", "glossary": "compartment"},
                            {"svg_id": "gates", "label": "Gates m, h, n: local to one compartment", "glossary": "gating variable"}],
               "graph": {"nodes": [{"id": f"V{i}", "label": f"V{i}", "x": 80 + 120 * (i - 1), "y": 60} for i in range(1, 6)],
                         "edges": [[f"V{i}", f"V{i + 1}"] for i in range(1, 5)] + [[f"V{i + 1}", f"V{i}"] for i in range(1, 5)],
                         "editable": False, "show_matrix": True}})
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 200" font-family="sans-serif" font-size="13"><g id="backbone">']
    for i in range(5):
        x = 80 + 120 * i
        parts.append(f'<circle cx="{x}" cy="60" r="18" fill="#5aa9e6"/>')
        if i < 4:
            parts.append(f'<line x1="{x + 18}" y1="60" x2="{x + 102}" y2="60" stroke="#5aa9e6" stroke-width="3"/>')
    parts.append('</g><g id="gates">')
    for i in range(5):
        x = 80 + 120 * i
        for j, gx in enumerate((-30, 0, 30)):
            parts.append(f'<circle cx="{x + gx}" cy="150" r="10" fill="#e69f00"/><line x1="{x + gx}" y1="140" x2="{x}" y2="78" stroke="#e69f00"/>')
    parts.append('</g></svg>')
    svg(d, "coupling_graph.svg", "".join(parts))


# ======================================================================== t06_05
def t06_05():
    big = cable("one_big", 100, merge(HH_BASE, {"nseg": 3.0},
                                      seg(1, ncomp=24, len_um=960.0, radius_um=1.0, bc0=3),
                                      seg(2, parent=1, ncomp=1, len_um=200.0, radius_um=1.0),
                                      seg(3, parent=2, ncomp=75, len_um=3000.0, radius_um=1.0, bc1=3)), hh=True)
    uni = hh_line("uniform", 101, 4040.0, both=True)
    net = {"dt_ms": 0.02, "seed": 1, "pops": [big, uni], "projs": []}
    rec = {"duration_ms": 8.0, "probes": [{"pop": "one_big", "state": "v", "neurons": list(range(100))},
                                           {"pop": "uniform", "state": "v", "neurons": [25, 75]}]}
    w = (0, 8)
    T = 8.0
    steps = [
        narr("intro", "One odd piece",
             "one_big is the 4 mm axon again, with one change: compartment 24, at 1.06 mm, is 200 um long instead of 40. "
             "uniform is the same axon with all compartments equal. Spikes start at both ends of each."),
        pred_choice("predict_mirror", "Guess: mirror images?",
                    "The axon is symmetric except for the one long compartment on the left. Will the left spike look like the mirror image of the right one?",
                    ["Identical", "The left one is distorted where it crosses the long compartment"], 1,
                    "The long compartment must be charged as a whole. The spike stalls there and its shape is spoiled."),
        check("distorted", "One coarse piece (Fig 6.8)",
              [D(xtime("one_big", 24, *w), xtime("one_big", 73, *w), gt(0.02), pin=True),
               D(tmax("one_big", 24, *w), tmax("one_big", 73, *w), gt(0.5), pin=True),
               D(xtime("uniform", 25, *w), xtime("uniform", 75, *w), approx(0.0, 0.002)),
               C(xcount("one_big", 50, *w), approx(1, 0))],
              "Run the lesson network as it is.",
              "The long compartment fires 0.06 ms later than its mirror twin and peaks 0.9 mV higher, a coarse blob instead of a sharp front. "
              "In the uniform axon, mirror twins match exactly. "
              "One coarse piece spoils the spike where it passes, nowhere else.",
              run_ms=T, instruments=[i_profile("one_big", [3.0], "Voltage along the axon at 3 ms")]),
        manip("shrink_it", "Make it normal again",
              "Set the long compartment back to 40 um (seg2_len_um) and run again.",
              [("one_big", "seg2_len_um", 40.0, 400.0, 20.0)], [("one_big", "seg2_len_um", 40.0, 0.5)],
              [D(xtime("one_big", 24, *w), xtime("one_big", 75, *w), approx(0.0, 0.002)),
               D(tmax("one_big", 24, *w), tmax("one_big", 75, *w), approx(0.0, 0.05), pin=True)],
              "With all compartments 40 um long, compartment 24 and its mirror twin 75 fire at the same time and peak at the same height.",
              run_ms=T),
        narr("interpolate", "Values between centres",
             "We only know voltages at compartment centres. Between them a plot draws straight lines. "
             "Near a big compartment those straight lines hide the true shape of the spike."),
        reflect("adaptive", "Where to be fine",
                "Where in a neuron would you use the smallest compartments?",
                "Where the voltage changes fastest in space and time: the spike initiation zone, the nodes, thin branches and near inputs."),
    ]
    mis = {"statement": "A model's error is spread evenly; one coarse piece hardly matters.",
           "why_plausible": "Averages hide local problems, and 1 bad piece in 100 sounds harmless.",
           "correct_view": "One coarse compartment visibly distorts the spike passing through it (Maida Fig 6.8, p. 220).",
           "how_attacked": "predict_mirror asks whether two mirror spikes stay alike; distorted measures the delay and the changed height."}
    meta = {"intro": ms(anchor="odd-piece"),
            "predict_mirror": ms(["S1"], "odd-piece"),
            "distorted": ms(["S2"], "odd-piece", figures=["6.8"], requires=["instrument:profile"]),
            "shrink_it": ms(["S3"], "odd-piece"),
            "interpolate": ms(["S4"], "interpolate"),
            "adaptive": ms(["S5"], "interpolate")}
    build("t06_05_compartment_accuracy", U, "One big compartment spoils the spike",
          "Make one compartment five times too long and watch the spike stumble as it passes. Then fix it and compare mirror twins.",
          mis, ["See how one oversized compartment degrades a spike.",
                "Use the mirror-image spike as a reference for the error.",
                "Know that plots interpolate between compartment centres."],
          ["bionet.cable_hh"], net, rec, {"one_big": [300.0, 0.0], "uniform": [300.0, 140.0]},
          {"items": ["6.6"], "figures": ["6.8"], "pages": [219, 220]}, steps,
          ["One oversized compartment delays and lowers the spike passing through it.",
           "A mirror-image spike is a handy reference for the error.",
           "Compartments are isopotential; plots interpolate between centres."],
          [quiz("The distorted spike in Fig 6.8 is on the side with...", ["The big compartment", "The small ones"], 0, "The error is local to the coarse piece."),
           quiz("Each compartment is assumed to be...", ["Isopotential: one voltage", "Empty", "Sealed"], 0, "One voltage per compartment, at its centre.")],
          meta, ["t06_04_active_compartments"], needs=("L-cable", "L-instruments"), references=["Chapter 6, pp. 219-220."], labs=["15_book_ch6_compartments"])


if __name__ == "__main__":
    t06_01(); t06_02(); t06_03(); t06_04(); t06_05()
