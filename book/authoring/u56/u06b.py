"""Unit 6 lessons t06_06 .. t06_10."""
from common import *
from u05a import svg
from u06a import myelin_params, NODES

U = "u06_isolated_neuron"
ALPHA_AMP = 551.8192


# ======================================================================== t06_06
def t06_06():
    my = cable("myelin", 189, myelin_params(), hh=True)
    net = {"dt_ms": 0.02, "seed": 1, "pops": [my], "projs": []}
    rec = {"duration_ms": 8.0, "probes": [{"pop": "myelin", "state": "v", "neurons": list(range(189))}]}
    w = (0, 8)
    T = 8.0
    steps = [
        narr("build", "Build it from tables",
             "The book's Tables 6.1 and 6.2 describe three kinds of segment. Bare axon, 1.6 mm, at both ends. "
             "Ten myelinated internodes of 2 mm. Nine nodes of 3 um between them.\n\n"
             "Each internode is cut into ten 0.2 mm compartments, each bare end into forty of 40 um. That makes 189 compartments, about 23.2 mm in all."),
        pred_choice("predict_snapshot", "Guess: the picture at 4 ms",
                    "At 2 ms the spike is still in the left bare segment. At 6 ms it is in the right one. What does the myelinated middle look like at 4 ms?",
                    ["One sharp spike in the middle", "Most of the myelinated stretch raised at once, rising toward the right", "Flat at rest"], 1,
                    "Under the myelin the voltage spreads so fast that whole internodes rise together."),
        check("fig610", "Three snapshots (Fig 6.10)",
              [C(xtime("myelin", 33, *w), between(1.8, 2.2), pin=True),
               C(xtime("myelin", 149, *w), between(5.6, 6.1), pin=True),
               C(xtime("myelin", 127, *w), between(3.8, 4.4), pin=True)],
              "Run the lesson network as it is.",
              "The front passes 1.3 mm at about 2 ms and 21.6 mm at about 5.8 ms. Between them it crossed 20 mm of myelinated axon in under 4 ms. "
              "Compare the snapshots with the book's Fig 6.10.",
              run_ms=T, instruments=[i_profile("myelin", [2.0, 4.0, 6.0], "Snapshots at 2, 4 and 6 ms"), i_space_time("myelin")]),
        check("node_times", "Node by node",
              [D(xtime("myelin", 61, *w), xtime("myelin", 50, *w), gt(0.0), pin=True),
               D(xtime("myelin", 138, *w), xtime("myelin", 127, *w), gt(0.0), pin=True),
               R(xvel("myelin", 50, 138, 16.024, *w), xvel("myelin", 10, 30, 0.8, *w), ge(5.0), pin=True)],
              "Run the lesson network as it is.",
              "Each node fires a fraction of a millisecond after the one before: the spike hops. Across the nodes it averages about 8.7 mm per ms, "
              "twelve times the bare-axon speed.",
              run_ms=T, instruments=[i_trace([("myelin", NODES)], "Voltage at the nine nodes")]),
        challenge("failure", "Challenge: make it fail",
                  "The book doubled the channel densities in the bare segments. Set the right bare segment (seg21) back to normal densities and stop the spike before the right end.",
                  [("myelin", "seg21_gna_scale", 0.5, 3.0, 0.5), ("myelin", "seg21_gk_scale", 0.5, 3.0, 0.5), ("myelin", "seg21_gl_scale", 0.5, 3.0, 0.5)],
                  [C(xcount("myelin", 188, *w), approx(0, 0)), C(xcount("myelin", 138, *w), approx(1, 0))],
                  ["The book's footnote: the bare membrane must regenerate the spike within about 1.5 ms of leaving the myelin.",
                   "Set all three scales of seg21 to 1."],
                  "At normal density the spike still fires at the last node, but it fizzles in the bare segment. "
                  "Leaving the myelin, the voltage sags from about +40 toward -50 mV within about 1.5 ms; too few channels cannot fire in time.",
                  [("myelin", "seg21_gna_scale", 1.0), ("myelin", "seg21_gk_scale", 1.0), ("myelin", "seg21_gl_scale", 1.0)], run_ms=T),
        narr("implementation", "Vectors, not type tests",
             "Store each property as a vector over compartments, instead of asking 'is this a node?' at every step. "
             "It is faster and runs in parallel, at the cost of some memory. BioNet's cable does exactly this."),
        narr("unfinished", "An unfinished calculation",
             "The book starts to derive myelin's capacitance from about 200 wraps of membrane: capacitors in series give c_m / 200. "
             "It does not finish, but Table 6.2's factor 0.005 = 1/200 is that estimate."),
        reflect("design", "Design trade-offs",
                "Why might evolution use many short internodes rather than a few very long ones?",
                "The passive spread must still be above threshold at the next node within the regeneration window. Too long an internode lets the voltage decay too far, so conduction would fail."),
    ]
    mis = {"statement": "Any myelinated axon conducts faster; the details do not matter.",
           "why_plausible": "Myelin is usually described as a simple speed booster.",
           "correct_view": "Conduction can fail: the spike must be regenerated within about 1.5 ms of leaving the myelin, which needed doubled channel densities in the bare segments (Maida p. 223, footnote 5).",
           "how_attacked": "failure sets the bare segment back to normal densities and the spike dies before the end."}
    meta = {"build": ms(["S1"], "tables", widgets=["w_myelin_table"], figures=["6.9"]),
            "predict_snapshot": ms(["S2"], "snapshots"),
            "fig610": ms(["S3"], "snapshots", figures=["6.10"], requires=["instrument:profile"]),
            "node_times": ms(["S4"], "snapshots"),
            "failure": ms(["S5"], "failure"),
            "implementation": ms(["S6"], "implementation"),
            "unfinished": ms(["S7"], "implementation"),
            "design": ms(["S8"], "failure")}
    d = build("t06_06_myelinated_axon", U, "A myelinated axon",
              "Build the book's 189-compartment myelinated axon from its tables. You reproduce its snapshots, time the nodes, and find out how to make conduction fail.",
              mis, ["Build the book's myelinated axon from Tables 6.1 and 6.2.",
                    "Reproduce Fig 6.10 and time the spike from node to node.",
                    "Find conduction failure when the bare segment's channels are too sparse."],
              ["bionet.cable_hh"], net, rec, {"myelin": [300.0, 0.0]},
              {"items": ["6.7"], "figures": ["6.9", "6.10"], "pages": [220, 225]}, steps,
              ["The book's axon: 189 compartments, about 23 mm.",
               "The myelinated stretch rises almost at once; the spike hops about 12 times faster.",
               "Conduction fails if the bare membrane cannot regenerate the spike in time."],
              [quiz("Table 6.2 scales the myelin's capacitance by...", ["10", "0.005", "2"], 1, "About 200 wraps in series: 1/200."),
               quiz("Why were the bare segments' densities doubled?", ["To regenerate the spike in time", "To slow the spike down", "To save memory"], 0,
                    "At normal density the spike fizzles after leaving the myelin.")],
              meta, ["t06_05_compartment_accuracy", "t06_01_myelin"], needs=("L-cable", "L-instruments"),
              references=["Chapter 6, pp. 220-225."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_myelin_table", "title": "Tables 6.1 and 6.2 as numbers",
               "caption": "Change the layout of the myelinated axon. See its length and number of compartments.",
               "vars": [{"name": "nint", "label": "internodes", "min": 1, "max": 20, "step": 1, "value": 10},
                        {"name": "Lint", "label": "internode length", "unit": "mm", "min": 0.2, "max": 4, "step": 0.1, "value": 2},
                        {"name": "Lnode", "label": "node length", "unit": "um", "min": 1, "max": 10, "step": 1, "value": 3},
                        {"name": "Lbare", "label": "each bare end", "unit": "mm", "min": 0.4, "max": 4, "step": 0.4, "value": 1.6}],
               "outputs": [{"name": "total", "label": "total length", "unit": "mm", "expr": "2 * Lbare + nint * Lint + (nint - 1) * Lnode / 1000", "digits": 3},
                           {"name": "ncomp", "label": "compartments", "expr": "2 * Lbare / 0.04 + nint * 10 + (nint - 1)", "digits": 0},
                           {"name": "cmfac", "label": "myelin capacitance factor, 1 / 200 wraps", "expr": "1 / 200", "digits": 3}],
               "questions": [{"id": "n", "prompt": "With the book's values, how many compartments?", "answer": {"value": 189, "tol": 0.5}}]})


# ======================================================================== t06_07
def t06_07():
    p = merge(PASSIVE_BASE, {"theta": 1.0, "nseg": 3.0},
              seg(1, ncomp=40, len_um=1000.0, radius_um=2.0, bc0=1),
              seg(2, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0),
              seg(3, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0),
              inj(1, comp=60, amp=100.0))
    y = cable("tree", 120, p)
    net = {"dt_ms": 5.0, "seed": 1, "pops": [y], "projs": []}
    rec = {"duration_ms": 300.0, "probes": [{"pop": "tree", "state": "v", "neurons": list(range(120))}]}
    T = 300.0
    steps = [
        narr("tree", "A tree of cylinders",
             "Dendrites branch. Treat each piece as a compartment. At a branch point the currents from all neighbours must add up to zero: Kirchhoff's law.\n\n"
             "On the canvas: a Y-shaped dendrite. A 1 mm parent branch splits into two 1 mm children. A steady input enters the middle of child 1."),
        narr("number_it", "Number the tree",
             "Number the compartments so each one's parent has a higher number. Start at the leaves and finish at the root. "
             "This is Hines numbering: a depth-first walk that numbers children before their parent."),
        pred_choice("predict_pattern", "Guess: the matrix pattern",
                    "With Hines numbering, how many non-zero entries can a row of the matrix have to the right of the diagonal?",
                    ["At most one: the parent", "Two", "Any number"], 0,
                    "Each compartment has exactly one parent, and the parent always has the higher number."),
        narr("erratum", "A root mix-up",
             "Fig 6.11's caption calls compartment 1 the root. Its text and matrix use compartment 6. Either works if you renumber; the reader has an erratum box."),
        check("kirchhoff_branch", "Current splits at a branch",
              [D(at("tree", 39, T), at("tree", 40, T), between(-0.3, 0.3), pin=True),
               D(at("tree", 39, T), at("tree", 80, T), between(-0.3, 0.3), pin=True),
               D(at("tree", 80, T), at("tree", 119, T), gt(0.0), pin=True),
               D(at("tree", 60, T), at("tree", 100, T), gt(1.0), pin=True)],
              "Run the Y tree to its steady state.",
              "Across the branch point the voltage is continuous. Current from child 1 splits: some flows down the parent, some out into child 2, "
              "where the voltage decays toward its tip.",
              run_ms=T, instruments=[i_profile("tree", [T], "Steady voltage, compartment by compartment")]),
        reflect("why_post_order", "Why leaves first?",
                "Why must children get smaller numbers than their parent?",
                "Elimination then works from the leaves toward the root, folding each child into its single parent without creating new non-zero entries."),
    ]
    mis = {"statement": "Branches need a completely different solver.",
           "why_plausible": "A tree looks much more complicated than a chain, and its matrix is no longer tridiagonal.",
           "correct_view": "With Hines numbering, a branched tree gives a matrix almost as easy to solve as a chain (Maida p. 228).",
           "how_attacked": "predict_pattern asks about the matrix pattern; the w_hines_numbering widget lets the learner build it, and kirchhoff_branch solves a real tree."}
    meta = {"tree": ms(["S1"], "tree"),
            "number_it": ms(["S2"], "numbering", widgets=["w_hines_numbering"], figures=["6.11", "6.12", "6.13", "6.14"], requires=["widget:stepper"],
                            note="Plan manipulation graded by the widget; narrative plus widget predictions in this format."),
            "predict_pattern": ms(["S3"], "numbering"),
            "erratum": ms(["S4"], "numbering"),
            "kirchhoff_branch": ms(["S5"], "branch-point", requires=["instrument:profile"]),
            "why_post_order": ms(["S6"], "numbering")}
    d = build("t06_07_branching", U, "Branching cables and Hines numbering",
              "Dendrites branch. You number a tree so that it stays cheap to solve, then check Kirchhoff's law at a real branch point.",
              mis, ["Number a tree so every compartment's parent has a higher number.",
                    "See the 'one entry right of the diagonal' pattern of a Hines matrix.",
                    "Check that voltage is continuous and current splits at a branch point."],
              ["bionet.cable_passive"], net, rec, {"tree": [300.0, 0.0]},
              {"items": ["6.8"], "figures": ["6.11", "6.12", "6.13", "6.14"], "pages": [225, 231]}, steps,
              ["A tree of compartments obeys Kirchhoff's law at each branch point.",
               "Hines numbering: depth-first, children before parents, root last.",
               "Each row then has at most one entry right of the diagonal: its parent."],
              [quiz("In Hines numbering the root gets...", ["Number 1", "Number N, the highest", "Any number"], 1, "Children always come before parents."),
               quiz("Each row of a Hines matrix has at most how many entries right of the diagonal?", ["1", "3", "N"], 0, "One parent per compartment.")],
              meta, ["t06_03_compartment_equation"], needs=("L-cable", "L-tutorial-ui"), references=["Chapter 6, pp. 225-231."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "stepper", "id": "w_hines_numbering", "title": "Number the tree",
               "caption": "Click the compartments in an order where every child comes before its parent. The adjacency matrix fills in as you go.",
               "algorithm": "hines_numbering",
               "data": {"nodes": ["a", "b", "c", "d", "e", "f"], "edges": [["a", "c"], ["b", "c"], ["c", "f"], ["d", "f"], ["e", "f"]], "root": "f"},
               "predictions": [{"at_step": 0, "prompt": "Which number does the root get?", "answer": {"value": 6, "tol": 0}}]})


# ======================================================================== t06_08
def tree_params(bc, comp=60):
    return merge(PASSIVE_BASE, {"theta": 0.5, "nseg": 4.0},
                 seg(1, ncomp=40, len_um=1000.0, radius_um=2.0, bc0=bc),
                 seg(2, parent=3, attach=0, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=bc),
                 seg(3, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0),
                 seg(4, parent=3, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=bc),
                 inj(1, comp=comp, kind=1, amp=ALPHA_AMP, tau=0.5))


def t06_08():
    dr = cable("dirichlet", 160, tree_params(1))
    se = cable("sealed", 160, tree_params(2))
    net = {"dt_ms": 0.05, "seed": 1, "pops": [dr, se], "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": "dirichlet", "state": "v", "neurons": list(range(160))},
                                            {"pop": "sealed", "state": "v", "neurons": list(range(160))}]}
    w = (0, 9.9)
    T = 10.0
    steps = [
        narr("intro", "The book's branched dendrite",
             "Four 1 mm segments of 40 compartments each, numbered as in the book's Fig 6.13. Segments 1 and 2 meet segment 3; segment 4 continues from it.\n\n"
             "A brief alpha current enters compartment 61 (index 60), in segment 2. "
             "dirichlet clamps the three tips at 0. sealed closes them."),
        pred_choice("predict_sealed_higher", "Guess: sealed or open tips?",
                    "Sealed tips keep charge in; clamped tips let it out. Which tree shows the higher voltage at the input at 2.5 ms?",
                    ["Sealed", "Clamped", "The same"], 0,
                    "Charge that cannot leave through the tips stays in the tree a little longer."),
        check("fig615", "Snapshots (Fig 6.15)",
              [D(at("sealed", 60, 2.5), at("dirichlet", 60, 2.5), gt(0.0), pin=True),
               C(at("dirichlet", 60, 2.5), between(5.0, 7.0), pin=True),
               C(at("sealed", 60, 9.9), between(1.0, 3.0), pin=True),
               C(q("trace_max", "dirichlet", [0, 40, 159], window=w), approx(0.0, 1e-9))],
              "Run the lesson network as it is.",
              "At 2.5 ms both trees peak near 6 mV at the input, the sealed one a little higher. By 10 ms the sealed tree still holds over 2 mV there. "
              "The clamped tips stay at exactly 0.",
              run_ms=T, instruments=[i_profile("dirichlet", [2.5, 9.9], "Clamped tips"), i_profile("sealed", [2.5, 9.9], "Sealed tips")]),
        narr("reading_plot", "Reading a tree on a line",
             "The plot lines up segments 1, 2, 3 and 4 from left to right. At x = 1 mm the end of segment 1 sits next to the tip of segment 2, "
             "but they are not connected. The jump there is expected."),
        check("continuity", "Continuous at the branch point",
              [D(at("dirichlet", 39, 2.5), at("dirichlet", 80, 2.5), between(-0.3, 0.3), pin=True),
               D(at("dirichlet", 79, 2.5), at("dirichlet", 80, 2.5), between(-0.3, 0.3), pin=True),
               D(at("dirichlet", 39, 2.5), at("dirichlet", 40, 2.5), gt(0.5), pin=True)],
              "Run the lesson network as it is.",
              "Compartments 40, 80 and 81 (indices 39, 79, 80) meet at the branch point and agree to within a fraction of a mV. "
              "Index 40, the far tip of segment 2, sits next to index 39 on the plot but is clamped at 0: the jump is two unconnected ends.",
              run_ms=T),
        manip("move_input", "Try: inject on the far branch",
              "Move the sealed tree's input to compartment index 140, in the middle of segment 4.",
              [("sealed", "inj1_comp", 0.0, 159.0, 1.0)], [("sealed", "inj1_comp", 140.0, 0.5)],
              [C(tmax("sealed", 140, *w), between(8.0, 10.0), pin=True), C(tmax("sealed", 20, *w), lt(0.5), pin=True)],
              "The local response is almost the same, about 9 mV, wherever the input lands. Segment 1, two branches away, barely notices it.",
              run_ms=T),
        reflect("tips_biology", "Real tips",
                "Which boundary condition fits a real dendrite tip better, and why?",
                "Sealed: the membrane closes the tip, so no current flows out of the end. Clamped ends are a numerical convenience."),
    ]
    mis = {"statement": "A plot with a jump means the voltage is discontinuous.",
           "why_plausible": "On a single cable a jump really would be a discontinuity.",
           "correct_view": "In Fig 6.15 the jump at x = 1 is where two different branch tips are drawn side by side (Maida p. 232). Along real connections the voltage is continuous.",
           "how_attacked": "continuity measures the voltages at the branch point and at the two unconnected ends that sit side by side on the plot."}
    meta = {"intro": ms(anchor="tree"),
            "predict_sealed_higher": ms(["S1"], "tree"),
            "fig615": ms(["S2"], "tree", figures=["6.15", "6.21", "6.22", "6.23", "6.24"], requires=["instrument:profile"]),
            "reading_plot": ms(["S3"], "plot"),
            "continuity": ms(["S4"], "plot"),
            "move_input": ms(anchor="plot", note="Bonus lab (user mandate)."),
            "tips_biology": ms(["S5"], "tree")}
    build("t06_08_branched_example", U, "A branched dendrite responds",
          "Run the book's branched dendrite with clamped and with sealed tips. You read a tree drawn on a line and check the branch point.",
          mis, ["Run a branched passive tree and compare clamped and sealed tips.",
                "Read a tree's voltage plotted on a line.",
                "Check continuity at a branch point."],
          ["bionet.cable_passive"], net, rec, {"dirichlet": [300.0, 0.0], "sealed": [300.0, 140.0]},
          {"items": ["6.8", "6.9"], "figures": ["6.15"], "pages": [231, 233, 243, 244]}, steps,
          ["A branched passive tree spreads a brief input to all its branches.",
           "Sealed tips keep charge in: higher and longer responses.",
           "Jumps in a tree plotted on a line can be unconnected tips."],
          [quiz("A sealed-end boundary means...", ["V = 0", "Zero slope: no current out of the end", "A Dirichlet clamp"], 1, "No current leaves the tip."),
           quiz("In the book's numbering, compartment 40 (index 39) connects to...", ["Compartment 41", "Compartment 81 (index 80)"], 1,
                "Segment 1 joins segment 3; segment 2's tip sits next to it on the plot only.")],
          meta, ["t06_07_branching", "t05_11_alpha_input"], needs=("L-cable", "L-instruments"),
          references=["Chapter 6, pp. 231-233 and 243-244."], labs=["15_book_ch6_compartments"])


# ======================================================================== t06_09
def t06_09():
    a = cable("tree_a", 160, merge(tree_params(1), {"theta": 0.5}))
    # The same tree, numbered from the tip of book segment 4 (a different Hines root).
    pb = merge(PASSIVE_BASE, {"theta": 0.5, "nseg": 4.0},
               seg(1, ncomp=40, len_um=1000.0, radius_um=2.0, bc0=1),                      # book seg 4, root at its tip
               seg(2, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0),          # book seg 3, from junction 2 to junction 1
               seg(3, parent=2, attach=1, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),  # book seg 1, index 80 = its tip
               seg(4, parent=2, attach=1, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),  # book seg 2, index 120 = its tip
               inj(1, comp=140, kind=1, amp=ALPHA_AMP, tau=0.5))
    b = cable("tree_b", 160, pb)
    net = {"dt_ms": 0.05, "seed": 1, "pops": [a, b], "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": "tree_a", "state": "v", "neurons": [0, 60, 140]},
                                            {"pop": "tree_b", "state": "v", "neurons": [19, 80, 140]}]}
    T = 10.0
    steps = [
        narr("definition", "A Hines matrix",
             "A Hines matrix has a non-zero diagonal and mirror-image zero patterns. Each row has at most one entry right of the diagonal: the compartment's parent.\n\n"
             "On the canvas: tree_a and tree_b are the same branched dendrite, numbered from two different roots."),
        narr("eliminate", "Eliminate along parents",
             "Forward elimination walks from compartment 1 up to the root. Each row is folded into its parent's row; only diagonals and right-hand sides change.\n\n"
             "Back substitution then starts at the root and walks back down, each compartment using its parent's value. Step through it in the widget."),
        pred_choice("predict_bug", "Guess: spot the bug",
                    "The book's back substitution uses x(i+1), the next compartment's value. For a branched tree, which value should row i use?",
                    ["x(i+1)", "x(p(i)), the value of its parent"], 1,
                    "x(i+1) is only right for a chain. In a tree the next number is not always the parent. The reader has an erratum box."),
        narr("cost", "Cost",
             "The work grows in proportion to the number of compartments, as for a chain. "
             "Storing the full matrix would waste n squared memory: a parent array and three vectors are enough. "
             "Diagonal dominance keeps the elimination stable."),
        check("dense_equal", "Same tree, different numbers",
              [D(at("tree_a", 60, 2.5), at("tree_b", 140, 2.5), approx(0.0, 1e-5)),
               D(at("tree_a", 0, 5.0), at("tree_b", 80, 5.0), approx(0.0, 1e-5)),
               D(at("tree_a", 140, 5.0), at("tree_b", 19, 5.0), approx(0.0, 1e-5)),
               C(at("tree_a", 60, 2.5), between(5.0, 7.0), pin=True)],
              "Run both trees.",
              "Every compartment of tree_b matches its twin in tree_a to within 0.00001 mV. "
              "The numbering is bookkeeping: it changes how fast we solve, never what we get.",
              run_ms=T, instruments=[i_trace([("tree_a", [60]), ("tree_b", [140])], "The input compartment in both numberings")]),
        reflect("numbering_matters", "Why numbering matters",
                "What goes wrong if a parent gets a smaller number than its child?",
                "Elimination would create entries in new places (fill-in). The one-parent pattern and the O(n) cost are lost."),
    ]
    mis = {"statement": "Branching makes the solve as expensive as a full matrix.",
           "why_plausible": "A branched matrix is no longer tridiagonal, and general solvers cost n cubed.",
           "correct_view": "Hines elimination is O(n), like the tridiagonal case, when the tree is numbered properly (Maida pp. 233-235).",
           "how_attacked": "The w_hines widget replays the elimination (Table 6.3); dense_equal shows that two valid numberings give identical voltages."}
    meta = {"definition": ms(["S1"], "hines-matrix"),
            "eliminate": ms(["S2"], "eliminate", widgets=["w_hines"], figures=["6.16", "6.17", "6.18"], requires=["widget:stepper"],
                            note="Plan manipulation graded by the widget; narrative plus widget predictions in this format."),
            "predict_bug": ms(["S3"], "eliminate"),
            "cost": ms(["S4"], "cost"),
            "dense_equal": ms(["S5"], "cost", note="Realised as two Hines numberings of the same tree (no engine hook exposes a dense solve to lessons)."),
            "numbering_matters": ms(["S6"], "cost")}
    d = build("t06_09_hines_algorithm", U, "Hines's algorithm",
              "Solve a branched tree as fast as a chain. You step through Hines's elimination, spot a bug in the book's code, and prove that numbering never changes the answer.",
              mis, ["Perform forward elimination along parents and back substitution from the root.",
                    "Spot the x(i+1) slip and use x(p(i)).",
                    "Know the O(n) time and memory cost."],
              ["bionet.cable_passive"], net, rec, {"tree_a": [300.0, 0.0], "tree_b": [300.0, 140.0]},
              {"items": ["6.10", "6.11"], "figures": ["6.16", "6.17", "6.18"], "pages": [233, 237]}, steps,
              ["A Hines matrix: non-zero diagonal, symmetric pattern, one parent entry per row.",
               "Eliminate child into parent from the leaves; back-substitute from the root using parents.",
               "Cost O(n); diagonal dominance keeps it stable."],
              [quiz("p(i) gives...", ["The parent of i", "The child of i"], 0, "Back substitution uses the parent's value."),
               quiz("Back substitution starts at...", ["The root", "Leaf 1"], 0, "The root is solved first, after elimination.")],
              meta, ["t06_07_branching", "t05_13_tridiagonal"], needs=("L-tutorial-ui",), references=["Chapter 6, pp. 233-237."], labs=["15_book_ch6_compartments"])
    widget(d, {"schema": 1, "kind": "stepper", "id": "w_hines", "title": "Hines elimination, step by step",
               "caption": "The six-compartment tree of Fig 6.16. Each Next folds one row into its parent, then back substitution runs from the root.",
               "algorithm": "hines_eliminate",
               "data": {"parent": [2, 2, 5, 5, 5, -1], "diag": [3.0, 3.0, 4.0, 2.0, 2.0, 4.0], "off": [-1.0, -1.0, -1.0, -1.0, -1.0, 0.0],
                        "rhs": [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]},
               "predictions": [{"at_step": 1, "prompt": "Row 1 has just been folded into its parent. Which row changes?",
                                "answer": {"options": ["Row 2", "Row 3", "Row 6"], "correct": 1},
                                "explanation": "Compartment 1's parent is compartment 3 (index 2)."}]})


# ======================================================================== t06_10
def t06_10():
    p = merge(HH_BASE, {"nseg": 4.0},
              seg(1, ncomp=1, len_um=20.0, radius_um=10.0),
              seg(2, parent=1, attach=0, ncomp=40, len_um=1000.0, radius_um=1.0, gna_scale=0.0, gk_scale=0.0),
              seg(3, parent=1, attach=0, ncomp=40, len_um=1000.0, radius_um=1.0, gna_scale=0.0, gk_scale=0.0),
              seg(4, parent=1, attach=1, ncomp=50, len_um=2000.0, radius_um=1.0),
              inj(1, comp=1, kind=1, amp=400.0, t0=1.0, tau=0.5))
    nrn = cable("neuron", 131, p, hh=True)
    net = {"dt_ms": 0.025, "seed": 1, "pops": [nrn], "projs": []}
    rec = {"duration_ms": 15.0, "probes": [{"pop": "neuron", "state": "v", "neurons": [0, 1, 20, 40, 41, 80, 81, 105, 130]}]}
    w = (0, 15)
    T = 15.0
    steps = [
        narr("assemble", "Put the pieces together",
             "A neuron: two passive dendrites, a soma and an axon with spiking channels. The soma is a short, wide cylinder, 20 um long and 10 um in radius. "
             "It has the same surface as a sphere 20 um across.\n\n"
             "Index 0 is the soma. Dendrite A runs from index 1 (next to the soma) to 40 (its tip). Dendrite B is 41 to 80. The axon is 81 to 130.\n\n"
             "A brief synaptic current of 400 pA arrives at 1 ms, at index 1."),
        pred_choice("predict_location", "Guess: near or far?",
                    "The same synaptic current is injected next to the soma, then at the far tip of dendrite A. Which one fires the axon?",
                    ["Both", "Only the near one", "Only the far one"], 1,
                    "The far input must travel 1 mm of leaky dendrite. Little of it reaches the soma."),
        check("near_fires", "Near input fires the axon",
              [C(xcount("neuron", 0, *w), approx(1, 0)), C(xcount("neuron", 130, *w), approx(1, 0)),
               C(xtime("neuron", 130, *w), between(4.0, 12.0), pin=True),
               C(tmax("neuron", 0, *w), gt(0.0), pin=True)],
              "Run the lesson network as it is.",
              "The soma fires, and the spike reaches the end of the 2 mm axon a few milliseconds later. "
              "One synaptic input next to the soma was enough.",
              run_ms=T, instruments=[i_trace([("neuron", [1, 0, 130])], "Input site, soma and axon end")]),
        manip("far_input", "Try: move it away",
              "Move the input to the far tip of dendrite A (inj1_comp = 40).",
              [("neuron", "inj1_comp", 1.0, 80.0, 1.0)], [("neuron", "inj1_comp", 40.0, 0.5)],
              [C(xcount("neuron", 130, *w), approx(0, 0)), C(tmax("neuron", 0, *w), lt(-50.0), pin=True)],
              "Nothing fires. The soma barely moves: the input lost almost everything over 1 mm of leaky dendrite.",
              run_ms=T),
        challenge("boss_tip", "Boss challenge: fire from the tip",
                  "Keep the input at the far tip (index 40) and make the axon fire anyway. Change only the input amplitude.",
                  [("neuron", "inj1_amp", 100.0, 10000.0, 100.0)],
                  [C(xcount("neuron", 130, *w), approx(1, 0))],
                  ["The near input needed 400 pA. Try ten times more.", "Watch the voltage at the tip as you go."],
                  "About 4000 pA works, ten times the near input. But the tip is then driven to over +100 mV, far beyond any real synapse's reversal potential. "
                  "Real distant inputs need help: many synapses together, or active channels in the dendrite.",
                  [("neuron", "inj1_amp", 4000.0)], run_ms=T, setup=[{"pop": "neuron", "name": "inj1_comp", "value": 40.0}]),
        narr("delta_v", "Another way to write it",
             "The book's last pages derive the same method by solving for the change in voltage each step, as in Dayan and Abbott's textbook. "
             "It gives the same results; use whichever is clearer to you."),
        narr("next", "Where to go next",
             "Real neuron shapes can be loaded from files (NeuroML). Synapses on the dendrites (Unit 3) and active channels in them make neurons rich computers.\n\n"
             "Chapter 7 now looks at spiking through the lens of dynamical systems."),
        reflect("dendrites_compute", "Do dendrites compute?",
                "Chapter 1 suggested that important computation happens in dendrites. Using this unit, give one reason why.",
                "Inputs at different places are attenuated and delayed differently, and interact nonlinearly with active channels. "
                "So the tree filters and combines inputs before the soma decides."),
    ]
    mis = {"statement": "Where a synapse sits on the dendrite does not matter.",
           "why_plausible": "Point-neuron models simply add all inputs, wherever they are.",
           "correct_view": "Distance and branching attenuate and delay inputs. The same input may fire the cell from near the soma but not from a distant tip (Maida p. 237). "
                           "Honest caveat: our passive dendrites use the Hodgkin-Huxley leak alone, so they rest about 10 mV above the soma.",
           "how_attacked": "predict_location and far_input move the same input from next to the soma to the far tip; the cell stops firing."}
    meta = {"assemble": ms(["S1"], "assemble"),
            "predict_location": ms(["S2"], "location"),
            "near_fires": ms(["S3"], "location"),
            "far_input": ms(["S4"], "location"),
            "boss_tip": ms(anchor="location", note="Bonus lab (user mandate)."),
            "delta_v": ms(["S5"], "delta-v"),
            "next": ms(["S6"], "next"),
            "dendrites_compute": ms(["S7"], "next")}
    build("t06_10_whole_neuron", U, "Assembling a neuron",
          "Build a whole neuron from a soma, two dendrites and an axon. You fire it with one synapse near the soma, fail from a far tip, and then beat the boss level.",
          mis, ["Build soma, dendrites and axon into one neuron.",
                "Send a dendritic input to the soma and out along the axon.",
                "Know the change-in-voltage formulation as an equivalent route."],
          ["bionet.cable_hh"], net, rec, {"neuron": [300.0, 0.0]},
          {"items": ["6.12"], "figures": [], "pages": [237, 243, 251]}, steps,
          ["The soma is modelled as a cylinder with the same area as a sphere.",
           "Dendrites, soma and axon form one tree; inputs travel through it.",
           "Input location matters; the change-in-voltage formulation is equivalent."],
          [quiz("A 20 um sphere's equal-area cylinder of radius 10 um has length...", ["20 um", "10 um", "40 um"], 0,
                "Sphere area 4 pi r squared = 2 pi r L gives L = 2 r = 20 um."),
           quiz("A distant dendritic input arrives at the soma...", ["Larger and earlier", "Smaller and later"], 1, "The leaky cable shrinks and delays it.")],
          meta, ["t06_08_branched_example", "t06_06_myelinated_axon"], references=["Chapter 6, pp. 237 and 243-251."], labs=["15_book_ch6_compartments"])


if __name__ == "__main__":
    t06_06(); t06_07(); t06_08(); t06_09(); t06_10()
