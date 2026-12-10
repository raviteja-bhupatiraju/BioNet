"""Unit 5 lessons t05_01 .. t05_04 (passive cable physiology and the HH fuse)."""
from common import *

U = "u05_cables"


# ======================================================================== t05_01
def t05_01():
    n = 101
    axon = cable("axon", n, merge(HH_BASE, seg(1, ncomp=n, len_um=4040.0, radius_um=1.0, bc0=2, bc1=2),
                                  inj(1, comp=0, kind=3, amp=2000.0, t0=0.0, tau=0.5)), hh=True)
    net = {"dt_ms": 0.02, "seed": 1, "pops": [axon], "projs": []}
    rec = {"duration_ms": 10.0, "probes": [{"pop": "axon", "state": "v", "neurons": list(range(n))}]}
    win = (0, 10)
    steps = [
        narr("fuse", "A burning fuse",
             "Until now every neuron was a single point with one voltage. Real axons are long, thin cables.\n\n"
             "A spike starts at one end and runs along like a burning fuse. Each piece of membrane lights the next one.\n\n"
             "Your lab today: a 4 mm squid-type axon cut into 101 short pieces. A brief kick at the left end starts one spike."),
        pred_choice("predict_arrival", "Guess: does it arrive at once?",
                    "The spike starts at the left end. Will the voltage peak everywhere along the 4 mm at the same instant?",
                    ["Yes, a neuron has one voltage", "No, each point peaks a little later than the one before"], 1,
                    "Each piece must first be charged by its neighbour. So the peak arrives later and later along the axon.",
                    observe=[O(xtime("axon", 25, *win)), O(xtime("axon", 75, *win))]),
        check("travels", "Watch it travel",
              [D(xtime("axon", 75, *win), xtime("axon", 25, *win), gt(3.0), pin=True),
               C(xvel("axon", 25, 75, 2.0, *win), between(0.42, 0.52), pin=True),
               C(xcount("axon", 100, *win), approx(1, 0))],
              "Run the lesson network as it is. The spike should reach the far end once.",
              "The spike passes x = 1 mm and then x = 3 mm about 4.2 ms later. That is 0.47 mm per ms, "
              "or about 0.5 m/s: a slow walking pace. "
              "The heat map shows the spike as a slanted stripe: position changes with time.",
              run_ms=10.0, instruments=[i_space_time("axon", "Voltage along the axon over time"),
                                       i_trace([("axon", [25, 75])], "Voltage at 1 mm and 3 mm")]),
        narr("pde", "Space and time",
             "The voltage now depends on two things: where you look (x) and when (t). An equation in two variables like this is a partial differential equation.\n\n"
             "BioNet turns it into many small ordinary equations, one per piece of cable. The next lessons build that recipe step by step."),
        narr("delay_shortcut", "The shortcut",
             "Big network simulations often skip all this. They replace the travel by a fixed delay on each connection.\n\n"
             "BioNet does that too: every projection has a delay in ms. This unit opens the box that the delay hides."),
        check("delay_value", "Mission: measure the delay",
              [C(xtime("axon", 100, *win), between(7.0, 10.0), pin=True)],
              "Run the lesson network as it is. The spike should reach the right end within 10 ms.",
              "The spike reaches the far end after about 8.7 ms. A network model of this axon would use a delay of about 8.7 ms. "
              "Now you know where such a number comes from.",
              run_ms=10.0, instruments=[i_trace([("axon", [0, 50, 100])], "Start, middle and end")]),
        reflect("when_cable", "When does it matter?",
                "When would you need a cable model instead of a simple delay?",
                "When the place of an input matters, when the shape of the dendrite matters, or when signals along the neuron interact. "
                "Examples are dendritic integration and two spikes colliding."),
    ]
    mis = {"statement": "The whole neuron has one voltage at any moment.",
           "why_plausible": "Every model so far (integrate-and-fire, Izhikevich, Hodgkin-Huxley) gave the neuron a single voltage. Network simulations do the same.",
           "correct_view": "Voltage varies along dendrites and axons, and spikes take time to travel: here about 0.47 mm per ms (Maida p. 145). Honest caveat: point models are still fine for many network questions.",
           "how_attacked": "In predict_arrival the learner guesses whether the peak arrives everywhere at once; travels measures two different arrival times and the speed."}
    meta = {"fuse": ms(["S1"], "fuse"),
            "predict_arrival": ms(["S2"], "fuse"),
            "travels": ms(["S3"], "travel", requires=["instrument:space_time"]),
            "pde": ms(["S4"], "pde"),
            "delay_shortcut": ms(["S5"], "delay"),
            "delay_value": ms(anchor="delay", note="Added lab (user mandate): the delay a network model would use."),
            "when_cable": ms(["S6"], "delay")}
    build("t05_01_why_cables", U, "Why a neuron is not a point",
          "Real neurons are long cables. In this lesson you start one spike at the end of a 4 mm axon and watch it travel. You measure its speed and the delay it causes.",
          mis, ["See that the voltage differs from place to place along a neuron.",
                "Measure the speed of a travelling spike (about 0.47 mm per ms here).",
                "Know the plan of the unit: passive cable, then solvers, then the active cable."],
          ["bionet.cable_hh"], net, rec, {"axon": [300.0, 0.0]}, {"items": ["5.14"], "figures": [], "pages": [145, 146]},
          steps,
          ["Voltage varies in space: a neuron is not a point.", "A spike travels at a finite speed, about 0.47 mm per ms on this axon.",
           "A cable is a partial differential equation, solved as many small ordinary ones."],
          [quiz("This 4 mm axon conducts at roughly...", ["0.47 mm per ms (about 0.5 m/s)", "470 mm per ms", "It is instantaneous"], 0,
                "The spike needed about 4.2 ms for 2 mm."),
           quiz("A projection delay in a network model replaces...", ["The travel time along the axon", "The synaptic weight", "The refractory period"], 0,
                "Network models skip the cable and keep only how long the spike needs to arrive.")],
          meta, ["t04_07_fi_type2"], references=["Chapter 5, pp. 145-146."], labs=["14_book_ch5_cable"])


# ======================================================================== t05_02
def t05_02():
    n = 201
    cab = cable("cable", n, merge(PASSIVE_BASE, seg(1, ncomp=n, len_um=4020.0, radius_um=2.0, bc0=1, bc1=1),
                                  inj(1, comp=100, amp=251.0)))
    sl = cable("slice", 1, merge(PASSIVE_BASE, seg(1, ncomp=1, len_um=20.0, radius_um=2.0), inj(1, comp=0, amp=251.0)))
    net = {"dt_ms": 0.1, "seed": 1, "pops": [cab, sl], "projs": []}
    rec = {"duration_ms": 200.0, "probes": [{"pop": "cable", "state": "v", "neurons": list(range(n))},
                                             {"pop": "slice", "state": "v", "neurons": [0]}]}
    steps = [
        narr("slices", "Cut it into slices",
             "Imagine the cable cut into thin slices. Each slice is the RC circuit you know from Unit 2.\n\n"
             "Neighbouring slices are joined by the resistance of the salty core. Current can flow along the core from slice to slice.\n\n"
             "On the canvas: cable is a 4 mm dendrite in 201 slices of 20 um. slice is one lonely slice with no neighbours."),
        narr("four_steps", "Four steps to the cable equation",
             "Step 1: Ohm's law along the core gives the current between two slices.\n"
             "Step 2: Kirchhoff at each slice balances that current against the membrane's.\n"
             "Step 3: write everything per unit length.\n"
             "Step 4: let the slices shrink to zero.\n\n"
             "The result says: the membrane charges like an RC circuit, plus current that flows in from the neighbours."),
        pred_choice("predict_isolated", "Guess: a slice alone",
                    "The lonely slice gets the same 251 pA as the middle of the cable. It cannot pass current to neighbours. What does it do?",
                    ["It charges like a single RC circuit, to a huge voltage", "It stays at rest", "It oscillates"], 0,
                    "With nowhere else to go, all the current charges its own tiny membrane. Unit 2's RC circuit is back.",
                    observe=[O(at("slice", 0, 200))]),
        check("isolated_rc", "Back to Chapter 2",
              [C(at("slice", 0, 200), approx(1997.0, 20.0), pin=True),
               R(at("slice", 0, 20), at("slice", 0, 200), approx(0.632, 0.01), pin=True)],
              "Run the lesson network as it is. The slice should charge toward about 2000 mV.",
              "The slice charges to about 2000 mV, and it has 63% of that after one time constant, 20 ms. "
              "That is the RC charging curve. No real membrane survives 2 volts, of course: this is a thought experiment.",
              run_ms=200.0, instruments=[i_trace([("slice", [0])], "The lonely slice")]),
        check("coupled", "Joined slices share",
              [C(at("cable", 100, 200), between(18.0, 21.0), pin=True),
               R(at("cable", 100, 200), at("slice", 0, 200), lt(0.2), pin=True),
               C(at("cable", 125, 200), gt(1.0), pin=True)],
              "Run the lesson network as it is. The middle of the cable should rise far less than the slice.",
              "The cable's middle reaches only about 19 mV, a hundred times less than the lonely slice. "
              "The current spreads into the neighbours, so 0.5 mm away the voltage is still well above rest.",
              run_ms=200.0, instruments=[i_profile("cable", [5, 20, 200], "Voltage along the cable")]),
        narr("units", "Per length and per area",
             "Membrane properties come per area: r_m in ohm cm2, c_m in uF per cm2. The core comes per length: r_L in ohm cm.\n\n"
             "A cable of radius a has 2 pi a of membrane per unit length. Its core has a cross-section of pi a squared.\n\n"
             "BioNet's cable uses the leak conductance gL in mS per cm2. gL = 1000 / r_m, so r_m = 20,000 ohm cm2 is gL = 0.05."),
        pred_num("predict_gm", "Quick conversion",
                 "The book's squid membrane has r_m = 3.34 kilo-ohm cm2. What is its leak conductance gL in mS per cm2?",
                 0.3, 0.01, "mS/cm2",
                 "gL = 1000 / 3340 = 0.3 mS per cm2. That is exactly the Hodgkin-Huxley leak from Unit 4."),
        challenge("match_slice", "Bonus: make the slice behave",
                  "The lonely slice overshoots to 2 volts. Lower its input current so that it ends near the cable's 19 mV.",
                  [("slice", "inj1_amp", 0.0, 300.0, 0.5)],
                  [C(at("slice", 0, 200), between(17.0, 21.0))],
                  ["The slice is an RC circuit: V = I R, so V is proportional to I.",
                   "2000 mV at 251 pA means you need about one hundredth of the current."],
                  "About 2.5 pA does it. A slice alone needs only a tiny current, because nothing drains it away.",
                  [("slice", "inj1_amp", 2.5)], run_ms=200.0),
        reflect("sign", "The sign trap again",
                "In the book's derivation the injected current gets a minus sign. Why?",
                "By convention, current flowing into the cell across the membrane is negative. Injected current depolarises like an inward current, "
                "so it enters Kirchhoff's sum with a minus sign."),
    ]
    mis = {"statement": "The cable equation is a new kind of physics.",
           "why_plausible": "It is a partial differential equation with a second derivative in space, which looks nothing like the RC equation.",
           "correct_view": "It is the RC membrane equation of Chapter 2 plus the current that flows in from the neighbours (Maida pp. 146-150). Drop the neighbours and Chapter 2 is back.",
           "how_attacked": "isolated_rc runs one slice alone and recovers the RC charging curve; coupled shows the same current spreading along the cable."}
    meta = {"slices": ms(["S1"], "slices", widgets=["w_slices"], figures=["5.1"]),
            "four_steps": ms(["S2"], "four-steps"),
            "predict_isolated": ms(["S3"], "isolated"),
            "isolated_rc": ms(["S4"], "isolated", note="Variant 'isolated' realised as a separate one-compartment population (rL cannot be made infinite)."),
            "coupled": ms(["S5"], "coupled", requires=["instrument:profile"]),
            "units": ms(["S6"], "units", widgets=["w_cable_units"]),
            "predict_gm": ms(["S6"], "units"),
            "match_slice": ms(anchor="isolated", note="Bonus lab (user mandate)."),
            "sign": ms(["S7"], "four-steps")}
    d = build("t05_02_cable_equation", U, "Building the cable equation from slices",
              "Cut a dendrite into slices and you get the cable equation. You compare one slice alone with the joined-up cable, and you convert per-area units.",
              mis, ["Describe the cable equation as RC slices joined by core resistance.",
                    "Recover the RC equation of Chapter 2 when the neighbours are removed.",
                    "Convert per-area membrane values (r_m, gL) and per-length core values (r_L)."],
              ["bionet.cable_passive"], net, rec, {"cable": [300.0, 0.0], "slice": [300.0, 140.0]},
              {"items": ["5.1"], "figures": ["5.1"], "pages": [146, 152]}, steps,
              ["c_m dV/dt = (a / 2 r_L) d2V/dx2 - g_m V + i_inj: an RC slice plus current from the neighbours.",
               "Without neighbours a slice is the RC circuit of Chapter 2.",
               "Membrane values are per area (r_m, c_m, gL); the core is per length (r_L)."],
              [quiz("Dropping the d2V/dx2 term from the cable equation gives...", ["The RC membrane equation", "The Nernst equation", "Nothing useful"], 0,
                    "Without the coupling term each slice is on its own: an RC circuit."),
               quiz("r_m = 3.34 kilo-ohm cm2 corresponds to...", ["gL = 0.3 mS per cm2", "gL = 3 S per cm2", "gL = 3340 mS per cm2"], 0,
                    "gL = 1000 / r_m with r_m in ohm cm2: 1000 / 3340 = 0.3.")],
              meta, ["t05_01_why_cables", "t02_13_linear_ode"], references=["Chapter 5, pp. 146-152."], labs=["14_book_ch5_cable"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_cable_units", "title": "Per area and per length",
               "caption": "Change the membrane resistance and the radius. See the leak conductance and the cable's constants.",
               "vars": [{"name": "rm", "label": "r_m", "unit": "ohm cm2", "min": 1000, "max": 50000, "step": 10, "value": 20000, "log": True},
                        {"name": "a_um", "label": "radius a", "unit": "um", "min": 0.25, "max": 10, "step": 0.25, "value": 2},
                        {"name": "rL", "label": "r_L", "unit": "ohm cm", "min": 30, "max": 400, "step": 1, "value": 200}],
               "outputs": [{"name": "gL", "label": "gL = 1000 / r_m", "unit": "mS/cm2", "expr": "1000 / rm", "digits": 4},
                           {"name": "tau", "label": "time constant r_m c_m", "unit": "ms", "expr": "rm * 1e-3", "digits": 2},
                           {"name": "lam", "label": "length constant", "unit": "mm", "expr": "10 * sqrt(a_um * 1e-4 * rm / (2 * rL))", "digits": 3},
                           {"name": "perim", "label": "membrane per um of cable, 2 pi a", "unit": "um2", "expr": "2 * pi * a_um", "digits": 2}],
               "questions": [{"id": "squid", "prompt": "Set r_m = 3340. What is gL?", "answer": {"value": 0.2994, "tol": 0.005, "unit": "mS/cm2"}}]})
    widget(d, {"schema": 1, "kind": "diagram", "id": "w_slices", "title": "A cable cut into slices",
               "caption": "Each slice is an RC circuit. Core resistors join the slices. Hover a part to see its name.",
               "svg": "assets/slices.svg", "credit": "Original drawing for BioNet, after the idea of Maida Fig. 5.1 (p. 148).",
               "hotspots": [{"svg_id": "core", "label": "Core resistance r_L between slices", "glossary": "resistance"},
                            {"svg_id": "membrane", "label": "Membrane: a capacitor and a leak in parallel", "glossary": "capacitance"},
                            {"svg_id": "inject", "label": "Injected current enters one slice", "glossary": "current"}]})
    svg(d, "slices.svg", slices_svg())


def svg(d, name, text):
    os.makedirs(os.path.join(d, "assets"), exist_ok=True)
    with open(os.path.join(d, "assets", name), "w") as f:
        f.write(text)


def slices_svg():
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 220" font-family="sans-serif" font-size="13">',
             '<rect width="640" height="220" fill="none"/>',
             '<g id="core" stroke="#5aa9e6" stroke-width="3" fill="none">']
    for i in range(5):
        x = 60 + i * 120
        parts.append(f'<path d="M{x} 60 l10 -8 l10 16 l10 -16 l10 16 l10 -16 l10 16 l10 -8 h40"/>')
    parts.append('</g><text x="250" y="35" fill="#5aa9e6">core (r_L)</text><g id="membrane" stroke="#e69f00" stroke-width="2" fill="none">')
    for i in range(6):
        x = 60 + i * 120
        parts.append(f'<line x1="{x}" y1="60" x2="{x}" y2="110"/><line x1="{x-12}" y1="110" x2="{x+12}" y2="110"/>'
                     f'<line x1="{x-12}" y1="118" x2="{x+12}" y2="118"/><line x1="{x}" y1="118" x2="{x}" y2="170"/>')
    parts.append('<line x1="40" y1="170" x2="680" y2="170"/></g><text x="20" y="200" fill="#e69f00">membrane: capacitor and leak</text>')
    parts.append('<g id="inject"><line x1="300" y1="5" x2="300" y2="55" stroke="#009e73" stroke-width="3"/>'
                 '<polygon points="294,45 306,45 300,57" fill="#009e73"/><text x="310" y="20" fill="#009e73">I inj</text></g></svg>')
    return "".join(parts)


# ======================================================================== t05_03
def t05_03():
    n = 401
    dend = cable("dend", n, merge(PASSIVE_BASE, seg(1, ncomp=n, len_um=10025.0, radius_um=2.0, bc0=1, bc1=1),
                                  inj(1, comp=200, amp=251.33)))
    net = {"dt_ms": 0.25, "seed": 1, "pops": [dend], "projs": []}
    rec = {"duration_ms": 150.0, "probes": [{"pop": "dend", "state": "v", "neurons": list(range(n))}]}
    T = 150.0
    steps = [
        narr("two_constants", "Two numbers describe a cable",
             "The time constant tau = r_m c_m says how fast the membrane charges. Here it is 20 ms.\n\n"
             "The length constant lambda = sqrt(a r_m / (2 r_L)) says how far a steady voltage spreads. "
             "It grows with a thicker or better-insulated cable."),
        pred_num("predict_lambda", "Compute lambda",
                 "a = 2 um, r_m = 20,000 ohm cm2, r_L = 200 ohm cm. What is lambda in mm?",
                 1.0, 0.05, "mm",
                 "lambda squared = (0.0002 cm x 20,000 ohm cm2) / (2 x 200 ohm cm) = 0.01 cm2. So lambda = 0.1 cm = 1 mm."),
        pred_num("predict_one_lambda", "One lambda away",
                 "A steady 251 pA gives 20 mV under the electrode. What voltage remains 1 mm away, once everything has settled?",
                 7.4, 0.4, "mV",
                 "20 mV times 1/e = 7.4 mV. Every lambda the voltage drops by a factor e = 2.718.",
                 observe=[O(at("dend", 240, T))]),
        check("exp_decay", "Exponential decay",
              [C(at("dend", 200, T), approx(20.0, 0.4), pin=True),
               R(at("dend", 240, T), at("dend", 200, T), approx(0.368, 0.004), pin=True),
               R(at("dend", 280, T), at("dend", 200, T), approx(0.135, 0.002), pin=True),
               R(at("dend", 320, T), at("dend", 200, T), approx(0.049, 0.001), pin=True)],
              "Run the lesson network as it is, for the full 150 ms.",
              "20 mV at the input, 37% at 1 mm, 14% at 2 mm, 5% at 3 mm. That is the double exponential of the book's Fig 5.2. "
              "The clamped ends 5 mm away hardly matter: they sit five lambdas out.",
              run_ms=T, instruments=[i_profile("dend", [T], "Steady voltage along the dendrite")]),
        pred_num("predict_vpeak", "Input resistance",
                 "R_lambda = r_m / (2 pi a lambda) is the resistance of one lambda of membrane: 159 megaohm here. "
                 "The peak is V = I R_lambda / 2. Which current gives 20 mV, in nA?",
                 0.25, 0.02, "nA",
                 "I = 2 V / R_lambda = 0.04 V / 159 megaohm = 0.25 nA. Half of R_lambda, because the current flows both ways."),
        challenge("thicker", "Challenge: a thicker dendrite",
                  "Make the voltage 2 mm away at least 25% of the peak. Change only the radius.",
                  [("dend", "seg1_radius_um", 1.0, 20.0, 0.5)],
                  [R(at("dend", 280, T), at("dend", 200, T), ge(0.25))],
                  ["You need exp(-2 / lambda) >= 0.25, so lambda >= 1.44 mm.",
                   "lambda grows with the square root of a: a >= 2 x 1.44 squared, about 4.2 um."],
                  "At 4.5 um lambda is 1.5 mm, and 26% reaches 2 mm. The peak itself drops: more membrane leaks the same current.",
                  [("dend", "seg1_radius_um", 4.5)], run_ms=T),
        narr("electrotonic", "Short or long?",
             "Divide a neurite's length by lambda: that is its electrotonic length. Axons are 10 to 100 lambdas long. "
             "A steady signal dies long before the end, so axons need spikes.\n\n"
             "Dendrite branches are often less than one lambda long. Their tips still feel what happens near the soma."),
        check("electrotonic_check", "Mission: a short neurite",
              [R(at("dend", 210, T), at("dend", 200, T), ge(0.75), pin=True)],
              "Run the lesson network as it is.",
              "A quarter lambda away (250 um) the voltage is still 78% of the peak. "
              "A neurite shorter than about a quarter lambda behaves almost like one compartment.",
              run_ms=T),
        reflect("why_spikes", "Why axons need spikes",
                "Use lambda to explain why passive spread cannot carry a message down a long axon.",
                "A steady voltage falls by a factor e every lambda. Over 10 to 100 lambdas it would vanish, so the signal must be regenerated by active spikes."),
    ]
    mis = {"statement": "A steady input spreads evenly along a dendrite.",
           "why_plausible": "Wires in electronics carry a voltage almost unchanged, and the dendrite looks like a wire.",
           "correct_view": "A leaky cable loses current through its membrane all along. A steady voltage decays exponentially: 37% at one lambda, 14% at two, under 1% at five (Maida pp. 152-155).",
           "how_attacked": "predict_one_lambda asks for the voltage 1 mm away; exp_decay measures it at 1, 2 and 3 mm."}
    meta = {"two_constants": ms(["S1"], "two-constants", widgets=["w_lambda"]),
            "predict_lambda": ms(["S2"], "two-constants", widgets=["w_lambda"]),
            "predict_one_lambda": ms(["S3"], "decay"),
            "exp_decay": ms(["S4"], "decay", figures=["5.2"], requires=["instrument:profile"]),
            "predict_vpeak": ms(["S5"], "vpeak"),
            "thicker": ms(["S6"], "decay"),
            "electrotonic": ms(["S7"], "electrotonic"),
            "electrotonic_check": ms(anchor="electrotonic", note="Added lab (user mandate): electrotonic length measured."),
            "why_spikes": ms(["S8"], "electrotonic")}
    d = build("t05_03_length_constant", U, "τ and λ: the two constants of a cable",
              "Two numbers describe a passive cable: tau for time and lambda for space. You compute lambda, measure the exponential decay, and thicken a dendrite to make a signal reach farther.",
              mis, ["Compute tau = r_m c_m and lambda = sqrt(a r_m / 2 r_L).",
                    "Measure the steady double-exponential profile V = V_peak exp(-|x| / lambda).",
                    "Compute V_peak from R_lambda, and judge a neurite's electrotonic length."],
              ["bionet.cable_passive"], net, rec, {"dend": [300.0, 0.0]},
              {"items": ["5.2"], "figures": ["5.2"], "pages": [152, 155]}, steps,
              ["tau = r_m c_m (20 ms here) and lambda = sqrt(a r_m / 2 r_L) (1 mm here).",
               "Steady state: V = V_peak exp(-|x| / lambda), with V_peak = I R_lambda / 2.",
               "Electrotonic length = length / lambda; axons are 10 to 100 lambdas long."],
              [quiz("At 3 lambda the steady voltage is about...", ["37% of the peak", "5% of the peak", "0"], 1,
                    "exp(-3) = 0.05."),
               quiz("Quadrupling the radius multiplies lambda by...", ["4", "2", "16"], 1,
                    "lambda grows with the square root of the radius.")],
              meta, ["t05_02_cable_equation"], references=["Chapter 5, pp. 152-155."], labs=["14_book_ch5_cable"])
    widget(d, {"schema": 1, "kind": "explorer", "id": "w_lambda", "title": "Lambda and tau",
               "caption": "Change the radius, the membrane and the core. Watch the steady profile stretch and shrink.",
               "vars": [{"name": "a_um", "label": "radius a", "unit": "um", "min": 0.5, "max": 20, "step": 0.5, "value": 2, "bind": {"pop": "dend", "name": "seg1_radius_um"}},
                        {"name": "rm", "label": "r_m", "unit": "ohm cm2", "min": 1000, "max": 50000, "step": 100, "value": 20000, "log": True},
                        {"name": "rL", "label": "r_L", "unit": "ohm cm", "min": 30, "max": 400, "step": 1, "value": 200}],
               "consts": [{"name": "cm", "value": 1.0, "unit": "uF/cm2", "label": "c_m"}],
               "outputs": [{"name": "lam", "label": "lambda", "unit": "mm", "expr": "10 * sqrt(a_um * 1e-4 * rm / (2 * rL))", "digits": 3},
                           {"name": "tau", "label": "tau = r_m c_m", "unit": "ms", "expr": "rm * cm * 1e-3", "digits": 2},
                           {"name": "Rlam", "label": "R_lambda", "unit": "Mohm", "expr": "rm / (2 * pi * a_um * 1e-4 * lam * 0.1) * 1e-6", "digits": 1}],
               "plot": {"type": "line", "x": {"var": "x", "from": -5, "to": 5, "n": 201},
                        "series": [{"label": "V / V_peak", "expr": "exp(-abs(x) / lam)"}],
                        "x_label": "x (mm)", "y_label": "V / V_peak", "y_range": [0, 1]},
               "questions": [{"id": "lam1", "prompt": "With the book's values, what is lambda?", "answer": {"value": 1.0, "tol": 0.01, "unit": "mm"}}]})


# ======================================================================== t05_04
def t05_04():
    n = 401
    base = merge(PASSIVE_BASE, seg(1, ncomp=n, len_um=10025.0, radius_um=2.0, bc0=1, bc1=1))
    left = cable("left", n, merge(base, inj(1, comp=160, amp=100.0)))
    right = cable("right", n, merge(base, inj(1, comp=240, amp=100.0)))
    both = cable("both", n, merge(base, inj(1, comp=160, amp=100.0), inj(2, comp=240, amp=100.0)))
    uni = cable("uniform", 400, merge(PASSIVE_BASE, {"nseg": 3.0},
                                      seg(1, ncomp=160, len_um=4000.0, radius_um=2.0, bc0=1),
                                      seg(2, parent=1, ncomp=80, len_um=2000.0, radius_um=2.0, iline=0.1),
                                      seg(3, parent=2, ncomp=160, len_um=4000.0, radius_um=2.0, bc1=1)))
    net = {"dt_ms": 0.25, "seed": 1, "pops": [left, right, both, uni], "projs": []}
    rec = {"duration_ms": 150.0, "probes": [{"pop": "left", "state": "v", "neurons": [160, 200, 240]},
                                             {"pop": "right", "state": "v", "neurons": [160, 200, 240]},
                                             {"pop": "both", "state": "v", "neurons": list(range(n))},
                                             {"pop": "uniform", "state": "v", "neurons": list(range(400))}]}
    T = 150.0
    steps = [
        narr("intro", "Three copies of one dendrite",
             "Three identical dendrites lie on the canvas, each 10 mm long with lambda = 1 mm. "
             "left gets 100 pA at x = -1 mm. right gets 100 pA at x = +1 mm. both gets the two inputs together.\n\n"
             "A fourth dendrite, uniform, gets current spread evenly over the middle 2 mm."),
        pred_num("predict_sum", "Guess: two inputs",
                 "Each 100 pA input alone makes 8.0 mV under itself. With both on, what is the voltage at x = +1 mm?",
                 9.0, 0.3, "mV",
                 "8.0 mV from its own input, plus 8.0 x exp(-2) = 1.1 mV from the other one, 2 mm away: 9.0 mV. "
                 "At x = 0, halfway, each gives 8.0 x exp(-1) = 2.9 mV: 5.9 mV in total.",
                 observe=[O(at("both", 240, T))]),
        check("superposition", "Check the sum",
              [C(at("both", 240, T), approx(9.03, 0.1), pin=True),
               C(at("both", 200, T), approx(5.86, 0.1), pin=True),
               D(at("both", 240, T), at("right", 240, T), approx(1.08, 0.05), pin=True),
               D(at("both", 160, T), at("left", 160, T), approx(1.08, 0.05), pin=True),
               R(at("both", 200, T), at("left", 200, T), approx(2.0, 0.001), pin=True)],
              "Run the lesson network as it is, for the full 150 ms.",
              "both minus right at +1 mm is exactly what left alone makes there: 1.08 mV. The responses simply add. "
              "That is the book's Fig 5.3.",
              run_ms=T, instruments=[i_profile("both", [T], "Two inputs together")]),
        narr("green", "Building blocks",
             "Because the passive cable is linear, any input pattern is a sum of point inputs. "
             "The response to one point input is the building block, called a Green's function."),
        pred_choice("predict_uniform", "Guess: a spread-out input",
                    "Current flows in evenly over the middle 2 mm. What shape will the steady voltage have?",
                    ["A sharp triangle", "A rounded hill: an upside-down cosh in the middle, exponential tails outside", "A flat plateau with vertical edges"], 1,
                    "The middle sums many nearby point inputs, so it is rounded. Outside the input region the voltage decays exponentially as usual."),
        check("uniform", "A spread-out input",
              [C(q("trace_at", "uniform", [199, 200], t_ms=T), approx(10.06, 0.2), pin=True),
               R(q("trace_at", "uniform", [119, 120], t_ms=T), q("trace_at", "uniform", [199, 200], t_ms=T), lt(0.5), pin=True)],
              "Run the lesson network as it is.",
              "The middle reaches 10.06 mV, as the book's eq 5.43 predicts. "
              "It looks like a bell curve but it is an upside-down cosh with exponential tails (Fig 5.4).",
              run_ms=T, instruments=[i_profile("uniform", [T], "Uniform input over 2 mm")]),
        challenge("hit_ten", "Challenge: reach 10 mV in the middle",
                  "Make the voltage at x = 0 of the both dendrite at least 10 mV. Change only the two input currents.",
                  [("both", "inj1_amp", 0.0, 400.0, 5.0), ("both", "inj2_amp", 0.0, 400.0, 5.0)],
                  [C(at("both", 200, T), ge(10.0))],
                  ["The cable is linear: doubling both currents doubles every voltage.",
                   "5.86 mV at 100 pA each, so you need about 171 pA each."],
                  "175 pA each gives 10.2 mV. In a linear system you can scale the answer instead of re-running it.",
                  [("both", "inj1_amp", 175.0), ("both", "inj2_amp", 175.0)], run_ms=T),
        narr("limits", "When superposition breaks",
             "Real synapses are conductances, not currents. Active channels are strongly nonlinear. "
             "Then inputs no longer simply add.\n\n"
             "Current inputs on a passive cable are mainly a test for our solvers. They have exact answers to check against."),
        narr("dimensionless", "Measure in lambda and tau",
             "Measure distance in lambdas and time in taus. Then every passive cable obeys the same equation.\n\n"
             "The book starts this rescaling and marks the section as unfinished. The idea is all you need: one shape fits every cable."),
        reflect("conductance_not_add", "Why conductances do not add",
                "Two conductance synapses sit at the same place. Why is their joint effect less than the sum?",
                "Each synapse's current is G (E - V). The first one raises V, which shrinks the driving force of the second, so the total is less than the sum."),
    ]
    mis = {"statement": "Two equal inputs make the voltage under each one double.",
           "why_plausible": "Adding two equal things usually doubles the result.",
           "correct_view": "Each input's voltage at the other site has decayed (to exp(-2) here), so the sum at each site is only 13.5% above one input alone (Maida pp. 155-157). Only at the midpoint, by symmetry, do two equal contributions meet.",
           "how_attacked": "predict_sum asks for the voltage under one of two inputs; superposition measures 9.03 mV, not 16."}
    meta = {"intro": ms(["S1"], "two-inputs"),
            "predict_sum": ms(["S1"], "two-inputs"),
            "superposition": ms(["S2"], "two-inputs", figures=["5.3"], requires=["instrument:profile"]),
            "green": ms(["S3"], "green"),
            "predict_uniform": ms(["S4"], "uniform"),
            "uniform": ms(["S4"], "uniform", figures=["5.4"], requires=["instrument:profile"],
                          note="Uniform input via segment line current seg2_iline = 0.1 pA/um (= 1e-10 A per mm)."),
            "hit_ten": ms(anchor="two-inputs", note="Bonus lab (user mandate): linearity used to scale the inputs."),
            "limits": ms(["S5"], "limits"),
            "dimensionless": ms(["S6"], "dimensionless"),
            "conductance_not_add": ms(["S7"], "limits")}
    build("t05_04_superposition", U, "Adding inputs: superposition on a passive cable",
          "On a passive cable, responses simply add. You test it with two inputs, spread an input over 2 mm, and use linearity to hit a target voltage.",
          mis, ["Predict the sum of two inputs on a passive cable.",
                "Explain why superposition holds only for linear (passive, current) inputs.",
                "Describe the cosh-shaped response to a uniform input and the idea of dimensionless variables."],
          ["bionet.cable_passive"], net, rec, {"left": [300.0, 0.0], "right": [300.0, 120.0], "both": [300.0, 240.0], "uniform": [300.0, 360.0]},
          {"items": ["5.3", "5.4"], "figures": ["5.3", "5.4"], "pages": [155, 158]}, steps,
          ["A passive cable is linear: responses to current inputs add.",
           "The point response exp(-|x| / lambda) is the building block of every steady pattern.",
           "A uniform input gives a cosh-shaped middle with exponential tails; conductance and active inputs break superposition."],
          [quiz("Two equal inputs 2 lambda apart: the voltage under one of them is multiplied by...", ["2", "1.135", "1"], 1,
                "The other input contributes exp(-2) = 0.135 of its own peak."),
           quiz("Superposition fails for...", ["Current inputs on a passive cable", "Conductance or active inputs", "Steady inputs"], 1,
                "Conductances and channels depend on the voltage itself, which makes the system nonlinear.")],
          meta, ["t05_03_length_constant"], references=["Chapter 5, pp. 155-158."], labs=["14_book_ch5_cable"])


if __name__ == "__main__":
    t05_01(); t05_02(); t05_03(); t05_04()
