import json, os
from lib import TUT

U1 = "u01_brain_as_computer"
U2 = "u02_idealized_neurons"


def put(unit, lesson, wid, obj):
    d = os.path.join(TUT, unit, lesson, "widgets")
    os.makedirs(d, exist_ok=True)
    obj = {"schema": 1, **obj, "id": wid}
    order = ["schema", "kind", "id", "title", "caption"]
    obj = {k: obj[k] for k in order if k in obj} | {k: v for k, v in obj.items() if k not in order}
    with open(os.path.join(d, wid + ".json"), "w", newline="\n") as f:
        json.dump(obj, f, indent=2, ensure_ascii=False)
        f.write("\n")


def slider(name, label, unit, lo, hi, step, value, **kw):
    d = {"name": name, "label": label, "unit": unit, "min": lo, "max": hi, "step": step, "value": value}
    d.update(kw)
    return d


def out(name, label, unit, expr, digits=2):
    return {"name": name, "label": label, "unit": unit, "expr": expr, "digits": digits}


NEURON_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 260" width="640" height="260">
  <title>A neuron: dendrites, soma, trigger zone and axon (original BioNet drawing)</title>
  <g id="dendrites" stroke="#2b6cb0" stroke-width="5" fill="none" stroke-linecap="round">
    <path d="M150 130 L90 70 L60 40"/>
    <path d="M90 70 L70 85"/>
    <path d="M150 130 L80 130 L40 120"/>
    <path d="M80 130 L55 150"/>
    <path d="M150 130 L95 195 L70 225"/>
    <path d="M95 195 L60 190"/>
  </g>
  <circle id="soma" cx="170" cy="130" r="32" fill="#f6ad55" stroke="#c05621" stroke-width="3"/>
  <path id="trigger_zone" d="M200 120 L230 126 L230 134 L200 140 Z" fill="#e53e3e"/>
  <g id="axon" stroke="#2f855a" stroke-width="6" fill="none" stroke-linecap="round">
    <path d="M230 130 L520 130"/>
    <path d="M520 130 L580 90"/>
    <path d="M520 130 L590 130"/>
    <path d="M520 130 L580 170"/>
  </g>
  <g id="terminals" fill="#2f855a">
    <circle cx="583" cy="88" r="7"/>
    <circle cx="594" cy="130" r="7"/>
    <circle cx="583" cy="172" r="7"/>
  </g>
  <g font-family="sans-serif" font-size="15" fill="#1a202c">
    <text x="20" y="25">dendrites</text>
    <text x="140" y="190">soma</text>
    <text x="190" y="105">trigger zone</text>
    <text x="330" y="118">axon</text>
    <text x="540" y="215">axon terminals</text>
  </g>
</svg>
"""


def main():
    # ---------------- unit 1
    put(U1, "t01_01_computing_element", "w_neuron", {
        "kind": "diagram", "title": "Parts of a neuron",
        "caption": "Hover over a part to see its name and job. Input arrives on the dendrites. The answer leaves along the axon.",
        "svg": "assets/neuron.svg",
        "credit": "Original drawing for BioNet, after the idea of Maida Fig. 1.4a (p. 17).",
        "hotspots": [
            {"svg_id": "dendrites", "label": "Dendrites", "glossary": "dendrite", "text": "Branches that collect input from other cells."},
            {"svg_id": "soma", "label": "Soma", "glossary": "soma", "text": "The cell body. It adds up the input."},
            {"svg_id": "trigger_zone", "label": "Trigger zone", "text": "Where the axon leaves the soma. A spike starts here."},
            {"svg_id": "axon", "label": "Axon", "glossary": "axon", "text": "Carries the spike to other cells, a full copy into every branch."},
            {"svg_id": "terminals", "label": "Axon terminals", "glossary": "synapse", "text": "Endings that form synapses on other cells."}]})
    d = os.path.join(TUT, U1, "t01_01_computing_element", "assets")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "neuron.svg"), "w", newline="\n") as f:
        f.write(NEURON_SVG)
    put(U1, "t01_01_computing_element", "w_scale", {
        "kind": "explorer", "title": "Powers of ten in a brain",
        "caption": "Pick a structure and compare its size with a cell body. Sizes span more than eight powers of ten.",
        "vars": [slider("k", "Structure: 1 membrane, 2 synaptic cleft, 3 cell body, 4 long axon", "", 1, 4, 1, 3)],
        "consts": [{"name": "membrane_nm", "value": 7, "unit": "nm"}, {"name": "cleft_nm", "value": 20, "unit": "nm"},
                   {"name": "soma_nm", "value": 15000, "unit": "nm"}, {"name": "axon_nm", "value": 1e9, "unit": "nm"}],
        "outputs": [out("size_nm", "Size", "nm", "k < 1.5 ? membrane_nm : (k < 2.5 ? cleft_nm : (k < 3.5 ? soma_nm : axon_nm))", 0),
                    out("vs_soma", "Times a cell body", "", "size_nm/soma_nm", 4),
                    out("decades", "Powers of ten above 1 nm", "", "ln(size_nm)/ln(10)", 1)]})
    put(U1, "t01_05_columns_maps", "w_receptive_field", {
        "kind": "explorer", "title": "An on-centre receptive field",
        "caption": "A spot of light grows from the middle of the field. The centre excites, the surround inhibits. The response is the difference.",
        "vars": [slider("r", "Spot radius", "deg", 0, 3, 0.05, 0.5),
                 slider("sc", "Centre size", "deg", 0.2, 1.5, 0.05, 0.5),
                 slider("ss", "Surround size", "deg", 0.5, 3, 0.05, 1.5)],
        "consts": [{"name": "kc", "value": 1.0, "label": "centre strength"}, {"name": "ks", "value": 1.0, "label": "surround strength"}],
        "outputs": [out("resp", "Response (arbitrary units)", "", "kc*(1 - exp(-r*r/(sc*sc))) - ks*(1 - exp(-r*r/(ss*ss)))", 3)],
        "plot": {"type": "line", "x": {"var": "r", "from": 0, "to": 3, "n": 121},
                 "series": [{"label": "response", "expr": "kc*(1 - exp(-r*r/(sc*sc))) - ks*(1 - exp(-r*r/(ss*ss)))"}],
                 "x_label": "spot radius (deg)", "y_label": "response"},
        "questions": [{"id": "best_spot", "prompt": "With the default sizes, roughly which spot radius gives the biggest response?",
                       "answer": {"options": ["A tiny spot", "A spot about the size of the centre", "A spot much bigger than the surround"], "correct": 1},
                       "explanation": "The response peaks near the centre size. Larger spots also light the inhibitory surround."}]})
    put(U1, "t01_07_learning_memory", "w_outer_product", {
        "kind": "stepper", "title": "A Hebbian outer-product memory",
        "caption": "Each stored pair adds the product of its two patterns to the weights. A noisy cue still recalls the right partner.",
        "algorithm": "outer_product_memory",
        "data": {"patterns": [[1, -1, 1, -1, 1, -1, 1, -1], [1, 1, -1, -1, 1, 1, -1, -1], [1, 1, 1, 1, -1, -1, -1, -1], [-1, 1, 1, -1, -1, 1, 1, -1]]},
        "predictions": [{"at_step": 2, "prompt": "After storing both pairs, does a cue with one wrong bit still recall the right partner?",
                         "answer": {"options": ["Yes", "No"], "correct": 0},
                         "explanation": "The stored patterns are orthogonal, so one wrong bit only weakens the recall a little."}]})
    # ---------------- unit 2
    put(U2, "t02_01_charge_ohm", "w_ohm", {
        "kind": "explorer", "title": "Ohm's law, in series and in parallel",
        "caption": "Set a current and two resistances. See the voltage for one resistor, for both in series, and for both in parallel.",
        "vars": [slider("I", "Current", "pA", 0, 500, 10, 100, glossary="current"),
                 slider("R1", "Resistance 1", "MOhm", 10, 500, 10, 80, glossary="resistance"),
                 slider("R2", "Resistance 2", "MOhm", 10, 500, 10, 80)],
        "outputs": [out("V1", "Voltage across R1 alone", "mV", "I*R1/1000"),
                    out("Vs", "Both in series", "mV", "I*(R1 + R2)/1000"),
                    out("Rp", "Parallel resistance", "MOhm", "1/(1/R1 + 1/R2)", 1),
                    out("Vp", "Both in parallel", "mV", "I*Rp/1000"),
                    out("G1", "Conductance of R1", "nS", "1000/R1", 1)],
        "questions": [{"id": "parallel_half", "prompt": "Two equal 80 megaohm resistors in parallel: what is the total resistance?",
                       "answer": {"value": 40, "tol": 0.5, "unit": "MOhm"}, "explanation": "Conductances add: 12.5 + 12.5 = 25 nS, which is 40 megaohms."}]})
    put(U2, "t02_02_membrane_capacitor", "w_capacitor", {
        "kind": "explorer", "title": "How fast a capacitor charges",
        "caption": "The slope of the voltage is the current divided by the capacitance. A bigger membrane area means a bigger capacitance.",
        "vars": [slider("I", "Current", "pA", 0, 1000, 10, 250, glossary="current"),
                 slider("area", "Membrane area", "1000 um^2", 1, 50, 1, 25)],
        "consts": [{"name": "cm", "value": 10, "unit": "pF per 1000 um^2", "label": "specific capacitance (1 uF/cm^2)"}],
        "outputs": [out("C", "Capacitance", "pF", "cm*area", 0),
                    out("slope", "Slope dV/dt", "mV/ms", "I/C", 3),
                    out("rise2", "Rise in 2 ms (no leak)", "mV", "2*I/C", 3)],
        "plot": {"type": "line", "x": {"var": "tms", "from": 0, "to": 10, "n": 51},
                 "series": [{"label": "voltage change", "unit": "mV", "expr": "tms*I/C"}], "x_label": "time (ms)", "y_label": "voltage change (mV)"}})
    put(U2, "t02_03_rc_discharge", "w_rc_decay", {
        "kind": "explorer", "title": "An RC discharge",
        "caption": "Change R and C. The time constant is their product. After one time constant, 37 percent of the start voltage is left.",
        "vars": [slider("R", "Resistance", "MOhm", 0.3, 5, 0.1, 1.2), slider("C", "Capacitance", "nF", 0.5, 10, 0.5, 3),
                 slider("V0", "Start voltage", "mV", -20, 20, 1, 10)],
        "outputs": [out("tau", "Time constant", "ms", "R*C"), out("V_tau", "Voltage after one tau", "mV", "V0*exp(-1)"),
                    out("V_5tau", "Voltage after five tau", "mV", "V0*exp(-5)", 3)],
        "plot": {"type": "line", "x": {"var": "tms", "from": 0, "to": 20, "n": 201},
                 "series": [{"label": "V(t)", "unit": "mV", "expr": "V0*exp(-tms/(R*C))"}], "x_label": "time (ms)", "y_label": "voltage (mV)"}})
    clamp = "t_ref + tau*ln((v_inf - v_reset)/(v_inf - v_th))"
    vref = "v_inf + (v_reset - v_inf)*exp(-t_ref/tau)"
    block = f"({vref}) >= v_th ? t_ref : t_ref + tau*ln((v_inf - ({vref}))/(v_inf - v_th))"
    put(U2, "t02_06_reset_refractory", "w_refractory", {
        "kind": "explorer", "title": "Two ways to be refractory",
        "caption": "Clamp the voltage during the rest, or let it climb and only block the threshold. Compare the rates.",
        "vars": [slider("I", "Current", "pA", 200, 5000, 10, 1000, glossary="current"),
                 slider("t_ref", "Refractory period", "ms", 0.5, 10, 0.5, 2, glossary="refractory period")],
        "consts": [{"name": "tau", "value": 20, "unit": "ms"}, {"name": "R", "value": 0.08, "unit": "mV/pA"},
                   {"name": "v_rest", "value": -65, "unit": "mV"}, {"name": "v_reset", "value": -70, "unit": "mV"}, {"name": "v_th", "value": -50, "unit": "mV"}],
        "outputs": [out("v_inf", "Target voltage", "mV", "v_rest + R*I", 1),
                    out("rate_clamp", "Rate, voltage clamped", "Hz", f"1000/({clamp})", 1),
                    out("rate_block", "Rate, threshold blocked", "Hz", f"1000/({block})", 1)],
        "plot": {"type": "line", "x": {"var": "I", "from": 200, "to": 5000, "n": 97},
                 "series": [{"label": "clamped", "unit": "Hz", "expr": f"1000/({clamp})"},
                            {"label": "threshold blocked", "unit": "Hz", "expr": f"1000/({block})", "style": "dashed"}],
                 "x_label": "current (pA)", "y_label": "rate (Hz)"}})
    put(U2, "t02_07_isi_fi", "w_isi", {
        "kind": "explorer", "title": "The interspike interval formula",
        "caption": "T = tau ln(RI/(RI - V_th)), with the threshold measured from rest. Set the threshold to 63 percent of RI and T equals tau.",
        "vars": [slider("tau", "Time constant", "ms", 5, 50, 1, 20, glossary="time constant"),
                 slider("RI", "Steady rise R x I", "mV", 1, 60, 0.5, 20),
                 slider("vth", "Threshold above rest", "mV", 1, 30, 0.01, 12.64)],
        "outputs": [out("T", "Interval T", "ms", "RI > vth ? tau*ln(RI/(RI - vth)) : 0"),
                    out("f", "Rate", "Hz", "RI > vth ? 1000/(tau*ln(RI/(RI - vth))) : 0", 1)]})
    put(U2, "t02_08_euler_methods", "w_euler_geometry", {
        "kind": "stepper", "title": "Forward Euler, one step at a time",
        "caption": "The curve is the charging voltage y = 1 - e^(-t). Each step follows the slope at the start of the step.",
        "algorithm": "euler_geometry", "data": {"rhs": "1 - y", "y0": 0, "t0": 0, "dt": 0.5, "n": 6},
        "predictions": [{"at_step": 1, "prompt": "After the first step, is the Euler point above or below the true curve?",
                         "answer": {"options": ["Above", "Below"], "correct": 0},
                         "explanation": "The slope is steepest at the start, and the curve bends down. The straight step overshoots."}]})
    put(U2, "t02_09_units_limits", "w_units", {
        "kind": "explorer", "title": "Units that fit together",
        "caption": "Megaohms times nanofarads give milliseconds. Picoamperes times megaohms give microvolts, so divide by 1000 for millivolts.",
        "vars": [slider("R", "Resistance", "MOhm", 1, 500, 1, 7, glossary="resistance"), slider("C", "Capacitance", "nF", 0.05, 20, 0.05, 8, glossary="capacitance"),
                 slider("I", "Current", "pA", 0, 10000, 50, 5000, glossary="current")],
        "outputs": [out("tau", "Time constant R x C", "ms", "R*C", 1), out("dV", "Steady rise R x I", "mV", "R*I/1000", 2),
                    out("slope", "Initial slope I/C", "mV/ms", "I/(1000*C)", 3)],
        "questions": [{"id": "book_example", "prompt": "The book's example uses 7 nA through 7 megaohms. What steady rise does that give?",
                       "answer": {"value": 49, "tol": 0.5, "unit": "mV"}, "explanation": "7000 pA x 7 megaohms = 49 mV. The book prints 47 mV, a slip."}]})
    put(U2, "t02_11_izh_program_stepsize", "w_step_through", {
        "kind": "stepper", "title": "Run the chattering program by hand",
        "caption": "Each step updates V with forward Euler, then U with the new V, then checks for a spike. Watch the numbers change.",
        "algorithm": "izh_step_through",
        "data": {"params": {"a": 0.03, "b": 1.0, "c": -40.0, "d": 150.0, "k": 1.5, "v_r": -60.0, "v_t": -40.0, "c_m": 50.0, "v_peak": 25.0},
                 "v0": -60.0, "u0": 0.0, "i_inj": 600.0, "dt": 0.1, "n": 5},
        "predictions": [{"at_step": 1, "prompt": "The cell starts at rest with 600 pA. About how much does V rise in the first 0.1 ms step?",
                         "answer": {"value": 1.2, "tol": 0.1, "unit": "mV"}, "explanation": "At rest the quadratic term and U are zero, so dV = dt x I/C = 0.1 x 600/50 = 1.2 mV."}]})
    put(U2, "t02_12_poisson_trains", "w_coin", {
        "kind": "stepper", "title": "One coin per time bin",
        "caption": "Each bin gets a random number. A number below r x dt makes a spike. Spikes come at random, but their average rate is r.",
        "algorithm": "coin_poisson", "data": {"rate_hz": 25, "dt_ms": 1, "n_bins": 200, "seed": 1},
        "predictions": [{"at_step": 0, "prompt": "In 200 bins of 1 ms at 25 Hz, how many spikes do you expect?",
                         "answer": {"value": 5, "tol": 1, "unit": "spikes"}, "explanation": "200 x 0.025 = 5 on average; any single run may differ."}]})
    put(U2, "t02_13_linear_ode", "w_linear_ode", {
        "kind": "explorer", "title": "The linear equation dv/dt = a v + b",
        "caption": "With a negative a the curve settles at -b/a with time constant -1/a. With a positive a it runs away.",
        "vars": [slider("a", "a", "1/ms", -0.5, 0.1, 0.01, -0.05), slider("b", "b", "mV/ms", -5, 5, 0.05, -2.25), slider("v0", "Start value v0", "mV", -80, 0, 1, -65)],
        "outputs": [out("vfix", "Fixed point -b/a", "mV", "-b/a"), out("tau", "Time constant -1/a", "ms", "-1/a")],
        "plot": {"type": "line", "x": {"var": "tms", "from": 0, "to": 100, "n": 201},
                 "series": [{"label": "v(t)", "unit": "mV", "expr": "-b/a + (v0 + b/a)*exp(a*tms)"}], "x_label": "time (ms)", "y_label": "v (mV)"},
        "questions": [{"id": "lif_fixed", "prompt": "The model cell has a = -0.05 per ms and b = -2.25 mV per ms. Where does it settle?",
                       "answer": {"value": -45, "tol": 0.5, "unit": "mV"}, "explanation": "-b/a = -(-2.25)/(-0.05) = -45 mV."}]})


if __name__ == "__main__":
    main()
    print("ok")
