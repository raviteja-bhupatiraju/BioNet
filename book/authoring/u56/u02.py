from lib import *

U = "u02_idealized_neurons"
CH2 = BOOK + ", chapter 2 (Idealized Spiking Neurons)"


def lif_d(**kw):
    p = dict(LIF_DEFAULTS)
    p.update(kw)
    return p


def nlif(a=None, b=None, dur=1000.0, probes=("cell_a", "cell_b")):
    network = net([lif("cell_a", 1, **lif_d(**(a or {}))), lif("cell_b", 1, **lif_d(**(b or {})))])
    record = {"duration_ms": dur, "probes": [probe(p) for p in probes]}
    return network, record


LAYOUT_AB = {"cell_a": [0.0, 0.0], "cell_b": [0.0, 140.0]}
TRACE_AB = [inst_trace(tr("cell_a"), tr("cell_b"), title="Membrane voltage")]


# ---------------------------------------------------------------- t02_01
def t02_01():
    lid = "t02_01_charge_ohm"
    network, record = nlif({"v_th": 20.0}, {"v_th": 20.0}, 300.0)
    steps = [
        narrative("charge_current", "Charge and current",
                  "Electric charge comes in tiny units, the charge of one proton. Current is how much charge flows past a point each second. "
                  "One ampere is one coulomb per second. In neurons the moving charges are ions, such as sodium and potassium."),
        narrative("ohm", "Ohm's law",
                  "Push a current I through a resistor R and a voltage V = I x R appears across it. This is Ohm's law. "
                  "Conductance G = 1/R measures how easily current flows, so I = G x V. "
                  "In series, resistances add. Side by side, in parallel, conductances add."),
        narrative("explore_ohm", "Play with Ohm's law",
                  "Move the sliders for current and resistance and watch the voltage. Then put a second resistor in series or in parallel. "
                  "In series the resistances add. In parallel the conductances add, so the total resistance drops."),
        predict_num("predict_ohm", "Steady voltage",
                    "Cell A has a membrane resistance of 80 megaohms. That is 0.08 mV per pA. It rests at -65 mV. "
                    "We inject a steady 100 pA. Where does the voltage settle, in mV?",
                    -57, 1, "mV",
                    "The voltage change is I x R = 100 pA x 0.08 mV/pA = 8 mV. So the cell settles at -65 + 8 = -57 mV.",
                    observe=[q("v_max", "cell_a", 200, 300)], setup=[pset("cell_a", "i_e", 100)],
                    controls=controls([("cell_a", "i_e")]), instruments=TRACE_AB),
        checkpoint("ohm_check", "Check Ohm",
                   [cond(q("v_max", "cell_a", 200, 300), approx(-57.0, 0.05))],
                   "With 100 pA the voltage should level off at -57 mV.",
                   "Exactly -57 mV. The membrane acts like a resistor once the voltage has stopped changing.",
                   setup=[pset("cell_a", "i_e", 100)], controls=controls([("cell_a", "i_e")]), instruments=TRACE_AB),
        predict_choice("predict_parallel", "Twice the membrane",
                       "Cell B has twice the membrane area of cell A. So it has twice as many leak channels side by side. "
                       "It gets the same 100 pA. Will its voltage rise more or less than cell A's?",
                       ["More", "Less: half as much", "The same"], 1,
                       "Channels in parallel add their conductances. Twice the conductance is half the resistance: 4 mV instead of 8 mV.",
                       observe=[q("v_max", "cell_a", 200, 300)], setup=[pset("cell_a", "i_e", 100)], instruments=TRACE_AB),
        manipulation("double_area", "Build the bigger cell",
                     "Give cell B twice the capacitance, 500 pF, and a current of 100 pA. Doubling the area doubles both the capacitance and the leak.",
                     [expect("cell_b", "c_m", 500, 1), expect("cell_b", "i_e", 100, 0.5)],
                     [cond(q("v_max", "cell_b", 200, 300), approx(-61.0, 0.05))],
                     "Cell B settles at -61 mV, only 4 mV above rest. Its resistance is 20 ms / 500 pF = 0.04 mV per pA.",
                     controls=controls([("cell_b", "tau_m")], [pctl("cell_b", "c_m", 100, 1000, 50), pctl("cell_b", "i_e", 0, 500, 10)]),
                     instruments=TRACE_AB),
        challenge("half_area", "A smaller cell",
                  "Make cell B settle at -49 mV with 100 pA. Change only its size, the capacitance c_m.",
                  [cond(q("v_max", "cell_b", 200, 300), between(-49.1, -48.9))],
                  ["You need a 16 mV rise, so R = 16/100 = 0.16 mV per pA.", "R = tau_m / c_m, and tau_m stays 20 ms."],
                  "c_m = 125 pF. Half the area means half the conductance and twice the resistance.",
                  setup=[pset("cell_b", "i_e", 100)],
                  controls=controls([("cell_b", "i_e"), ("cell_b", "tau_m")], [pctl("cell_b", "c_m", 50, 1000, 5)]),
                  solution=[pset("cell_b", "c_m", 125)], instruments=TRACE_AB),
        reflection("area_conductance", "Why conductance?",
                   "Why do neuroscientists prefer conductance to resistance when they describe membranes?",
                   "Conductance grows in step with membrane area and channel number, because channels work in parallel. "
                   "Resistance falls as one over the area, which is harder to picture."),
    ]
    L = lesson(lid, "Charge, current, voltage and Ohm's law",
               "Meet the electrical words of neuroscience: charge, current, voltage, resistance and conductance. "
               "Then use Ohm's law to predict where a model cell's voltage settles, and change the cell's size.",
               ["Adding more resistors always means more resistance.",
                "In series that is true, and in everyday life 'more obstacles' means 'harder to pass'.",
                "In parallel, conductances add, so the total resistance falls. A bigger membrane has more channels in parallel and "
                "a smaller resistance (Maida pp. 45-46). Honest caveat: the model cell has one uniform leak; real channels are not "
                "all open, and their conductance changes with voltage.",
                "predict_parallel and double_area: twice the area gives half the voltage change; half_area gives twice."],
               ["Define charge, current, voltage, resistance and conductance.",
                "Use V = I R and I = G V.",
                "Add resistances in series and conductances in parallel.",
                "Explain why membrane conductance grows with area."],
               ["bionet.lif"],
               [CH2 + ", sections 2.1 and 2.2.1, pp. 41-46.", "Koch C (1999) Biophysics of Computation. Oxford University Press."],
               network, record, steps,
               ["Current is charge per second; V = I R; G = 1/R.",
                "Series resistances add; parallel conductances add.",
                "A bigger membrane has a larger conductance and a smaller resistance."],
               [quiz("Two 10 nS conductances in parallel give...", ["5 nS", "20 nS", "100 nS"], 1, "Parallel conductances add."),
                quiz("100 pA through 80 megaohms gives...", ["0.8 mV", "8 mV", "80 mV"], 1, "100 pA x 0.08 mV/pA = 8 mV.")],
               book={"figures": ["2.1", "2.2"], "pages": [41, 46]}, layout=LAYOUT_AB)
    write(U, lid, L)


# ---------------------------------------------------------------- t02_02
def t02_02():
    lid = "t02_02_membrane_capacitor"
    network, record = nlif({"tau_m": 200.0, "v_th": 20.0, "i_e": 250.0}, {"tau_m": 200.0, "v_th": 20.0, "i_e": 250.0}, 20.0)
    steps = [
        narrative("plates", "Two plates and an insulator",
                  "A capacitor is two conductors separated by a thin insulator. In a cell, the salty fluids inside and outside are the plates. "
                  "The membrane is the insulator. It is only about 7 nanometres thick."),
        narrative("q_cv", "Charge and voltage",
                  "Move a charge Q from one plate to the other and a voltage V = Q/C appears. C is the capacitance. "
                  "If a current I flows in, the voltage changes at the rate dV/dt = I/C. "
                  "A handy fact: 1 pA into 1 pF changes the voltage by 1 mV every ms."),
        predict_num("predict_slope", "How fast does it rise?",
                    "We inject 250 pA into a 250 pF membrane. How far does the voltage rise in the first 2 ms, in mV?",
                    2, 0.2, "mV",
                    "dV/dt = I/C = 250/250 = 1 mV per ms. So the voltage rises by about 2 mV in 2 ms. The leak has barely started to matter.",
                    observe=[q("v_max", "cell_a", 0, 2.05)], controls=controls([("cell_a", "i_e"), ("cell_a", "c_m")]), instruments=TRACE_AB),
        checkpoint("slope_check", "Measured",
                   [cond(q("v_max", "cell_a", 0, 2.05), approx(-63.010, 0.02)),
                    cond(q("v_max", "cell_a", 0, 10.05), approx(-55.246, 0.02))],
                   "After 2 ms cell A should be near -63.0 mV, and after 10 ms near -55.2 mV.",
                   "A perfect capacitor would give -63.0 and -55.0 mV. The model gives -63.01 and -55.25 mV. "
                   "After 10 ms the leak has taken away a quarter of a millivolt. The start is capacitor-like; then the resistor joins in.",
                   controls=controls([("cell_a", "i_e"), ("cell_a", "c_m")]), instruments=TRACE_AB),
        manipulation("bigger_c", "Double the capacitance",
                     "Give cell B a capacitance of 500 pF, twice the area, with the same 250 pA. Predict the rise in 2 ms, then run.",
                     [expect("cell_b", "c_m", 500, 1)],
                     [cond(q("v_max", "cell_b", 0, 2.05), approx(-64.005, 0.02))],
                     "Twice the capacitance gives half the slope: about 1 mV in 2 ms.",
                     controls=controls([("cell_b", "i_e")], [pctl("cell_b", "c_m", 100, 1000, 50)]), instruments=TRACE_AB),
        narrative("rest", "A battery inside",
                  "A real cell rests near -65 mV, not at 0. Differences in ion concentrations act like batteries. Chapter 4 explains them."),
        reflection("why_slow", "Why can't the voltage jump?",
                   "Use I = C dV/dt to explain why a small current cannot change a neuron's voltage instantly.",
                   "A current only sets the speed of the change. Charging the membrane capacitance takes time, so the voltage follows the input with a delay."),
    ]
    L = lesson(lid, "The membrane is a capacitor",
               "The thin cell membrane between two salty fluids is a capacitor. Inject a current and measure how fast the "
               "voltage climbs: dV/dt = I/C. Then double the capacitance and halve the slope.",
               ["Current makes the voltage jump instantly.",
                "In a plain resistor circuit the voltage follows the current at once, and switches seem to act instantly.",
                "A current changes the rate of voltage change, dV/dt = I/C; the membrane capacitance must charge first (Maida "
                "pp. 46-48). Honest caveat: a real membrane also leaks, so the pure-capacitor picture holds only for the first "
                "few ms, as slope_check shows.",
                "predict_slope and slope_check measure a 1 mV/ms climb; bigger_c halves it."],
               ["Use Q = C V and I = C dV/dt.",
                "Explain why the membrane, 7 nm of lipid between salty fluids, is a capacitor.",
                "Predict the initial slope of the voltage under a current step."],
               ["bionet.lif"],
               [CH2 + ", section 2.2.1 (capacitance; the membrane as a biocapacitor), pp. 46-48.",
                "Hille B (2001) Ion Channels of Excitable Membranes, 3rd ed. Sinauer."],
               network, record, steps,
               ["C = Q/V and dV/dt = I/C.",
                "Membranes have about 1 microfarad per square centimetre.",
                "A bigger area means a bigger C and a slower voltage change."],
               [quiz("250 pA into 250 pF changes the voltage at...", ["0.25 mV/ms", "1 mV/ms", "250 mV/ms"], 1, "pA/pF = mV/ms, and 250/250 = 1."),
                quiz("Doubling C makes the initial slope...", ["twice as steep", "half as steep", "the same"], 1, "dV/dt = I/C.")],
               book={"figures": ["2.3"], "pages": [46, 48]}, layout=LAYOUT_AB)
    write(U, lid, L)


# ---------------------------------------------------------------- t02_03
def t02_03():
    lid = "t02_03_rc_discharge"
    network = net([pop("rc", "book.rc_circuit", V0=10.0, E=0.0, R=0.0012, C=3000.0, t_switch=1e7)], dt=0.01)
    record = {"duration_ms": 20.0, "probes": [probe("rc")]}
    vis = [("rc", "V0"), ("rc", "R"), ("rc", "C"), ("rc", "E")]
    insts = [inst_trace(tr("rc"), title="Capacitor voltage")]
    steps = [
        narrative("kirchhoff", "Currents must balance",
                  "Kirchhoff's junction rule says the currents meeting at a point add up to zero. Charge cannot pile up in a wire. "
                  "In an RC circuit the capacitor's current must flow out through the resistor. That gives C dV/dt = -V/R."),
        predict_num("predict_one_tau", "After one time constant",
                    "The capacitor starts at 10 mV. Its time constant is tau = R x C = 1.2 megaohms x 3 nF = 3.6 ms. What is the voltage after 3.6 ms, in mV?",
                    3.68, 0.2, "mV",
                    "V = V0 x e^-1 = 10 x 0.368 = 3.68 mV.",
                    extra_observe=[xq("trace_at", "rc", t_ms=3.6)], controls=controls(vis), instruments=insts),
        checkpoint("decay", "The curve",
                   [cond(q("v_max", "rc", 0, 20), between(9.9, 10.0))],
                   "At 3.6 ms the voltage should be 3.68 mV, and at 18 ms about 0.07 mV.",
                   "Every 3.6 ms the voltage keeps 36.8 percent of what it had. After five time constants, less than 1 percent is left.",
                   controls=controls(vis), instruments=insts,
                   extra_conditions=[xcond(xq("trace_at", "rc", t_ms=3.6), approx(3.679, 0.01)),
                                     xcond(xq("trace_at", "rc", t_ms=18.0), approx(0.067, 0.005))]),
        manipulation("double_r", "Twice the resistance",
                     "Double R to 2.4 megaohms and run. Where is the voltage at 3.6 ms now?",
                     [expect("rc", "R", 0.0024, 0.00005)], [],
                     "Now tau = 7.2 ms, so at 3.6 ms only half a time constant has passed. V = 10 x e^-0.5 = 6.07 mV.",
                     controls=controls(vis, [pctl("rc", "R", 0.0003, 0.005, 0.0001)]), instruments=insts,
                     extra_conditions=[xcond(xq("trace_at", "rc", t_ms=3.6), approx(6.065, 0.01))]),
        challenge("match_tau", "Fit a cell",
                  "A real neuron's voltage falls to 37 percent in 20 ms. Its resistance is 80 megaohms. Choose C to match it.",
                  [], ["tau = R x C, and you need tau = 20 ms.", "20 ms / 80 megaohms = 0.25 nF, which is 250 pF."],
                  "C = 250 pF, which is 0.25 nF. That is exactly BioNet's standard model cell: 80 megaohms x 250 pF = 20 ms.",
                  setup=[pset("rc", "R", 0.08)], controls=controls(vis, [pctl("rc", "C", 10, 1000, 10)]),
                  solution=[pset("rc", "C", 250.0)], instruments=insts,
                  extra_conditions=[xcond(xq("trace_at", "rc", t_ms=20.0), between(3.60, 3.76))]),
        manipulation("negative_start", "Starting below zero",
                     "Set the starting voltage V0 to -10 mV and run. Which way does the curve go now?",
                     [expect("rc", "V0", -10, 0.1)], [],
                     "The curve flips. It rises from -10 mV toward 0. The circuit always relaxes to its resting value, here 0 mV.",
                     controls=controls(vis, [pctl("rc", "V0", -20, 20, 1)]), instruments=insts,
                     extra_conditions=[xcond(xq("trace_at", "rc", t_ms=3.6), approx(-3.679, 0.01))]),
        narrative("erratum", "A small slip in the book",
                  "The book lists C = 3 x 10^-19 F for the cat motoneuron (p. 51). That must be 3 x 10^-9 F, or 3 nF. "
                  "Only that value gives tau = 3.6 ms with R = 1.2 megaohms."),
        reflection("fraction", "Fractions, not amounts",
                   "Why does an exponential decay never quite reach zero?",
                   "Each moment removes a fixed fraction of what is left. The remainder keeps shrinking but never vanishes."),
    ]
    L = lesson(lid, "Letting go: the RC discharge",
               "A charged capacitor drains through a resistor. Use Kirchhoff's rule to get the equation, predict the voltage "
               "after one time constant, and fit the time constant of a real cell.",
               ["A discharging capacitor loses the same amount of voltage every millisecond.",
                "Draining a bathtub at a steady rate or spending a fixed sum each day are linear processes, and the start of the "
                "curve looks almost straight.",
                "It loses the same fraction per unit time: 63 percent per time constant tau = R C, because the current through the "
                "resistor shrinks with the voltage (Maida pp. 49-51). Honest caveat: a real membrane is not one uniform RC "
                "circuit, so measured decays can have several time constants.",
                "decay shows 36.8 percent left after one tau and 0.7 percent after five; double_r doubles tau."],
               ["Apply the junction rule to get C dV/dt = -V/R.",
                "Solve it as V = V0 exp(-t/tau) with tau = R C.",
                "Read tau off a decay curve."],
               ["book.rc_circuit"],
               [CH2 + ", section 2.2.1 (Kirchhoff's laws; the RC discharge), pp. 49-51.",
                "Eccles JC (1973) The Understanding of the Brain. McGraw-Hill."],
               network, record, steps,
               ["Kirchhoff's junction rule gives C dV/dt = -V/R.",
                "V = V0 exp(-t/tau) with tau = R C.",
                "37 percent is left after one tau; less than 1 percent after five."],
               [quiz("R = 1.2 megaohms and C = 3 nF give tau = ...", ["0.36 ms", "3.6 ms", "36 ms"], 1, "1.2 x 3 = 3.6 ms."),
                quiz("After two time constants the voltage is...", ["0", "e^-2, about 13.5 percent", "50 percent"], 1, "Each tau multiplies by 1/e.")],
               engine="julia", book={"figures": ["2.4"], "pages": [49, 51]}, layout={"rc": [0.0, 0.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_04
def t02_04():
    lid = "t02_04_rc_battery"
    network = net([lif("cell_a", 1, **lif_d(tau_m=3.6, v_th=20.0, i_e=694.4444)), lif("cell_b", 1, **lif_d(v_th=20.0)),
                   pop("rc", "book.rc_circuit", V0=20.0, E=10.0, R=0.0012, C=3000.0, t_switch=0.0)])
    record = {"duration_ms": 25.0, "probes": [probe("cell_a"), probe("cell_b"), probe("rc")]}
    insts = TRACE_AB
    steps = [
        narrative("battery", "An ideal battery",
                  "An ideal battery keeps a fixed voltage E, whatever is connected to it. Put one in series with the resistor. "
                  "Now the capacitor charges toward E instead of draining to 0."),
        predict_num("predict_63", "After one time constant",
                    "Cell A starts at -65 mV. Its input acts like a battery that pulls it toward -55 mV. Its time constant is 3.6 ms. "
                    "Where is it after 3.6 ms, in mV?",
                    -58.7, 0.3, "mV",
                    "It covers 1 - 1/e = 63 percent of the 10 mV gap. So it is at -65 + 6.32 = -58.68 mV.",
                    observe=[q("v_max", "cell_a", 0, 3.65)], controls=controls([("cell_a", "tau_m"), ("cell_a", "i_e")]), instruments=insts),
        checkpoint("charge_curve", "The charging curve",
                   [cond(q("v_max", "cell_a", 0, 3.65), approx(-58.679, 0.02)),
                    cond(q("v_max", "cell_a", 0, 18.05), approx(-55.067, 0.02))],
                   "After 3.6 ms cell A should be at -58.68 mV, and after 18 ms at -55.07 mV.",
                   "After five time constants, 18 ms, the cell has covered 99.3 percent of the way to -55 mV.",
                   controls=controls([("cell_a", "tau_m"), ("cell_a", "i_e")]), instruments=insts),
        challenge("same_end_slower", "Same end, slower",
                  "Cell B has a time constant of 20 ms. Choose its current so that it heads for the same -55 mV.",
                  [cond(q("v_max", "cell_b", 0, 20.05), approx(-58.679, 0.05)),
                   cond(q("v_max", "cell_b", 0, 3.65), lt(-63))],
                  ["The end point is v_rest + I x R.", "Cell B has R = 20 ms / 250 pF = 0.08 mV per pA, and you need 10 mV."],
                  "125 pA gives 125 x 0.08 = 10 mV. Same destination, different speed. "
                  "Cell B needs 20 ms to cover 63 percent of the way, where cell A needed 3.6 ms.",
                  controls=controls([("cell_b", "tau_m")], [pctl("cell_b", "i_e", 0, 300, 0.5)]),
                  solution=[pset("cell_b", "i_e", 125.0)], instruments=insts),
        narrative("shift_only", "The battery only shifts",
                  "Compare this with the discharge. The curve has the same exponential shape. It is just centred on E instead of 0. "
                  "A battery shifts the resting value. It does not change the speed."),
        predict_num("predict_above", "Starting above the battery",
                    "Back to the RC circuit, with a 10 mV battery and tau = 3.6 ms. This time the capacitor starts at 20 mV, twice E. "
                    "What is the voltage after 3.6 ms, in mV?",
                    13.68, 0.3, "mV",
                    "It falls toward 10 mV and covers 63 percent of the 10 mV gap. V = E (1 + e^-1) = 13.68 mV.",
                    extra_observe=[xq("trace_at", "rc", t_ms=3.6)], instruments=[inst_trace(tr("rc"))]),
        checkpoint("start_above", "Falling toward the battery",
                   [cond(q("v_max", "rc", 0, 20), between(19.7, 20.0))],
                   "Starting at 20 mV with a 10 mV battery, the voltage at 3.6 ms should be 13.68 mV.",
                   "The voltage falls from 20 toward 10 mV. The same rule holds from any start: it covers 63 percent of the remaining gap each tau.",
                   controls=controls([("rc", "V0"), ("rc", "E")]), instruments=[inst_trace(tr("rc"))],
                   extra_conditions=[xcond(xq("trace_at", "rc", t_ms=3.6), approx(13.679, 0.01)), xcond(xq("trace_at", "rc", t_ms=18.0), approx(10.067, 0.005))]),
        reflection("two_roles", "Two jobs",
                   "In one sentence each: what does the battery do, and what does tau do?",
                   "The battery sets the value the voltage settles at. Tau = R C sets how fast it gets there."),
    ]
    L = lesson(lid, "Charging toward a battery",
               "Add a battery to the RC circuit and the capacitor charges toward it. Predict the 63 percent point, give a "
               "slower cell the same destination, and start above the battery.",
               ["The resistor decides where the voltage ends up.",
                "The resistor is the part that 'resists', so it seems to set the final level; and in V = I R it does set the voltage.",
                "The battery, the steady value, decides where the voltage ends; R times C decides only how fast (Maida p. 53). "
                "In the model cell the steady value is v_rest + I R, so R matters through the injected current, not through tau. "
                "Honest caveat: in a real cell the 'battery' is the resting potential plus synaptic and channel reversal potentials.",
                "same_end_slower gives a cell with a different tau the same end point; start_above starts above the battery."],
               ["Solve tau dV/dt = E - V.",
                "Explain that the battery shifts the end value and tau sets the speed.",
                "Handle any start value, such as V(0) = 0 or 2E."],
               ["bionet.lif", "book.rc_circuit"],
               [CH2 + ", section 2.2 (voltage source) and 2.2.2, pp. 52-53."],
               network, record, steps,
               ["tau dV/dt = E - V has the solution V = E + (V0 - E) exp(-t/tau).",
                "63 percent of the gap is covered in each tau.",
                "The battery sets the end point; tau sets the pace."],
               [quiz("From 0 toward E = 10 mV, after one tau the voltage is...", ["3.7 mV", "6.3 mV", "10 mV"], 1, "63 percent of 10 mV."),
                quiz("Doubling R in an RC circuit with a battery changes...", ["the end value", "only the speed", "nothing"], 1,
                     "The battery still sets the end; tau = R C doubles.")],
               engine="julia", book={"figures": ["2.5"], "pages": [52, 53]},
               layout={"cell_a": [0.0, 0.0], "cell_b": [0.0, 140.0], "rc": [220.0, 70.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_05
def t02_05():
    lid = "t02_05_if_neuron"
    network, record = nlif()
    va = [("cell_a", "i_e")]
    steps = [
        narrative("if_circuit", "Add a threshold",
                  "Take the RC circuit and add a current source and a switch. When the voltage reaches a threshold, the switch closes for an instant. "
                  "The cell 'fires' and the voltage snaps back. That is the integrate-and-fire neuron."),
        narrative("if_equation", "The equation",
                  "Below threshold the cell is an RC circuit with an input current: C dV/dt = -(V - E_rest)/R + I. "
                  "Its voltage aims at a steady value, V_inf = E_rest + R x I.",
                  equations=[{"component": "bionet.lif", "ode": 0, "caption": "Below threshold: an RC circuit driven by a current."}]),
        predict_choice("predict_fire_150", "Will it fire?",
                       "The threshold is -50 mV. Cell A rests at -65 mV with R = 0.08 mV per pA. We inject 150 pA. Will it ever fire?",
                       ["Yes, eventually.", "Never."], 1,
                       "V_inf = -65 + 150 x 0.08 = -53 mV, below -50 mV. The voltage stops climbing before it reaches threshold.",
                       observe=[q("spike_count", "cell_a", 0, 1000), q("v_max", "cell_a", 500, 1000)],
                       setup=[pset("cell_a", "i_e", 150)], controls=controls(va), instruments=TRACE_AB),
        checkpoint("saturation", "The saturation voltage",
                   [cond(q("spike_count", "cell_a", 0, 1000), le(0)), cond(q("v_max", "cell_a", 500, 1000), approx(-53.0, 0.05))],
                   "At 150 pA cell A should never fire and should level off at -53 mV.",
                   "The voltage levels off at -53 mV and stays there. You could wait forever: no spike.",
                   setup=[pset("cell_a", "i_e", 150)], controls=controls(va), instruments=TRACE_AB),
        predict_num("predict_rheobase", "The smallest current that fires",
                    "What is the smallest steady current that makes cell A fire, in pA?",
                    187.5, 10, "pA",
                    "Firing needs V_inf to reach V_th, so I = (V_th - E_rest)/R = 15/0.08 = 187.5 pA. This current is the rheobase (book eq. 2.30).",
                    observe=[q("spike_count", "cell_a", 0, 1000)], controls=controls(va), instruments=TRACE_AB),
        manipulation("around_rheobase", "Just below and just above",
                     "Set cell A to 175 pA and cell B to 200 pA, then run.",
                     [expect("cell_a", "i_e", 175, 0.5), expect("cell_b", "i_e", 200, 0.5)],
                     [cond(q("spike_count", "cell_a", 0, 1000), le(0)),
                      cond(q("v_max", "cell_a", 500, 1000), approx(-51.0, 0.05)),
                      cond(q("first_spike_time", "cell_b", 0, 1000), approx(55.5, 0.3))],
                     "25 pA decides everything. Cell A levels off at -51 mV. Cell B fires, but only after 55.5 ms. "
                     "Near the rheobase the last millivolt is slow, so the first spike comes late.",
                     controls=controls([], [pctl("cell_a", "i_e", 0, 500, 5), pctl("cell_b", "i_e", 0, 500, 5)]), instruments=TRACE_AB),
        narrative("sign_convention", "A sign trap",
                  "Physiologists call inward current negative, even though it makes the voltage rise. The book follows this habit. "
                  "So it writes -I in Kirchhoff's sum. In BioNet a positive i_e always pushes the voltage up."),
        reflection("integrator", "Why 'integrate'?",
                   "What does the cell 'integrate', and what does the leak do to it?",
                   "It adds up input current over time, as charge on the membrane. The leak lets charge drain away, so only recent input counts."),
    ]
    L = lesson(lid, "The integrate-and-fire neuron",
               "Add a threshold switch to the RC circuit and you have the integrate-and-fire neuron. Predict whether a current "
               "will ever make it fire, find the rheobase, and test currents just below and above it.",
               ["Any steady input eventually makes a neuron fire.",
                "Inputs add up over time, so it seems that waiting long enough must reach the threshold.",
                "If E_rest + R I stays below threshold the integrate-and-fire neuron never fires, however long you wait, because the "
                "leak balances the input (Maida p. 56). Honest caveat: real neurons have noise and slow currents, so near the "
                "rheobase they can fire now and then.",
                "saturation shows a cell parked at -53 mV forever; around_rheobase shows 25 pA deciding between silence and firing."],
               ["Extend the RC circuit with an injected current and a threshold switch.",
                "Write C dV/dt = -(V - E_rest)/R + I.",
                "Predict whether a current makes the cell fire by comparing V_inf with V_th."],
               ["bionet.lif"],
               [CH2 + ", sections 2.3 and 2.3.1, pp. 53-56.", "Lapicque L (1907) J Physiol Pathol Gen 9:620-635."],
               network, record, steps,
               ["Integrate-and-fire = RC circuit + current + threshold switch.",
                "V_inf = E_rest + R I; the cell fires only if V_inf reaches V_th.",
                "Rheobase = (V_th - E_rest)/R."],
               [quiz("V_th - E_rest = 15 mV and R = 0.1 mV/pA. The rheobase is...", ["15 pA", "150 pA", "1500 pA"], 1, "15/0.1 = 150 pA."),
                quiz("Below the rheobase the cell...", ["fires slowly", "never fires", "fires once"], 1, "The voltage levels off below threshold.")],
               book={"figures": ["2.6"], "pages": [53, 56]}, layout=LAYOUT_AB)
    write(U, lid, L)


# ---------------------------------------------------------------- t02_06
def t02_06():
    lid = "t02_06_reset_refractory"
    network, record = nlif({"i_e": 1000.0}, None, 1000.0, probes=("cell_a",))
    insts = [inst_trace(tr("cell_a"), title="Cell A voltage"), inst_raster("cell_a")]
    steps = [
        narrative("reset", "Fire, reset, repeat",
                  "After a spike the voltage jumps back to a reset value and the climb starts again. "
                  "The book writes this by measuring time from the last spike, t_f. With a steady input the cell fires like a clock."),
        predict_num("predict_first", "How soon?",
                    "Cell A gets a big current, 1000 pA, so it heads for +15 mV. The threshold is -50 mV. When does it first fire, in ms?",
                    4.2, 0.5, "ms",
                    "T = tau ln((V_inf - E_rest)/(V_inf - V_th)) = 20 ln(80/65) = 4.15 ms. The model checks the threshold at the end of each 0.1 ms step, so it fires at 4.2 ms.",
                    observe=[q("first_spike_time", "cell_a", 0, 1000)], controls=controls([("cell_a", "i_e"), ("cell_a", "t_ref")]), instruments=insts),
        checkpoint("clamp", "Watch the clamp",
                   [cond(q("first_spike_time", "cell_a", 0, 1000), approx(4.2, 0.15)),
                    cond(q("v_max", "cell_a", 4.25, 6.15), approx(-70.0, 0.01))],
                   "The first spike should come at 4.2 ms, followed by 2 ms flat at -70 mV.",
                   "For 2 ms the voltage sits flat at -70 mV, even with a huge input. "
                   "BioNet uses the book's 'standard approach': during the refractory period the voltage is clamped.",
                   controls=controls([("cell_a", "i_e"), ("cell_a", "t_ref")]), instruments=insts),
        predict_num("predict_tref0", "No rest at all",
                    "At 1000 pA the cell fires 135 times per second with t_ref = 2 ms. If t_ref were 0, how fast would it fire, in Hz?",
                    185, 15, "Hz",
                    "Each interval loses its 2 ms rest. 7.4 ms becomes 5.4 ms, so 135 Hz becomes 185 Hz.",
                    observe=[q("mean_rate", "cell_a", 200, 1000)], controls=controls([("cell_a", "t_ref")]), instruments=insts),
        manipulation("tref_sweep", "Change the rest",
                     "Try t_ref = 0 ms and run. Then set t_ref = 5 ms and run again. Note the rate each time.",
                     [expect("cell_a", "t_ref", 5, 0.01)],
                     [cond(q("mean_rate", "cell_a", 200, 1000), approx(96.25, 2))],
                     "0 ms gives 185 Hz, 2 ms gives 135 Hz and 5 ms gives 96 Hz. Each interval is the climb time plus t_ref.",
                     controls=controls([("cell_a", "i_e")], [pctl("cell_a", "t_ref", 0, 10, 0.5)]), instruments=insts),
        narrative("two_ways", "Two ways to be refractory",
                  "The book describes two methods. One clamps the voltage at reset: simple and standard. "
                  "The other keeps integrating but blocks the threshold. That is closer to biology, because an experimenter can still push the voltage up. "
                  "The two give different voltage traces but similar rates."),
        narrative("explore_refractory", "Compare the two methods",
                  "The explorer computes the firing rate both ways for the same cell. Move the current and the refractory period. "
                  "With the threshold blocked, the voltage keeps climbing during the rest, so the next spike comes sooner. "
                  "The difference is largest for strong currents."),
        reflection("which_method", "Which would you pick?",
                   "When would the 'block the threshold' method matter more than the clamp?",
                   "When input during the refractory period carries information. Think of strong synaptic input right after a spike. "
                   "With the threshold blocked, that charge is kept, and the next spike comes sooner."),
    ]
    L = lesson(lid, "Reset and the refractory period",
               "After each spike the integrate-and-fire neuron resets and rests. Watch the voltage clamp during the "
               "refractory period and see how the rest time adds to every interspike interval.",
               ["During the refractory period the neuron ignores input because it is 'off'.",
                "The word 'refractory' and the flat trace both suggest a switched-off cell.",
                "In the standard model the voltage is clamped at reset; in a real cell input still charges the membrane, but "
                "sodium channels cannot reopen yet (Maida p. 56). Both versions are modelling choices. Honest caveat: real "
                "refractoriness is gradual, with a relative refractory period after the absolute one.",
                "clamp shows the 2 ms flat stretch at -70 mV despite 1000 pA; two_ways contrasts the clamp with blocking the threshold."],
               ["Explain reset-and-restart, with time measured from the last spike t_f.",
                "See the voltage clamp during t_ref.",
                "Measure how t_ref changes the rate.",
                "Compare the two refractory implementations."],
               ["bionet.lif"],
               [CH2 + ", sections 2.3.2 and 2.3.3, p. 56."],
               network, record, steps,
               ["After a spike the voltage resets and the climb restarts: clock-like firing.",
                "t_ref adds to every interval.",
                "BioNet clamps V at v_reset during t_ref, the book's standard approach."],
               [quiz("The climb takes 5.4 ms and t_ref = 2 ms. The rate is...", ["185 Hz", "135 Hz", "500 Hz"], 1, "1/(7.4 ms) = 135 Hz."),
                quiz("During t_ref, BioNet's integrate-and-fire voltage...", ["keeps integrating", "is held at v_reset", "jumps to threshold"], 1,
                     "BioNet clamps the voltage at v_reset.")],
               book={"pages": [56]}, layout={"cell_a": [0.0, 0.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_07
FI_I = [300, 1000, 5000]


def t02_07():
    lid = "t02_07_isi_fi"
    pops = [lif("cell_a", 1, **lif_d(v_reset=-65.0, t_ref=0.0, i_e=250.0)), lif("cell_b", 1, **lif_d())]
    pops += [lif(f"f{i}", 1, **lif_d(t_ref=0.0, i_e=float(i))) for i in FI_I]
    pops += [lif(f"g{i}", 1, **lif_d(t_ref=2.0, i_e=float(i))) for i in FI_I]
    network = net(pops)
    record = {"duration_ms": 1000.0, "probes": [probe("cell_a")]}
    va = [("cell_a", "i_e"), ("cell_a", "t_ref"), ("cell_a", "v_reset")]
    insts = [inst_trace(tr("cell_a"), title="Cell A voltage"), inst_raster("cell_a")]
    fi_pops = [f"f{i}" for i in FI_I] + [f"g{i}" for i in FI_I]
    steps = [
        narrative("derive", "Solve for the interval",
                  "Start at rest. Above rest, the voltage grows as R x I x (1 - e^(-t/tau)). A spike happens when this reaches the threshold, "
                  "measured from rest. Solve for t and you get the interval: T = tau x ln(R I / (R I - V_th)). This is book eq. 2.29."),
        predict_num("predict_tau", "The book's trick",
                    "The book picks a threshold of (1 - 1/e) times R x I. Here R x I = 20 mV, so the threshold is 12.64 mV above rest. "
                    "What is the interval, in ms?",
                    20, 1, "ms",
                    "T = tau x ln(1/(1/e)) = tau x ln(e) = tau = 20 ms (book eq. 2.33).",
                    observe=[q("first_spike_time", "cell_a", 0, 1000)], setup=[pset("cell_a", "v_th", -52.36)],
                    controls=controls(va + [("cell_a", "v_th")]), instruments=insts),
        manipulation("isi_tau", "Make the interval equal tau",
                     "Set cell A's threshold to -52.36 mV, 12.64 mV above rest, and run.",
                     [expect("cell_a", "v_th", -52.36, 0.02)],
                     [cond(q("first_spike_time", "cell_a", 0, 1000), approx(20.1, 0.3)),
                      cond(q("mean_rate", "cell_a", 200, 1000), between(48, 51))],
                     "The cell fires every 20.1 ms: tau, plus up to one 0.1 ms step to notice the crossing. "
                     "This is the book's Fig. 2.8a, with tau = 20 ms instead of 1 s.",
                     controls=controls(va, [pctl("cell_a", "v_th", -60, -40, 0.01)]), instruments=insts),
        challenge("isi_2tau", "Make the interval 2 tau",
                  "Choose the threshold so that the cell fires every 40 ms, twice tau.",
                  [cond(q("mean_rate", "cell_a", 200, 1000), between(24, 26))],
                  ["You need e^(-T/tau) = e^-2.", "V_th = R I (1 - 1/e^2) = 17.29 mV above rest."],
                  "A threshold of -47.71 mV gives T = 40 ms, so 25 spikes per second. This is the book's Fig. 2.8b.",
                  controls=controls(va, [pctl("cell_a", "v_th", -60, -40, 0.01)]), solution=[pset("cell_a", "v_th", -47.71)], instruments=insts),
        manipulation("add_tref", "Add a refractory period",
                     "Keep the interval at tau and set t_ref = 2 ms.",
                     [expect("cell_a", "t_ref", 2, 0.01)],
                     [cond(q("mean_rate", "cell_a", 200, 1000), between(44, 46.3))],
                     "Now every interval is t_ref + tau = 22.1 ms, about 45 spikes per second.",
                     setup=[pset("cell_a", "v_th", -52.36)],
                     controls=controls([("cell_a", "i_e"), ("cell_a", "v_th")], [pctl("cell_a", "t_ref", 0, 5, 0.5)]), instruments=insts),
        predict_choice("predict_fi_shape", "Two f-I curves",
                       "Six standard cells get 300, 1000 or 5000 pA. Three have no refractory period, three have 2 ms. "
                       "How does the rate of the 2 ms cells grow at high current?",
                       ["Like the others, almost in a straight line.", "It bends and stays below 500 Hz.", "It falls."], 1,
                       "With t_ref the curve bends: the rate can never pass 1/t_ref = 500 Hz.",
                       observe=[q("mean_rate", "f5000", 200, 1000), q("mean_rate", "g5000", 200, 1000)],
                       instruments=[inst_raster(*fi_pops)]),
        checkpoint("fi_two_curves", "Six points on two curves",
                   [cond(q("mean_rate", "f300", 200, 1000), approx(42.5, 1.5)),
                    cond(q("mean_rate", "f1000", 200, 1000), approx(185.0, 2)),
                    cond(q("mean_rate", "f5000", 200, 1000), approx(908.75, 5)),
                    cond(q("mean_rate", "g300", 200, 1000), approx(38.75, 1.5)),
                    cond(q("mean_rate", "g1000", 200, 1000), approx(135.0, 2)),
                    cond(q("mean_rate", "g5000", 200, 1000), approx(322.5, 3))],
                   "Without t_ref: about 43, 185 and 909 Hz. With 2 ms: about 39, 135 and 323 Hz.",
                   "Without t_ref the rate keeps climbing, almost in a straight line at high current. "
                   "With t_ref it bends and can never pass 500 Hz.",
                   instruments=[inst_raster(*fi_pops)]),
        checkpoint("fi_sweep", "A whole f-I curve",
                   [], "The curve should be zero up to 175 pA, start at 200 pA, rise steadily, and reach about 323 Hz at 5000 pA.",
                   "Both curves start at the rheobase, 187.5 pA. Just above it the rate shoots up. Far above it, the rate bends toward 500 Hz.",
                   sweep={"pop": "cell_b", "name": "i_e", "values": [150.0, 175.0, 200.0, 250.0, 300.0, 400.0, 600.0, 1000.0, 2000.0, 5000.0],
                          "y": xq("mean_rate", "cell_b", 200, 1000), "label": "f-I curve, t_ref = 2 ms",
                          "conditions": [{"kind": "first_above", "level": 0.0, "test": approx(200, 0)},
                                         {"kind": "monotonic", "direction": "increasing", "test": le(0)},
                                         {"kind": "y_at", "x": 5000.0, "test": approx(322.5, 3)}]},
                   instruments=[{"kind": "sweep_curve", "title": "f-I curve"}]),
        narrative("fig27_note", "Reading Fig. 2.7",
                  "The book's Fig. 2.7 shows the same two shapes. One slip: its caption gives t_ref = 0.2 s for the 'realistic' curve. "
                  "The plotted rates, hundreds of spikes per second, need about 0.2 ms."),
        narrative("irregular", "Real neurons are not clocks",
                  "With a constant input the integrate-and-fire cell is a perfect clock. Real neurons in a living brain fire irregularly. "
                  "The book suggests the irregularity comes from the inputs, not from noise inside the cell. Section 2.5 makes irregular inputs."),
        reflection("invert", "Reading a rate backwards",
                   "A downstream cell sees 40 spikes per second. What must it 'know' to tell the input current?",
                   "It needs the f-I curve, which maps the rate back to a current. The curve is steep near the rheobase and flat near saturation, so the precision varies."),
    ]
    L = lesson(lid, "Interspike interval, rheobase and the f-I curve",
               "Derive the interval between spikes from the RC solution. Choose the threshold to make it one or two time "
               "constants. Then compare f-I curves with and without a refractory period.",
               ["Firing rate is proportional to input current.",
                "Twice the push feels like it should give twice the output, and at high current the curve without a refractory "
                "period does look almost straight.",
                "The rate is zero below the rheobase, rises steeply just above it and, with a refractory period, saturates toward "
                "1/t_ref; without t_ref it grows roughly linearly only at high current (Maida Fig. 2.7). Honest caveat: real f-I "
                "curves also show adaptation, which this model lacks.",
                "fi_two_curves and fi_sweep show the zero below 187.5 pA, the steep rise and the bend toward 500 Hz."],
               ["Derive the ISI formula T = tau ln(R I/(R I - V_th)).",
                "Compute f(I) with and without t_ref.",
                "Reproduce Fig. 2.8's ISI = tau and ISI = 2 tau by choosing the threshold.",
                "Tell linear-like from saturating f-I growth."],
               ["bionet.lif"],
               [CH2 + ", section 2.3.4, pp. 57-59.", "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, ch. 5."],
               network, record, steps,
               ["T = tau ln(R I/(R I - V_th)); the rheobase is V_th/R (measured from rest).",
                "f = 1/(t_ref + T).",
                "With t_ref the f-I curve saturates at 1/t_ref."],
               [quiz("V_th = (1 - 1/e) R I gives T = ...", ["1/tau", "tau", "e tau"], 1, "ln(e) = 1, so T = tau."),
                quiz("With t_ref = 2 ms the f-I curve approaches...", ["infinity", "500 Hz", "50 Hz"], 1, "1/(2 ms) = 500 Hz.")],
               book={"figures": ["2.7", "2.8"], "pages": [57, 59]},
               layout={"cell_a": [0.0, 0.0], "cell_b": [0.0, 120.0], **{f"f{i}": [220.0, 80.0 * k] for k, i in enumerate(FI_I)},
                       **{f"g{i}": [400.0, 80.0 * k] for k, i in enumerate(FI_I)}})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_08
def t02_08():
    lid = "t02_08_euler_methods"
    norm = dict(tau_m=1000.0, c_m=1000.0, e_r=0.0, v_th=900.0, i_e=1000.0)
    network = net([pop("fe", "book.lif_norm_euler", t_ref=0.0, **norm), pop("ee", "book.lif_norm_exact", t_ref=0.0, **norm),
                   pop("exact", "book.lif_analytic", **norm)], dt=20.0)
    record = {"duration_ms": 20000.0, "probes": [probe("fe"), probe("ee"), probe("exact")]}
    insts = [inst_trace(tr("fe"), tr("ee"), tr("exact"), title="Forward Euler, exponential Euler and exact",
                        overlays=[{"csv": "book/reference/out/fig2_11.csv", "x_col": "t_s", "y_col": "v_exact", "label": "book (t in s, V)", "figure": "2.11"}]),
             {"kind": "difference", "a": {"pop": "fe", "state": "v", "neuron": 0}, "b": {"pop": "exact", "state": "v", "neuron": 0}, "abs": True}]
    steps = [
        narrative("why_numeric", "When there is no formula",
                  "With a steady input we solved the integrate-and-fire equation by hand. With a changing input we usually cannot. "
                  "So we let the computer take small steps in time."),
        narrative("forward_euler", "Follow the slope",
                  "Forward Euler is the simplest method. From where you are, follow the present slope for one small step dt. "
                  "In symbols: V(t + dt) = V(t) + dt x dV/dt. On a curve that bends, the straight step misses a little."),
        narrative("explore_euler", "Step by hand",
                  "Step forward Euler by hand on the charging curve. At each step, predict where the straight line lands. "
                  "Then compare it with the true curve. A bigger step misses by more."),
        narrative("exp_euler", "Use the known shape",
                  "Exponential Euler uses what we know. Over a short step the voltage moves exponentially toward V_inf. "
                  "So V(t + dt) = V_inf + (V(t) - V_inf) x e^(-dt/tau). With a constant input this step is exact."),
        predict_choice("predict_who_early", "Who fires early?",
                       "Three model cells use the book's numbers: tau = 1 s, R x I = 1 V and threshold 0.9 V. Two use a big 20 ms step. "
                       "The exact first spike is at 2.30 s. Forward Euler fires...",
                       ["at the same time", "a little early", "a little late"], 1,
                       "Forward Euler overshoots on a curve that bends down. So it reaches the threshold early.",
                       observe=[q("first_spike_time", "fe", 0, 5000), q("first_spike_time", "ee", 0, 5000), q("first_spike_time", "exact", 0, 5000)],
                       instruments=insts),
        checkpoint("spike_times", "Compare the spikes",
                   [cond(q("first_spike_time", "exact", 0, 5000), approx(2320.0, 0.5)),
                    cond(q("first_spike_time", "ee", 0, 5000), approx(2320.0, 0.5)),
                    cond(q("first_spike_time", "fe", 0, 5000), approx(2280.0, 0.5))],
                   "Exponential Euler and the exact cell should both fire at the end of the step that crosses 2.30 s, and forward Euler two steps earlier.",
                   "The true crossing is at 2.303 s. Both the exact cell and exponential Euler notice it at the end of that step, 2.32 s. "
                   "Forward Euler fires at 2.28 s, two steps early. Between spikes, exponential Euler matches the exact voltage to rounding error.",
                   instruments=insts,
                   extra_conditions=[xdiff(xq("trace_at", "ee", t_ms=1000.0), xq("trace_at", "exact", t_ms=1000.0), approx(0.0, 0.001)),
                                     xdiff(xq("trace_at", "fe", t_ms=1000.0), xq("trace_at", "exact", t_ms=1000.0), approx(3.66, 0.05))]),
        predict_choice("predict_smaller", "Shrink the step",
                       "Now all three cells use a step of 2 ms instead of 20 ms. What happens to forward Euler's error?",
                       ["It stays the same.", "It gets about ten times smaller.", "It gets a hundred times smaller."], 1,
                       "Forward Euler is first-order accurate: its error shrinks in proportion to the step.",
                       observe=[q("first_spike_time", "fe", 0, 5000)], dt_ms=2.0, instruments=insts),
        checkpoint("smaller_step", "Ten times smaller steps",
                   [cond(q("first_spike_time", "exact", 0, 5000), approx(2304.0, 0.5)),
                    cond(q("first_spike_time", "fe", 0, 5000), approx(2302.0, 0.5))],
                   "With 2 ms steps forward Euler should fire within a few ms of the exact cell.",
                   "With ten times smaller steps, forward Euler's voltage error at 1 s drops about tenfold, to 0.37 mV. "
                   "Its spike now lands within one step of the true time.",
                   dt_ms=2.0, instruments=insts,
                   extra_conditions=[xdiff(xq("trace_at", "fe", t_ms=1000.0), xq("trace_at", "exact", t_ms=1000.0), approx(0.368, 0.01))]),
        narrative("real_units_step", "Steps in real neurons",
                  "In real simulations time is in milliseconds, and steps are around 0.02 to 0.1 ms. "
                  "BioNet's standard model cell uses the exponential update, so its voltage below threshold is exact."),
        reflection("when_fe", "Is forward Euler useless?",
                   "Why would anyone still use forward Euler?",
                   "It is simple and works for any equation. With small steps it is accurate enough. It is also the building block of better methods (Chapter 5)."),
    ]
    L = lesson(lid, "Teaching a computer to integrate: two Euler methods",
               "Simulate the book's normalized integrate-and-fire cell three ways: forward Euler, exponential Euler and the exact "
               "formula. Compare spike times at a 20 ms step and see the error shrink at 2 ms.",
               ["A computer simulation is exact.",
                "Computers do arithmetic perfectly, and simulation output looks precise to many digits.",
                "Numerical methods approximate. Forward Euler's error makes the spike come early here (Maida p. 64). Exponential "
                "Euler is exact only because the input is constant within each step. Honest caveat: spike times are also "
                "quantised to the step, which affects even the exact cell.",
                "spike_times shows forward Euler two steps early and exponential Euler on the exact curve; smaller_step shows the error shrinking tenfold."],
               ["State the forward-Euler step V(t + dt) = V + dt dV/dt.",
                "State the exponential-Euler step V = V_inf + (V - V_inf) exp(-dt/tau).",
                "Explain why exponential Euler is exact here and forward Euler is not.",
                "Measure forward Euler's early spike and its first-order error."],
               ["book.lif_norm_euler", "book.lif_norm_exact", "book.lif_analytic"],
               [CH2 + ", sections 2.3.5 and 2.3.6, pp. 59-64.", "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, ch. 5."],
               network, record, steps,
               ["Forward Euler follows the tangent; its error is proportional to dt.",
                "Exponential Euler uses the exponential solution and is exact for a constant input.",
                "What matters most is spike timing."],
               [quiz("Exponential Euler is exact for the integrate-and-fire equation when...", ["dt is tiny", "the input is constant over the step", "never"], 1,
                     "It applies the exact solution for a constant input."),
                quiz("Halving dt in forward Euler roughly...", ["halves the error", "quarters it", "does nothing"], 0, "Forward Euler is first-order accurate.")],
               engine="julia", book={"figures": ["2.9", "2.10", "2.11"], "pages": [59, 64]},
               layout={"fe": [0.0, 0.0], "ee": [0.0, 120.0], "exact": [0.0, 240.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_09
def t02_09():
    lid = "t02_09_units_limits"
    izh = lambda pid, c, d: pop(pid, "bionet.izhikevich", a=0.02, b=0.2, c=c, d=d, c_m=100.0, i_e=1000.0)
    network = net([lif("cell", 1, **lif_d(tau_m=56.0, c_m=8000.0, v_th=20.0, i_e=5000.0)),
                   izh("rs", -65.0, 8.0), izh("ib", -55.0, 4.0), izh("ch", -50.0, 2.0)])
    record = {"duration_ms": 400.0, "probes": [probe("cell"), probe("rs"), probe("ib"), probe("ch")]}
    vis = [("cell", "tau_m"), ("cell", "c_m"), ("cell", "i_e")]
    steps = [
        narrative("units", "Units that fit together",
                  "The book starts with volts, amperes and seconds to keep the maths clean. Real neurons use millivolts, picoamperes and milliseconds. "
                  "BioNet's units fit together: 1 pA into 1 pF changes the voltage by 1 mV per ms. "
                  "And 1 megaohm times 1 nF is 1 ms."),
        predict_num("predict_tau56", "A real time constant",
                    "A neuron has C = 8 nF and R = 7 megaohms. What is tau = R x C, in ms?",
                    56, 2, "ms", "7 megaohms x 8 nF = 56 ms.",
                    observe=[q("v_max", "cell", 0, 56.05)], controls=controls(vis), instruments=[inst_trace(tr("cell"))]),
        predict_num("predict_vinf", "A real steady voltage",
                    "We inject 5 nA, which is 5000 pA. How far above rest does the voltage settle, in mV?",
                    35, 1, "mV",
                    "5000 pA x 7 megaohms = 35 mV. The book's example uses 7 nA: 7 x 7 = 49 mV. The book prints 47 mV, a small slip.",
                    observe=[q("v_max", "cell", 300, 400)], controls=controls(vis), instruments=[inst_trace(tr("cell"))]),
        checkpoint("real_units", "Check both",
                   [cond(q("v_max", "cell", 0, 56.05), approx(-42.876, 0.02)),
                    cond(q("v_max", "cell", 300, 400), approx(-30.03, 0.05))],
                   "After one tau, 56 ms, the cell should be 63 percent of the way up, at -42.88 mV. Later it should settle near -30 mV.",
                   "After 56 ms the voltage has covered 63 percent of 35 mV. After 300 ms it is within 0.1 mV of -30 mV.",
                   controls=controls(vis), instruments=[inst_trace(tr("cell"))]),
        narrative("too_simple", "Limits of the integrate-and-fire neuron",
                  "Real cortical neurons do more than fire regularly. Some fire bursts. Some slow down as they go on. Some 'chatter' in fast groups. "
                  "The integrate-and-fire neuron has one variable and a fixed threshold. It cannot do any of this."),
        predict_choice("predict_patterns", "Three cells, one input",
                       "Three model cells have a second, slow variable. They differ only in their reset values. All get the same input. "
                       "Which fires the most spikes in 300 ms?",
                       ["The regular-spiking cell", "The chattering cell", "They all fire the same"], 1,
                       "The chattering cell fires in fast groups and gets far more spikes in.",
                       observe=[q("spike_count", "rs", 0, 300), q("spike_count", "ib", 0, 300), q("spike_count", "ch", 0, 300)],
                       instruments=[inst_raster("rs", "ib", "ch"), inst_trace(tr("rs"), tr("ib"), tr("ch"))]),
        checkpoint("teaser_patterns", "A preview",
                   [cond(q("spike_count", "rs", 0, 300), approx(8, 0)), cond(q("spike_count", "ib", 0, 300), approx(11, 0)), cond(q("spike_count", "ch", 0, 300), approx(26, 0))],
                   "The chattering cell should fire clearly more spikes than the regular-spiking cell.",
                   "Same input, three behaviours: a steady train, a burst then a train, and fast groups. A second, slow variable makes the difference.",
                   instruments=[inst_raster("rs", "ib", "ch"), inst_trace(tr("rs"), tr("ib"), tr("ch"))],
                   extra_conditions=[xdiff(xq("spike_count", "ch", 0, 300), xq("spike_count", "rs", 0, 300), gt(0))]),
        narrative("cost", "Cheap or realistic?",
                  "Izhikevich estimated the cost of simulating 1 ms of one neuron. Integrate-and-fire needs about 5 operations. "
                  "His simple model needs 13. Hodgkin-Huxley needs about 1200. Good models balance realism and cost."),
        reflection("choose_model", "Choosing a model",
                   "You must simulate a million neurons on a laptop, and you care about bursting. Which model, and why?",
                   "The Izhikevich simple model. It bursts and chatters at a cost close to integrate-and-fire. Hodgkin-Huxley would be about 100 times slower."),
    ]
    L = lesson(lid, "Real units, and what the IF neuron cannot do",
               "Convert the book's volts and seconds into the millivolts, picoamperes and milliseconds of real neurons. Check a "
               "real time constant and steady voltage. Then see firing patterns the integrate-and-fire neuron cannot make.",
               ["The integrate-and-fire neuron can mimic any firing pattern if tuned well.",
                "It has several parameters, and many network models use it for every cell type.",
                "With one variable and a fixed threshold it can only fire regularly; bursts and adaptation need a second, slower "
                "variable (Maida pp. 64-65). Honest caveat: extended versions (adaptive LIF) add such a variable and can adapt.",
                "too_simple and teaser_patterns show three firing patterns from a two-variable model under the same input."],
               ["Convert between SI units and neuron units (pA, pF, mV, ms; pA/pF = mV/ms).",
                "Compute tau and V_inf in real units.",
                "List behaviours the integrate-and-fire neuron cannot produce."],
               ["bionet.lif", "bionet.izhikevich"],
               [CH2 + ", section 2.3.7 and section 2.4 introduction, pp. 64-65.",
                "Izhikevich EM (2003) Simple model of spiking neurons. IEEE Trans Neural Netw 14:1569-1572.",
                "Izhikevich EM (2004) Which model to use for cortical spiking neurons? IEEE Trans Neural Netw 15:1063-1070."],
               network, record, steps,
               ["pA, pF, mV and ms fit together: pA/pF = mV/ms and megaohm x nF = ms.",
                "tau = R C and V_inf - E_rest = R I, in real units too.",
                "Integrate-and-fire cannot burst or adapt; realism costs computation."],
               [quiz("R = 7 megaohms and C = 8 nF give tau = ...", ["5.6 ms", "56 ms", "560 ms"], 1, "7 x 8 = 56 ms."),
                quiz("Which behaviour needs a second variable?", ["Regular firing", "Bursting", "A rheobase"], 1, "Bursting needs a slow variable that builds up and resets.")],
               engine="julia", book={"figures": ["2.12"], "pages": [64, 65]},
               layout={"cell": [0.0, 0.0], "rs": [220.0, 0.0], "ib": [220.0, 120.0], "ch": [220.0, 240.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- Izhikevich 2007 helpers
RS = dict(c_m=100.0, v_rest=-60.0, v_thresh=-40.0, k=0.7, a=0.03, b=-2.0, c=-50.0, d=100.0, v_peak=35.0, i_e=0.0)
IB = dict(c_m=150.0, v_rest=-75.0, v_thresh=-45.0, k=1.2, a=0.01, b=5.0, c=-56.0, d=130.0, v_peak=50.0, i_e=0.0)
CHP = dict(c_m=50.0, v_rest=-60.0, v_thresh=-40.0, k=1.5, a=0.03, b=1.0, c=-40.0, d=150.0, v_peak=25.0, i_e=0.0)


def stim(pid, post, amp, t_on, delay=0.1):
    return proj(pid, "trigger", post, "book.stim_step", amp, delay, t_on=t_on, t_off=1e6)


# ---------------------------------------------------------------- t02_10
def t02_10():
    lid = "t02_10_izhikevich_model"
    comp = "book.izhikevich2007"
    network = net([pop("trigger", "bionet.single_spike", t_spike=1e7), pop("rs", comp, **RS), pop("ib", comp, **IB), pop("ch", comp, **CHP),
                   pop("burster", comp, **dict(IB, c=-75.0))],
                  [stim("stim_rs", "rs", 85.0, 30.0), stim("stim_ib", "ib", 550.0, 30.0), stim("stim_ch", "ch", 600.0, 30.0),
                   stim("stim_burster", "burster", 550.0, 30.0)])
    record = {"duration_ms": 300.0, "probes": [probe(p, "v_pad") for p in ["rs", "ib", "ch", "burster"]]}
    eqs = [{"component": comp, "ode": 0, "caption": "Voltage: a quadratic term, the recovery U and the input."},
           {"component": comp, "ode": 1, "caption": "Recovery: U slowly follows the voltage."},
           {"component": comp, "event": 1, "caption": "At V_peak: V jumps to c and U grows by d."}]

    def ov(name):
        return [{"csv": f"book/reference/out/fig2_12_{name}.csv", "x_col": "t_ms", "y_col": "v", "label": "book Fig. 2.12", "figure": "2.12"}]

    def it(p, name):
        return [inst_trace(tr(p, "v_pad"), title=name, overlays=ov(p)), inst_raster(p)]

    steps = [
        narrative("two_variables", "Two variables",
                  "Izhikevich's model has two variables. V is the voltage. U is a slow 'recovery' that pushes back after spikes, a bit like tiredness. "
                  "Each changes the other: they are coupled.", equations=eqs[:2]),
        narrative("reset_rule", "The reset",
                  "V's equation makes it run away upward once it passes a certain point. When V reaches V_peak, the model resets V to c and adds d to U. "
                  "V_peak is a cut-off for drawing the spike, not a threshold.", equations=eqs[2:]),
        predict_num("predict_rs", "Regular spiking",
                    "The regular-spiking cell gets 85 pA from 30 ms on. How many spikes will it fire in the first 300 ms?",
                    3, 1, "spikes",
                    "Three spikes, about 100 ms apart. The first comes late because the cell starts at rest.",
                    observe=[q("spike_count", "rs", 0, 300)], instruments=it("rs", "Regular spiking (RS), 85 pA")),
        checkpoint("rs", "Regular spiking (RS)",
                   [cond(q("spike_count", "rs", 0, 300), approx(3, 0)), cond(q("spike_count", "rs", 0, 30), le(0))],
                   "The RS cell should fire three spikes, near 94, 194 and 295 ms.",
                   "A slow, steady train: 94, 194 and 295 ms, as in the book's Fig. 2.12. Regular-spiking cells are the most common neurons in neocortex.",
                   instruments=it("rs", "Regular spiking (RS), 85 pA"),
                   extra_conditions=[xcond(xq("spike_time", "rs", 0, 300, index=i), approx(t, 2.0)) for i, t in enumerate([94.2, 194.1, 294.7])]),
        predict_choice("predict_ib", "Intrinsic burster",
                       "The intrinsically bursting cell gets 550 pA. Look at its first spikes. What is special about them?",
                       ["The first two come close together, then the rest are spaced out.", "Nothing, they are evenly spaced.", "There are no spikes."], 0,
                       "It starts with a quick pair, a small burst, and then settles into a slower train.",
                       observe=[q("spike_count", "ib", 0, 300)], instruments=it("ib", "Intrinsic burster (IB), 550 pA")),
        checkpoint("ib", "Intrinsic burster (IB)",
                   [cond(q("spike_count", "ib", 0, 300), approx(5, 1))],
                   "The IB cell should fire about 5 spikes, the first two close together.",
                   "An initial burst, then regular spikes. The large jump d in U after the burst slows the cell down.",
                   instruments=it("ib", "Intrinsic burster (IB), 550 pA"),
                   extra_conditions=[xcond(xq("spike_time", "ib", 0, 300, index=i), approx(t, 2.0)) for i, t in enumerate([48.5, 62.2, 90.3])]),
        checkpoint("ch", "Chattering (CH)",
                   [cond(q("spike_count", "ch", 0, 300), between(26, 30))],
                   "The CH cell should fire 26 to 30 spikes, in groups.",
                   "Fast groups of spikes, about every 33 ms. Chattering cells may help make fast brain rhythms.",
                   instruments=it("ch", "Chattering (CH), 600 pA")),
        challenge("make_burster", "From regular to bursting",
                  "This cell has the burster's parameters except one: it resets deep, to c = -75 mV. It fires an ordinary slowing train. "
                  "Change c and d to make it start with a burst: a first interval under 15 ms, then intervals longer than 25 ms.",
                  [], ["A higher reset c brings V back close to the run-away point, so the next spike comes fast.",
                       "Too high a reset and the cell never slows down. d decides how hard the recovery hits after each spike."],
                  "With c = -56 mV and d = 130 pA, the burster's own values, the cell fires a quick pair and then slows down. "
                  "With c = -50 mV it fires a triplet but keeps firing fast afterwards.",
                  controls=controls([("burster", "a"), ("burster", "b")], [pctl("burster", "c", -80, -40, 1), pctl("burster", "d", 0, 300, 5)]),
                  solution=[pset("burster", "c", -56.0), pset("burster", "d", 130.0)], instruments=it("burster", "Burster with a deep reset, 550 pA"),
                  extra_conditions=[xdiff(xq("spike_time", "burster", 0, 300, index=1), xq("spike_time", "burster", 0, 300, index=0), lt(15)),
                                    xcond(xq("isi_mean", "burster", 100, 300), gt(25))]),
        narrative("no_refractory", "Refractoriness for free",
                  "There is no refractory timer in this model. After a spike, U is high and V is low, so the cell cannot fire again at once. "
                  "The dynamics make the pause by themselves."),
        reflection("parameters_meaning", "What do c and d do?",
                   "In your own words: what do c and d control?",
                   "c is where V restarts after a spike. d is how much the recovery variable jumps, so how 'tired' one spike makes the cell."),
    ]
    L = lesson(lid, "Izhikevich's simple model: three cortical cells",
               "Two coupled equations and a reset rule reproduce three kinds of cortical neuron. Re-create the regular-spiking, "
               "intrinsically bursting and chattering cells of the book's Fig. 2.12, then turn a regular spiker into a burster.",
               ["All cortical neurons fire single spikes at a steady rhythm.",
                "Textbook diagrams and the integrate-and-fire model show tidy regular trains.",
                "Regular-spiking cells adapt, intrinsic bursters start with a burst and chattering cells fire fast groups (Maida "
                "Table 2.1, Fig. 2.12). Honest caveat: the model reproduces firing patterns, not the ion channels that cause them.",
                "rs, ib and ch show three patterns; make_burster turns one into another by changing only c and d."],
               ["Read the two coupled equations and the reset.",
                "Explain the roles of U and of the reset parameters c and d.",
                "Reproduce the three firing types of Table 2.1.",
                "Say why no explicit refractory period is needed."],
               ["bionet.single_spike", "book.izhikevich2007", "book.stim_step"],
               [CH2 + ", section 2.4.1, pp. 65-67.", "Izhikevich EM (2007) Dynamical Systems in Neuroscience. MIT Press, ch. 8."],
               network, record, steps,
               ["V and U are coupled; at V_peak, V resets to c and U jumps by d.",
                "Table 2.1's parameters give regular spiking, bursting and chattering.",
                "Refractoriness emerges from the dynamics."],
               [quiz("The variable U represents...", ["voltage", "recovery", "input"], 1, "U is the slow recovery variable."),
                quiz("V_peak is...", ["the spike threshold", "a cut-off that triggers the reset", "the resting voltage"], 1,
                     "The run-away happens earlier; V_peak only marks where to reset.")],
               engine="julia", book={"figures": ["2.12"], "pages": [65, 67]},
               layout={"trigger": [0.0, 180.0], "rs": [220.0, 0.0], "ib": [220.0, 120.0], "ch": [220.0, 240.0], "burster": [220.0, 360.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_11
TABLE22_JACOBI_FINE = [200.05, 347.85, 495.70, 643.55, 791.40, 939.26]
TABLE22_JACOBI_COARSE = [203.0, 350.0, 499.0, 649.0, 796.0, 943.0]
TABLE22_GS_FINE = [200.04, 347.80, 495.63, 643.46, 791.28, 939.12]
TABLE22_GS_COARSE = [202.0, 344.0, 490.0, 631.0, 775.0, 919.0]


def t02_11():
    lid = "t02_11_izh_program_stepsize"
    network = net([pop("trigger", "bionet.single_spike", t_spike=1e7), pop("rs70", "book.izhikevich2007", **RS),
                   pop("rs70_gs", "book.izhikevich2007_gs", **RS)],
                  [stim("stim_rs70", "rs70", 70.0, 100.0, delay=1.0), stim("stim_rs70_gs", "rs70_gs", 70.0, 100.0, delay=1.0)])
    record = {"duration_ms": 1000.0, "probes": [probe("rs70", "v_pad"), probe("rs70_gs", "v_pad")]}
    insts = [inst_trace(tr("rs70", "v_pad"), tr("rs70_gs", "v_pad"), title="RS cell, 70 pA from 100 ms"), inst_raster("rs70", "rs70_gs")]

    def times(pop_id, vals, tol):
        return [xcond(xq("spike_time", pop_id, 0, 1000, index=i), approx(t, tol)) for i, t in enumerate(vals)]

    steps = [
        narrative("program", "The program in one loop",
                  "The book's program repeats four things every step. Update V with forward Euler. Update U, using the new V. "
                  "Check whether V reached V_peak. If so, reset V and bump U. The short name phi = dt/C keeps the formula tidy."),
        narrative("padding", "Why spikes are 'padded'",
                  "V jumps past V_peak by a different amount each time. To draw spikes of equal height, the program plots V_peak at the spike step. "
                  "It is a drawing trick, not physics. BioNet's v_pad shows exactly this padded voltage."),
        narrative("two_orders", "Two update orders",
                  "Two cells run side by side here. Cell rs70_gs follows the listing: U is updated with the new V. "
                  "Cell rs70 updates V and U together, both from the old values. Both get 70 pA from 100 ms on."),
        predict_choice("predict_dt1", "A huge step",
                       "We simulate 1 second with dt = 0.01 ms, then with dt = 1 ms, a step 100 times bigger. "
                       "For cell rs70, how far will the sixth spike move?",
                       ["About 100 ms", "Less than 5 ms", "The cell stops firing"], 1,
                       "Less than 5 ms. Each reset puts the cell back in nearly the same state, so errors do not pile up from spike to spike.",
                       observe=[q("spike_count", "rs70", 0, 1000)], dt_ms=0.01, instruments=insts),
        checkpoint("fine_step", "Table 2.2, fine step",
                   [cond(q("spike_count", "rs70", 0, 1000), approx(6, 0)), cond(q("spike_count", "rs70_gs", 0, 1000), approx(6, 0))],
                   "With dt = 0.01 ms cell rs70 should match the book's Table 2.2 to within 0.02 ms.",
                   "Cell rs70 fires at 200.05, 347.85, 495.70, 643.55, 791.40 and 939.26 ms: the book's Table 2.2, first column. "
                   "Cell rs70_gs is at most 0.14 ms away. With a small step the update order hardly matters.",
                   dt_ms=0.01, instruments=insts,
                   extra_conditions=times("rs70", TABLE22_JACOBI_FINE, 0.02) + times("rs70_gs", TABLE22_GS_FINE, 0.02)),
        checkpoint("coarse_step", "Table 2.2, coarse step",
                   [cond(q("spike_count", "rs70", 0, 1000), approx(6, 0)), cond(q("spike_count", "rs70_gs", 0, 1000), approx(6, 0))],
                   "With dt = 1 ms cell rs70 should reproduce the second column of Table 2.2: 203, 350, 499, 649, 796 and 943 ms.",
                   "With a step 100 times bigger, cell rs70's spikes move by 3 to 4 ms, exactly as in Table 2.2. "
                   "Cell rs70_gs, which follows the listing, drifts more: its sixth spike comes 20 ms early. "
                   "So the table's numbers come from the simultaneous update, not from the program as printed.",
                   dt_ms=1.0, instruments=insts,
                   extra_conditions=times("rs70", TABLE22_JACOBI_COARSE, 0.5) + times("rs70_gs", TABLE22_GS_COARSE, 0.5)),
        narrative("hybrid", "Hybrid models",
                  "Models like this are hybrids. Between spikes the equations are smooth. At each spike there is a jump. "
                  "A bigger step shifts every neuron's spikes a little. So learning and synchrony are not much harmed."),
        narrative("instability", "Push too hard",
                  "Big steps have a real danger. Give the cell a very strong input, say 5000 pA, with dt = 1 ms. "
                  "One forward Euler step can then overshoot so far that V and U grow without bound. "
                  "The numbers blow up and the run stops. The book warns about this (p. 70). Lesson t03_09 shows a more stable step."),
        reflection("trust", "When to trust big steps",
                   "When is a big step safe, and when not?",
                   "It is safe for spike timing in reset models with moderate input. It is unsafe when inputs are strong or fast, because forward Euler can become unstable."),
    ]
    L = lesson(lid, "Running the chattering program; big steps",
               "Read the book's simulation loop and its plotting trick. Then run the regular-spiking cell with steps of 0.01 ms "
               "and 1 ms, and compare the spike times with the book's Table 2.2.",
               ["A 100 times bigger time step ruins the simulation.",
                "Numerical error grows with the step size, and 1 ms is as long as a whole spike.",
                "For Izhikevich neurons the spike times shift by under 5 ms per second (Maida Table 2.2), because each reset "
                "restarts the error; the real danger of big steps is instability, not drift. Honest caveat: details such as the "
                "update order matter more at big steps (rs70_gs drifts 20 ms), and the upswing of a spike is not resolved at 1 ms.",
                "fine_step and coarse_step measure the 3-4 ms shifts of Table 2.2 and show the update order's effect."],
               ["Read the program loop and its update order.",
                "Explain spike padding.",
                "See that spike times barely change from dt = 0.01 to 1 ms, and why.",
                "Know the risk of instability."],
               ["bionet.single_spike", "book.izhikevich2007", "book.izhikevich2007_gs", "book.stim_step"],
               [CH2 + ", sections 2.4.2 and 2.4.3, pp. 67-70.", "Izhikevich EM (2007) Dynamical Systems in Neuroscience. MIT Press, ch. 8."],
               network, record, steps,
               ["The loop: update V, update U, check, reset.",
                "Padding spikes to V_peak only changes the plot.",
                "Spike times are robust from dt = 0.01 to 1 ms; watch out for instability."],
               [quiz("In Table 2.2 the sixth spike moves by about...", ["40 ms", "4 ms", "0 ms"], 1, "939.3 ms versus 943 ms."),
                quiz("Spike padding changes...", ["the dynamics", "only the plot"], 1, "It replaces one plotted sample by V_peak.")],
               engine="julia", book={"figures": ["2.13", "2.14"], "pages": [67, 70]},
               layout={"trigger": [0.0, 60.0], "rs70": [220.0, 0.0], "rs70_gs": [220.0, 120.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_12
def t02_12():
    lid = "t02_12_poisson_trains"
    network = net([pop("trials", "bionet.poisson", 20, rate=0.025)])
    record = {"duration_ms": 10000.0, "probes": []}
    insts = [inst_raster("trials", title="20 trials of a 25 Hz Poisson train"),
             {"kind": "histogram", "source": "isi", "pop": "trials", "bins": 50, "window": w(0, 10000)}]
    steps = [
        narrative("point_process", "Spikes as points in time",
                  "Every spike looks the same, so a spike train is just a list of times. "
                  "Or, cut time into steps of dt and write a row of 0s and 1s: 1 where a spike happened."),
        narrative("algorithm", "One coin per step",
                  "Each step, draw a random number between 0 and 1. If it is smaller than r x dt, emit a spike. "
                  "At 25 Hz and dt = 1 ms, that is a 2.5 percent chance per step. "
                  "BioNet uses 1 - e^(-r dt), which is almost the same for small steps and never exceeds 1."),
        narrative("explore_coin", "Flip the coins",
                  "Watch the coin flips build a spike train, one time bin at a time. Change the rate and the bin width. "
                  "Count how many bins hold a spike. On average it is r x dt of them."),
        predict_num("predict_cv", "How regular?",
                    "Our 20 trains fire 25 times per second on average. How regular are their intervals? "
                    "Give the coefficient of variation: 0 is a clock, 1 is fully random.",
                    1.0, 0.15, "CV",
                    "About 1. Poisson intervals are exponential: many short gaps and a few long ones.",
                    observe=[q("mean_rate", "trials", 0, 10000), q("isi_cv", "trials", 0, 10000)], instruments=insts),
        checkpoint("poisson_stats", "Rate and irregularity",
                   [cond(q("mean_rate", "trials", 0, 10000), between(23.6, 26.2)), cond(q("isi_cv", "trials", 0, 10000), between(0.94, 1.04))],
                   "The trains should fire about 25 times per second with a CV near 1.",
                   "Every trial has the same average rate, but each train looks different, as in the book's Fig. 2.15.",
                   instruments=insts),
        narrative("in_vivo", "Noisier in life",
                  "Neurons in a dish fire fairly regularly. In an awake brain they are much more irregular. "
                  "Poisson trains are a simple stand-in for that background input."),
        narrative("refractory_poisson", "Add a dead time",
                  "Real neurons cannot fire twice within about 2 ms. The book adds this to the coin rule: after a spike, skip the coin for 2 ms. "
                  "Short intervals disappear, so the trains become a little more regular. "
                  "At 30 Hz with a 2 ms dead time, the CV drops from 1 to about 0.94."),
        narrative("inhomogeneous", "A changing rate",
                  "The rate does not have to be constant. Let r change with time, r(t), and use r(t) x dt as the chance in each step. "
                  "A rate that swings between 5 and 45 Hz makes spikes bunch up at the peaks, like a slow brain rhythm."),
        reflection("why_poisson", "Why model without a mechanism?",
                   "Why might a modeller generate random spikes instead of simulating the neurons that make them?",
                   "Because the source is too complex or unknown. Matching the statistics, the rate and the irregularity, is enough to give a model neuron realistic input."),
    ]
    L = lesson(lid, "Irregular spikes from a Poisson process",
               "Make random spike trains with one coin flip per time step. Measure their rate and irregularity across 20 "
               "trials, and see why such trains stand in for the irregular input of a living brain.",
               ["Random spikes at 25 Hz arrive roughly every 40 ms.",
                "An average of 40 ms between spikes suggests intervals clustered around 40 ms.",
                "Poisson intervals are exponential: many short gaps and a few long ones, with CV near 1; only the mean is 40 ms "
                "(Maida pp. 71-73). Honest caveat: real neurons have refractory periods and bursts, so their CV is not exactly 1.",
                "predict_cv and poisson_stats measure a CV of 1 at 25 Hz."],
               ["Generate Poisson spikes with one random draw per step.",
                "Measure the rate and an ISI CV near 1.",
                "See trial-to-trial variability."],
               ["bionet.poisson"],
               [CH2 + ", sections 2.5, 2.5.1 and 2.5.2, pp. 70-73.", "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, ch. 1."],
               network, record, steps,
               ["A Poisson train: an independent coin per step with p close to r dt.",
                "The ISI CV is about 1.",
                "Each trial differs, but the statistics are the same."],
               [quiz("At 25 Hz and dt = 1 ms the spike chance per step is...", ["25 percent", "2.5 percent", "0.025 percent"], 1, "0.025 per ms x 1 ms = 0.025."),
                quiz("A Poisson train's ISI CV is about...", ["0", "1", "10"], 1, "Exponential intervals have CV = 1.")],
               book={"figures": ["2.15"], "pages": [70, 73]}, layout={"trials": [0.0, 0.0]})
    write(U, lid, L)


# ---------------------------------------------------------------- t02_13
def t02_13():
    lid = "t02_13_linear_ode"
    network, record = nlif({"v_th": 20.0, "i_e": 250.0}, None, 25.0, probes=("cell_a",))
    steps = [
        narrative("simple_form", "One form, many circuits",
                  "Look back at this unit. The RC discharge, the battery circuit and the integrate-and-fire neuron all have the same form: "
                  "dv/dt = a x v + b. Learn to solve it once and you can solve them all."),
        narrative("solution", "The solution",
                  "The solution is v(t) = -b/a + (v0 + b/a) x e^(a t). If a is negative, write tau = -1/a. "
                  "Then v relaxes to -b/a with time constant tau."),
        narrative("explore_linear", "Shape the curve",
                  "Move a, b and the start value v0. The curve always heads for -b/a when a is negative. "
                  "The time constant -1/a sets how fast. Make a positive and the curve runs away."),
        predict_num("predict_ab", "Find the fixed point",
                    "For the model cell, dv/dt = -(v - v_rest)/tau + I/C. What is the fixed point -b/a for v_rest = -65 mV, tau = 20 ms, C = 250 pF and I = 250 pA, in mV?",
                    -45, 0.5, "mV",
                    "a = -1/tau and b = v_rest/tau + I/C. So -b/a = v_rest + I x tau/C = -65 + 20 = -45 mV.",
                    observe=[q("v_max", "cell_a", 0, 20)], controls=controls([("cell_a", "i_e")]), instruments=[inst_trace(tr("cell_a"))]),
        checkpoint("formula_check", "Does the formula match?",
                   [cond(q("v_max", "cell_a", 0, 10.05), approx(-57.131, 0.02)), cond(q("v_max", "cell_a", 0, 20.05), approx(-52.358, 0.02))],
                   "v(t) = -45 - 20 e^(-t/20) predicts -57.13 mV at 10 ms and -52.36 mV at 20 ms.",
                   "The simulation matches the formula to the last digit shown. BioNet's model cell uses exactly this solution for each step.",
                   controls=controls([("cell_a", "i_e")]), instruments=[inst_trace(tr("cell_a"))]),
        narrative("further_reading", "Where to read more",
                  "The book recommends Koch (1999), Dayan and Abbott (2001), Protopapas and colleagues (1998), and Gabbiani and Cox (2010). "
                  "They cover these circuits and methods in more depth."),
        reflection("positive_a", "What if a > 0?",
                   "What would happen if a were positive?",
                   "The exponential would grow. v would run away from -b/a instead of settling. The fixed point would be unstable; Unit 7 returns to this."),
    ]
    L = lesson(lid, "The one equation behind it all",
               "The RC circuit, the battery circuit and the integrate-and-fire neuron share one equation, dv/dt = a v + b. "
               "Solve it once, find its fixed point and time constant, and check the formula against the simulation.",
               ["Each new circuit needs a new solution.",
                "Each circuit in this unit was introduced with its own derivation and its own formula.",
                "Every equation of the form dv/dt = a v + b has the same solution: exponential relaxation to -b/a with time "
                "constant -1/a when a is negative (Maida p. 74). Honest caveat: this holds only while a and b are constant; "
                "with changing input, numerical methods take over.",
                "predict_ab and formula_check compute the model cell's fixed point and curve from the general solution."],
               ["Recognise the linear form behind RC, IF and later gating equations.",
                "Solve it with an initial condition.",
                "Connect tau = -1/a."],
               ["bionet.lif"],
               [CH2 + ", section 2.6 (annotated bibliography) and appendix 2.7.1, pp. 73-74.",
                "Koch C (1999) Biophysics of Computation. Oxford University Press.",
                "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press.",
                "Gabbiani F, Cox SJ (2010) Mathematics for Neuroscientists. Academic Press."],
               network, record, steps,
               ["dv/dt = a v + b gives v = -b/a + (v0 + b/a) exp(a t).",
                "tau = -1/a.",
                "It settles if a < 0 and runs away if a > 0."],
               [quiz("dv/dt = -v/5 + 2 has the fixed point...", ["2", "10", "-10"], 1, "-b/a = -2/(-1/5) = 10."),
                quiz("Its time constant is...", ["2", "5", "10"], 1, "tau = -1/a = 5.")],
               book={"pages": [73, 74]}, layout={"cell_a": [0.0, 0.0]})
    write(U, lid, L)


ALL = [t02_01, t02_02, t02_03, t02_04, t02_05, t02_06, t02_07, t02_08, t02_09, t02_10, t02_11, t02_12, t02_13]
if __name__ == "__main__":
    import sys
    for f in ALL:
        if len(sys.argv) == 1 or f.__name__ in sys.argv[1:]:
            f()
    print("ok")
