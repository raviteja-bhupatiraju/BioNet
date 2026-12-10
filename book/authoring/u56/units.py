import json, os, sys
sys.path.insert(0, os.path.dirname(__file__))
from common import TUT, MANIFEST
G = json.load(open(os.path.join(TUT, "glossary.json")))
OWNER = {n.lower(): t["term"] for t in G["terms"] for n in [t["term"]] + t.get("aliases", [])}
NAMES = set(OWNER)

def unit(dir_):
    return next(u for u in MANIFEST["units"] if u["dir"] == dir_)

def T(term, short, lessons, pages, aliases=(), symbol=None, unit=None, see=()):
    d = {"term": term}
    if aliases: d["aliases"] = list(aliases)
    d["short"] = short
    if symbol: d["symbol"] = symbol
    if unit: d["unit"] = unit
    d["lessons"] = lessons; d["pages"] = pages
    if see: d["see"] = list(see)
    return d

U4 = {"summary": "Build the action potential from ion channels. You compute the membrane's batteries with the Nernst equation, read the Hodgkin-Huxley equations as a circuit, simulate them step by step and find that firing starts abruptly.",
      "recap": ["Concentration gradients make batteries: the Nernst potentials.",
                "Sodium feedback makes the upstroke; inactivation and potassium end the spike.",
                "Gates relax toward x∞ with time constant τ_x; m is fast, h and n are slow.",
                "The Hodgkin-Huxley patch is type II: steady firing starts at about 52 Hz."],
      "goals": ["Compute Nernst potentials and explain the resting potential.",
                "Read and simulate the Hodgkin-Huxley equations.",
                "Measure rheobase and the type II onset of firing.",
                "Choose between integrate-and-fire, Izhikevich and Hodgkin-Huxley for a task."]}
U7 = {"summary": "See spiking as the motion of a point in a plane. You classify equilibria with eigenvalues, watch limit cycles appear, and explain how the Hodgkin-Huxley and Izhikevich neurons start to fire.",
      "recap": ["A dynamical system is a point moving by rules in its state space.",
                "Trace and determinant classify equilibria: saddle, node, spiral, centre.",
                "Limit cycles exist only in nonlinear systems.",
                "Hopf onset gives type II firing; saddle-node onset gives type I."],
      "goals": ["Read phase portraits, nullclines and direction fields.",
                "Classify an equilibrium from its Jacobian.",
                "Explain excitability and the Hopf bifurcation in FitzHugh-Nagumo.",
                "Contrast how the Izhikevich and Hodgkin-Huxley neurons start to fire."]}

ADD4 = [T("isopotential compartment", "A patch of membrane small enough that its voltage is the same everywhere inside it.", ["t04_01_patch_model"], [120], ["isopotential"], see=["compartment"]),
        T("conductance model", "A neuron model built from ion channels and batteries, in which the spike emerges from voltage-gated conductances.", ["t04_01_patch_model"], [119]),
        T("diffusion", "Net movement of particles from where they are crowded to where they are rare.", ["t04_02_resting_nernst"], [122]),
        T("drift", "Movement of charged particles driven by an electric field.", ["t04_02_resting_nernst"], [123]),
        T("sodium-potassium pump", "A membrane protein that spends energy to move sodium out and potassium in, keeping the gradients.", ["t04_02_resting_nernst"], [125], ["ion pump"]),
        T("depolarisation", "A change of the membrane potential toward zero (less negative).", ["t04_03_ap_story"], [124], ["depolarization", "depolarise"]),
        T("hyperpolarisation", "A change of the membrane potential away from zero (more negative).", ["t04_03_ap_story"], [124], ["hyperpolarization", "hyperpolarise"]),
        T("after-hyperpolarisation", "The dip below rest after a spike, caused by potassium channels that close slowly.", ["t04_03_ap_story"], [127], ["after-hyperpolarization", "AHP"]),
        T("inactivation", "Closing of a channel by its inactivation gate (h for sodium) while the voltage stays high.", ["t04_03_ap_story", "t04_04_hh_circuit"], [126]),
        T("action potential", "The brief, all-or-none voltage spike of a neuron, about 100 mV tall and 1-2 ms wide.", ["t04_03_ap_story"], [124], ["AP"], see=["spike"]),
        T("specific conductance", "Conductance per unit area of membrane, for example 120 mS/cm² for sodium.", ["t04_04_hh_circuit"], [129], ["specific capacitance"]),
        T("Q10", "The factor by which a rate grows for a 10 °C rise in temperature; about 3 for channel gating.", ["t04_04_hh_circuit"], [132], ["temperature factor"]),
        T("steady state", "The value a gate or voltage would settle at if everything else stayed fixed, such as m∞.", ["t04_05_gating_curves"], [134], ["x∞", "m_inf"]),
        T("staggered update", "Updating gates and voltage half a step apart (leapfrog), which makes a method second-order accurate.", ["t04_06_hh_numerics"], [138], ["leapfrog"]),
        T("type I neuron", "A neuron whose firing starts at an arbitrarily low rate as the input grows.", ["t04_07_fi_type2", "t07_09_izhikevich_hybrid"], [141], ["type I excitability"], see=["type II neuron"])]
LINK4 = [("Nernst equation", ["t04_02_resting_nernst"], [123]), ("reversal potential", ["t04_02_resting_nernst"], [123]),
         ("resting potential", ["t04_01_patch_model", "t04_02_resting_nernst"], [121]), ("Hodgkin-Huxley model", ["t04_01_patch_model", "t04_04_hh_circuit"], [128]),
         ("gating variable", ["t04_04_hh_circuit", "t04_05_gating_curves"], [131]), ("ion channel", ["t04_02_resting_nernst", "t04_04_hh_circuit"], [125]),
         ("voltage clamp", ["t04_05_gating_curves"], [126]), ("exponential Euler", ["t04_06_hh_numerics"], [137]),
         ("rheobase", ["t04_06_hh_numerics", "t04_07_fi_type2"], [140]), ("type II neuron", ["t04_07_fi_type2", "t07_08_fhn_hopf"], [141]),
         ("f-I curve", ["t04_07_fi_type2"], [141]), ("refractory period", ["t04_03_ap_story"], [124]), ("time constant", ["t04_05_gating_curves"], [135])]
ADD7 = [T("state variable", "One of the numbers that together describe a system completely at one moment.", ["t07_01_state_space"], [253], ["state"]),
        T("direction field", "Arrows drawn over the phase plane showing where the state moves next from each point.", ["t07_01_state_space"], [255], ["vector field"]),
        T("trajectory", "The path a state traces through the phase plane as time runs.", ["t07_01_state_space"], [255], ["orbit"]),
        T("autonomous system", "A dynamical system whose rules do not depend explicitly on time.", ["t07_01_state_space"], [254]),
        T("centre", "An equilibrium surrounded by nested closed orbits; neutrally stable.", ["t07_02_linear_oscillator", "t07_06_linear_systems"], [257], ["center"]),
        T("fixed point", "A state where all rates of change are zero; the system stays there if placed exactly on it.", ["t07_02_linear_oscillator"], [257], see=["equilibrium"]),
        T("relaxation oscillation", "An oscillation with slow drifts and fast jumps, like the van der Pol cycle for large c.", ["t07_03_van_der_pol"], [258]),
        T("excitability", "The ability to switch from rest to firing in response to input.", ["t07_04_fhn_excitability"], [260], ["neuronal excitability"]),
        T("chaos", "Bounded, deterministic motion that is so sensitive to the start that its details cannot be predicted.", ["t07_05_other_systems"], [263], ["chaotic"]),
        T("Lotka-Volterra equations", "Two equations for predators and prey whose populations cycle with a lag.", ["t07_05_other_systems"], [262], ["predator-prey equations"]),
        T("trace", "The sum of the diagonal entries of a matrix; for 2 × 2 systems it is written τ.", ["t07_06_linear_systems"], [266], symbol="\\tau"),
        T("determinant", "For a 2 × 2 matrix, ad - bc: the area of the unit square's image; written Δ.", ["t07_06_linear_systems"], [279], symbol="\\Delta"),
        T("saddle", "An equilibrium with one attracting and one repelling direction; always unstable.", ["t07_06_linear_systems"], [269], ["saddle point"]),
        T("node", "An equilibrium that trajectories enter (stable) or leave (unstable) without circling.", ["t07_06_linear_systems", "t07_07_nullclines_vdp"], [269]),
        T("spiral", "An equilibrium that trajectories circle into (stable) or out of (unstable).", ["t07_06_linear_systems", "t07_08_fhn_hopf"], [268], ["focus"]),
        T("Hartman-Grobman theorem", "Near an equilibrium whose eigenvalues all have non-zero real parts, the linearised system has the same type.", ["t07_07_nullclines_vdp"], [272]),
        T("Hopf bifurcation", "A bifurcation in which an equilibrium's complex eigenvalues cross into instability and a cycle appears.", ["t07_08_fhn_hopf"], [276], ["subcritical Hopf bifurcation"]),
        T("Poincaré-Bendixson theorem", "In the plane, a region without equilibria that traps all trajectories contains a limit cycle.", ["t07_08_fhn_hopf"], [276]),
        T("saddle-node bifurcation", "A bifurcation in which two equilibria, one stable and one saddle, merge and disappear.", ["t07_09_izhikevich_hybrid"], [277]),
        T("hybrid system", "A model that combines smooth dynamics with discrete jumps, such as a reset at a spike.", ["t07_09_izhikevich_hybrid"], [277])]
LINK7 = [("phase plane", ["t07_01_state_space"], [255]), ("limit cycle", ["t07_03_van_der_pol"], [259]), ("van der Pol oscillator", ["t07_03_van_der_pol", "t07_07_nullclines_vdp"], [258]),
         ("FitzHugh-Nagumo model", ["t07_04_fhn_excitability", "t07_08_fhn_hopf"], [260]), ("bifurcation", ["t07_04_fhn_excitability", "t07_08_fhn_hopf"], [261]),
         ("equilibrium", ["t07_04_fhn_excitability"], [261]), ("eigenvalue", ["t07_06_linear_systems"], [266]), ("nullcline", ["t07_07_nullclines_vdp"], [270]),
         ("Jacobian", ["t07_07_nullclines_vdp", "t07_08_fhn_hopf"], [272]), ("stability", ["t07_06_linear_systems"], [268]),
         ("Izhikevich model", ["t07_09_izhikevich_hybrid"], [277]), ("differential equation", ["t07_01_state_space"], [254])]

R0J = "All components exist in components/ (L-ch4, L-stim, L-ch7, L-ch2 merged); every graded step passes on the Julia engine."
MAN4 = [{"id": i, "tier": "R0j", "needs": [], "tier_note": n} for i, n in [
    ("t04_02_resting_nernst", "book.nernst (L-ch4) merged"), ("t04_03_ap_story", "book.stim_step (L-stim) merged"),
    ("t04_05_gating_curves", "W-rates and W-flow widgets need L-tutorial-ui (display only)"),
    ("t04_06_hh_numerics", "book.hh_book and book.stim_step merged; overlays need L-instruments (display only)")]]
MAN7 = [{"id": i, "tier": "R0j", "needs": [], "tier_note": n} for i, n in [
    ("t07_01_state_space", "phase plane: L-instruments (display)"), ("t07_02_linear_oscillator", "phase plane: L-instruments (display)"),
    ("t07_03_van_der_pol", "phase plane: L-instruments (display)"), ("t07_04_fhn_excitability", "phase plane: L-instruments (display)"),
    ("t07_05_other_systems", "phase plane: L-instruments (display)"), ("t07_06_linear_systems", "W-trace-det and W-matrix2 widgets need L-tutorial-ui (display only)"),
    ("t07_07_nullclines_vdp", "nullclines and fixed-point readout: L-instruments (display)"), ("t07_08_fhn_hopf", "no protocol needed (ramp is a component parameter); bifurcation panel: L-instruments"),
    ("t07_09_izhikevich_hybrid", "phase plane with reset lines: follow-up instruments lane (display)")]]

def write(dir_, extra, add, links, man, notes):
    u = unit(dir_)
    uj = {"schema": 1, "unit": u["unit"], "title": u["title"], "chapter_title": u["chapter_title"], "pages": u["pages"],
          "summary": extra["summary"], "lessons": [l["id"] for l in u["lessons"]], "recap": extra["recap"], "goals": extra["goals"]}
    json.dump(uj, open(os.path.join(TUT, dir_, "unit.json"), "w"), indent=2, ensure_ascii=False)
    keep = []
    links = list(links)
    for t in add:
        hit = [n for n in [t["term"]] + t.get("aliases", []) if n.lower() in NAMES]
        if t["term"].lower() in NAMES:
            print("  existing, linked instead:", t["term"], "->", OWNER[t["term"].lower()])
            links.append((OWNER[t["term"].lower()], t["lessons"], t["pages"]))
            continue
        if hit:
            print("  dropping clashing aliases", hit, "of", t["term"])
            t["aliases"] = [a for a in t.get("aliases", []) if a.lower() not in NAMES]
            if not t["aliases"]: t.pop("aliases")
        keep.append(t)
    add = keep
    merged = {}
    for term, l, p in links:
        e = merged.setdefault(term, (set(), set())); e[0].update(l); e[1].update(p)
    links = [(t, sorted(a), sorted(b)) for t, (a, b) in merged.items()]
    for t in add: assert len(t["short"].split()) <= 25, t["term"]
    for term, _, _ in links: assert term.lower() in NAMES, term
    cr = {"schema": 1, "unit": dir_, "glossary_add": add,
          "glossary_link": [{"term": t, "lessons": l, "pages": p} for t, l, p in links],
          "manifest": man, "notes": notes}
    json.dump(cr, open(os.path.join(TUT, dir_, "core_requests.json"), "w"), indent=2, ensure_ascii=False)
    print(dir_, "terms", len(add), "links", len(links), "manifest", len(man))

NOTE = ("Manifest: " + R0J + " meta.json keeps the current manifest tier/needs so that manifest_consistent passes; after this request is merged, "
        "the u47 lane (or the core lane, same merge) sets meta.json tier/needs to the new values. Coverage rows need no change: meta.json maps steps to plan labels.")
write("u04_conductance_models", U4, ADD4, LINK4, MAN4, NOTE + " Errata boxes added beyond plan §12.1: p. 126 'deactivated' for inactivated; p. 138 alpha_n limit 1.0 should be 0.1 (Fig 4.8 line 9); p. 141 '60 Hz' from 6 spikes in 100 ms is about 52 Hz.")
write("u07_dynamical_systems", U7, ADD7, LINK7, MAN7, NOTE + " Errata boxes added beyond plan §12.1: p. 261 negative I drives firing although I is called an inward current; p. 269 'only one eigenvalue' should be 'only one eigenvector' and 'If != 0' should be 'If tau != 0'; p. 271-272 the van der Pol flow signs are swapped and the cycle runs clockwise (verified by simulation in t07_07 direction).")
