#!/usr/bin/env python3
"""Writes components/cable_passive.bn and components/cable_hh.bn (lane L-ch56, NEEDS C1).

Every parameter the engine accepts is declared, because bionet-doc rejects population params a component
does not declare (validate.rs check_param_overrides). Ranges are the engine ranges (engine-julia/src/cable.jl).
Usage: gen_cable_bn.py <repo root>
"""
import sys

def num(x):
    s = repr(float(x))
    if "e" in s:
        s = format(float(x), ".12f").rstrip("0").rstrip(".")
    if s.endswith(".0"):
        s = s[:-2]
    return s

# (name, unit, default, lo, hi, live, doc)
GLOBAL = [
    ("nseg", "1", 1, 1, 32, False, "Number of segments used from the segment table (integer 1 to 32). Segments K above nseg are ignored."),
    ("heat_mode", "1", 0, 0, 1, False, "1 = dimensionless heat equation dV/dt = d2V/dx2, the simplest test problem for cable solvers: segment lengths and the time step are read as plain numbers, membrane and inputs are off."),
    ("scheme", "1", 0, 0, 1, False, "Coupling of gates and voltage: 0 = staggered (gates advance half a step ahead, like the NEURON simulator), 1 = the update order of the course textbook reference program, with its bugs fixed."),
    ("active", "1", 0, 0, 1, True, "0 = passive membrane (leak only), 1 = Hodgkin-Huxley sodium and potassium channels in every compartment."),
    ("theta", "1", 0.5, 0, 1, True, "Time-stepping weight of the theta method: 0 = forward Euler, 0.5 = Crank-Nicolson, 1 = backward Euler."),
    ("rL", "1", 100, 0.1, 1000000, True, "Axial (longitudinal) resistivity in ohm cm, the resistance of the fluid inside the cable; the example dendrite uses 200 ohm cm, the squid-axon examples 100 ohm cm."),
    ("cm", "1", 1, 0.000001, 1000, True, "Specific membrane capacitance in uF per cm2 (squid axon and most neurons: about 1)."),
    ("gL", "1", 0.3, 0, 10000, True, "Leak conductance density in mS per cm2; gL = 1000/rm with rm in ohm cm2 (rm = 2 ohm m2 = 20000 ohm cm2 gives 0.05)."),
    ("gna", "1", 120, 0, 100000, True, "Maximal sodium conductance density in mS per cm2 (used when active = 1)."),
    ("gk", "1", 36, 0, 100000, True, "Maximal potassium conductance density in mS per cm2 (used when active = 1)."),
    ("e_na", "mV", 50, -200, 200, True, "Sodium reversal potential."),
    ("e_k", "mV", -77, -200, 200, True, "Potassium reversal potential."),
    ("e_l", "mV", -54.387, -200, 200, True, "Leak reversal potential. The passive examples measure voltage from rest and use 0."),
    ("e_e", "mV", 0, -200, 200, True, "Reversal potential of conductance input arriving on port g_e."),
    ("e_i", "mV", -80, -200, 200, True, "Reversal potential of conductance input arriving on port g_i."),
    ("v_init", "mV", -65, -1000, 1000, False, "Initial voltage of every compartment (plus the per-segment offsets segK_vi0 and segK_vi1)."),
    ("v_rest", "mV", -65, -200, 200, True, "Resting potential used by the HH rate functions, which are written in V' = V - v_rest."),
    ("phi", "1", 1, 0.001, 1000, True, "Temperature factor multiplying every HH opening and closing rate (Q10 factor; 1 at 6.3 C)."),
    ("spike_thresh", "mV", 0, -200, 200, True, "A compartment emits a spike when its voltage crosses this level upward."),
    ("spike_comp", "1", -1, -1, 4095, True, "Compartment (counted from 0) whose crossings become spikes; -1 = every compartment reports its own."),
    ("input_comp", "1", -1, -1, 4095, True, "Compartment that receives synapse and electrode input from the ports; -1 = every compartment receives its own row."),
]

SEG = [
    ("parent", "1", 0, 0, 32, False, "parent segment (0 = this segment starts a tree)"),
    ("attach", "1", 1, 0, 1, False, "end of the parent it attaches to: 0 = proximal end, 1 = distal end"),
    ("rev", "1", 0, 0, 1, False, "1 = compartment numbers run from the distal (far) end to the proximal (near) end of the segment"),
    ("ncomp", "1", 1, 1, 4096, False, "number of compartments (equal lengths)"),
    ("bc0", "1", 0, 0, 3, False, "boundary condition at the proximal end if it is free: 0 sealed, 1 Dirichlet (V held at vb0), 2 sealed with a ghost point (an extra mirror point), 3 action-potential drive toward vb0"),
    ("bc1", "1", 0, 0, 3, False, "boundary condition at the distal end if it is free: 0 sealed, 1 Dirichlet (V held at vb1), 2 sealed with a ghost point (an extra mirror point), 3 action-potential drive toward vb1"),
    ("len_um", "1", 100, 0.000001, 10000000, True, "length in um (a plain number in heat mode)"),
    ("radius_um", "1", 1, 0.001, 10000, True, "radius in um"),
    ("cm_scale", "1", 1, 0.000001, 10000, True, "multiplier of cm (myelin: about 0.005)"),
    ("gna_scale", "1", 1, 0, 10000, True, "multiplier of gna (node of Ranvier: about 10)"),
    ("gk_scale", "1", 1, 0, 10000, True, "multiplier of gk"),
    ("gl_scale", "1", 1, 0, 10000, True, "multiplier of gL"),
    ("vb0", "mV", 0, -1000, 1000, True, "voltage of the proximal boundary (Dirichlet value or AP drive potential)"),
    ("vb1", "mV", 0, -1000, 1000, True, "voltage of the distal boundary (Dirichlet value or AP drive potential)"),
    ("vi0", "mV", 0, -1000, 1000, False, "initial-voltage offset at the first compartment (added to v_init, linear along the segment)"),
    ("vi1", "mV", 0, -1000, 1000, False, "initial-voltage offset at the last compartment (added to v_init, linear along the segment)"),
    ("iline", "1", 0, -1000000, 1000000, True, "uniform injected current in pA per um of segment length (try 0.1)"),
]

INJ = [
    ("comp", "1", -1, -1, 4095, True, "compartment (counted from 0) of injection site; -1 = off"),
    ("kind", "1", 0, 0, 3, True, "waveform of injection site: 0 constant, 1 alpha peaking at t0 + tau, 2 step from t0, 3 pulse from t0 for tau"),
    ("amp", "pA", 0, -10000000, 10000000, True, "amplitude of injection site"),
    ("t0", "ms", 0, 0, 1000000000, True, "start time of injection site"),
    ("tau", "ms", 1, 0.000001, 1000000000, True, "alpha time-to-peak or pulse length of injection site"),
]

def params(active_default, active_max):
    rows = []
    for (n, u, d, lo, hi, live, doc) in GLOBAL:
        if n == "active":
            d = active_default
            if active_max == 0:
                doc = "Always 0 here (passive membrane). For sodium and potassium channels use the active (Hodgkin-Huxley) cable."
        rows.append((n, u, d, lo, hi, live, doc))
    for K in range(1, 33):
        for (f, u, d, lo, hi, live, doc) in SEG:
            rows.append((f"seg{K}_{f}", u, d, lo, hi, live, f"Segment {K}: {doc}."))
    for J in range(1, 5):
        for (f, u, d, lo, hi, live, doc) in INJ:
            rows.append((f"inj{J}_{f}", u, d, lo, hi, live, f"Injection site {J}: {doc}."))
    out = []
    for (n, u, d, lo, hi, live, doc) in rows:
        lv = " live" if live else ""
        out.append(f'  param {n} : {u} = {num(d)} [{num(lo)} .. {num(hi)}]{lv} "{doc}";')
    return "\n".join(out)

REFS = [
    "Maida AS (2025) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience. Draft, University of Louisiana at Lafayette, chapter 5 (pp. 145-202) and chapter 6 (pp. 203-251).",
    "Rall W (1977) Core conductor theory and cable properties of neurons. In: Handbook of Physiology, The Nervous System I, 39-97.",
    "Hines M (1984) Efficient computation of branched nerve equations. Int J Biomed Comput 15:69-76.",
    "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 6.",
    "Morton KW, Mayers DF (2005) Numerical Solution of Partial Differential Equations, 2nd ed. Cambridge University Press, chapter 2.",
    "Carnevale NT, Hines ML (2006) The NEURON Book. Cambridge University Press.",
    "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544.",
    "Moore JW, Joyner RW, Brill MH, Waxman SD, Najar-Joa M (1978) Simulations of conduction in uniform myelinated fibers. Biophys J 21:147-160.",
]

COMMON_DERIV = ("Each compartment mu is a cylinder of radius a and length L with area S = 2 pi a L. Charge balance: "
    "cm dV_mu/dt = sum over neighbours of g_mu,nu (V_nu - V_mu) - i_m,mu + I_inj,mu/S. The coupling density between unequal "
    "compartments is g_mu,nu = a_mu a_nu^2 / (rL L_mu (a_nu^2 L_mu + a_mu^2 L_nu)); for equal ones it is a/(2 rL L^2), "
    "31.25 mS/cm2 for a = 1 um, L = 40 um, rL = 100 ohm cm. The membrane current is written i_m = sigma1 V - sigma2."
    " With phi = dt/cm and gamma = phi sigma1 the theta method gives A V(n+1) = D V(n) + phi ((1 - theta)(sigma2 + i)(n) + "
    "theta (sigma2 + i)(n+1)), A = I + theta (C + Gamma), D = I - (1 - theta)(C + Gamma). Forward Euler (theta 0) "
    "is stable only while the coefficient of the second difference stays below one half (delta <= 1/2); backward Euler and "
    "Crank-Nicolson are unconditionally stable, and Crank-Nicolson is second-order accurate in time. Compartments are "
    "numbered by Hines (post-order depth-first from the root), so every row has at most one entry right of the diagonal and the "
    "system is solved in O(n) by one elimination pass and one back substitution; a cable without branches is the "
    "tridiagonal Thomas case. Steady state of a long passive cable: V(x) = V(0) exp(-|x|/lambda), lambda = sqrt(a rm/(2 rL)) "
    "and the time constant is tau = rm cm. Units: mV, ms, um, uF/cm2, mS/cm2; currents from synapses and electrodes (pA) are "
    "divided by the compartment area.")

def write(path, name, id_, active_default, active_max, one, paragraph, extra_deriv, grounding, misc, exps, status):
    doc_lines = [f'    one "{one}";', f'    paragraph "{paragraph}";', f'    derivation "{COMMON_DERIV} {extra_deriv}";',
                 f'    grounding "{grounding}";']
    doc_lines += [f'    ref "{r}";' for r in REFS]
    doc_lines += [f'    misconception "{m}";' for m in misc]
    doc_lines += [f'    experiment "{e}";' for e in exps]
    doc_lines.append(f'    status "{status}";')
    text = f"""// {one}
// Engine intrinsic (CONTRACT A3, docs/plans/l-cable.md): the Julia engine runs its native cable solver for {id_}
// and reads only the parameter metadata from this file. Julia only; bionet-ref refuses it; the GPU backend falls back to CPU.
// Population size = number of compartments. Every parameter of the engine is declared because documents may only set
// declared parameters. Generated by the L-ch56 generator (docs/plans/l-ch56.md, appendix A); edit the generator, not this file.
// The dsl warns W0701 for parameters never used in an expression; that is expected for an intrinsic.
component {name} : neuron {{
  id "{id_}"; version "0.1.0"; rung 3; differentiable none;

{params(active_default, active_max)}

  state v : mV = v_init "Membrane potential of each compartment (one neuron of the group = one compartment).";
  state m : 1 = 0 "Sodium activation gate m of each compartment (starts at its steady state for v_init).";
  state h : 1 = 0 "Sodium inactivation gate h of each compartment (starts at its steady state for v_init).";
  state n : 1 = 0 "Potassium activation gate n of each compartment (starts at its steady state for v_init).";

  port in  i_syn  : Current;
  port in  g_e    : Conductance;
  port in  g_i    : Conductance;
  port out spikes : Spikes;

  solver exact_linear; max_dt 100 ms;

  doc {{
{chr(10).join(doc_lines)}
  }}
}}
"""
    with open(path, "w") as f:
        f.write(text)

MISC = [
    "A dendrite is isopotential. Voltage falls off with distance: a steady input decays by a factor e every length constant lambda, about 1 mm for a thin cortical dendrite.",
    "A smaller time step always makes a simulation safer. Forward Euler on a finer grid needs a time step that shrinks with the square of the compartment length; halve the compartments and you need four times as many steps.",
    "Crank-Nicolson and backward Euler give the same answer. Both are stable, but backward Euler is only first-order accurate in time; halving its step halves the error, while Crank-Nicolson quarters it.",
]

def main(root):
    deriv_p = ("Passive membrane: sigma1 = gL, sigma2 = gL e_l. Example dendrite: a = 2 um, rm = 2 ohm m2 (gL = 0.05), "
               "rL = 200 ohm cm, cm = 1 give lambda = 1 mm and tau = 20 ms. Heat mode (heat_mode = 1) solves the abbreviated equation dV/dt = "
               "d2V/dx2 with coupling 2/(L_mu (L_mu + L_nu)) = 1/dx2 on a uniform grid, mesh ratio eta = dt/dx2, forward Euler stable for eta <= 1/2.")
    write(f"{root}/components/cable_passive.bn", "cable_passive", "bionet.cable_passive", 0, 0,
          "A passive cable or tree of cylindrical compartments that spreads and smooths voltage along a dendrite or axon, solved with the theta method and the Hines algorithm.",
          "Dendrites and axons are long thin tubes, so the membrane potential differs from place to place. This component cuts such a structure into compartments, short cylinders that are each assumed to have one voltage, and couples neighbouring compartments through the axial resistance of the cytoplasm. Each compartment leaks through its membrane and stores charge on its membrane capacitance, so an injected current spreads along the cable, decays with distance and is smoothed in time. Up to 32 segments, each with its own length, radius and membrane scaling, can be joined into an unbranched cable, a branched tree or several separate cables in one group; one neuron of the group is one compartment. The time step uses the theta method (forward Euler, Crank-Nicolson or backward Euler), the ends can be sealed, clamped (Dirichlet) or driven, current can be injected at up to four sites or spread uniformly along a segment, and synapses and electrodes attach through the ports. A heat mode solves the dimensionless heat equation, the simplest test problem for cable solvers.",
          deriv_p,
          "Established: passive cable theory (Rall) predicts the attenuation and delay of subthreshold signals in dendrites, and compartmental models with tens to thousands of compartments are the standard tool for single-neuron morphology (NEURON, GENESIS). Abstraction: the membrane is purely passive and uniform within a segment, the extracellular space is an ideal conductor, and the soma has to be approximated by a cylinder of equal area. Engineering: one serial solve per group (single thread, CPU only); the theta method and the Hines elimination build the standard compartment matrices exactly and are verified against dense Gaussian elimination.",
          MISC,
          ["Inject 251 pA in the middle of a 20 mm cable (a = 2 um, rL = 200, gL = 0.05) and check that the steady voltage is 20 mV at the site and 37 percent of that 1 mm away.",
           "Run the triangle heat example with forward Euler at dt = 0.0012 and 0.0013 and watch the zig-zag appear.",
           "Switch an end from Dirichlet to sealed and compare how much voltage stays in the cable."],
          "useful abstraction")
    deriv_h = ("Active membrane: sigma1 = gna m^3 h + gk n^4 + gL, sigma2 = gna m^3 h e_na + gk n^4 e_k + gL e_l, "
               "rates in V' = V - v_rest: alpha_m = (25 - V')/(10 (exp((25 - V')/10) - 1)), beta_m = 4 exp(-V'/18), alpha_h = 0.07 exp(-V'/20), "
               "beta_h = 1/(exp((30 - V')/10) + 1), alpha_n = (10 - V')/(100 (exp((10 - V')/10) - 1)), beta_n = 0.125 exp(-V'/80), all times phi; "
               "gates advance by exponential Euler x <- x_inf + (x - x_inf) exp(-dt/tau_x). The colliding action-potential example axon (4 mm, a = 1 um, "
               "rL = 100, 101 compartments of 40 um, dt = 0.02 ms, Crank-Nicolson, AP drive at both ends) conducts at about 0.47 mm/ms. Myelin: "
               "internodes cm and gL times 0.005 and no channels, nodes of Ranvier 10 times the HH densities.")
    write(f"{root}/components/cable_hh.bn", "cable_hh", "bionet.cable_hh", 1, 1,
          "A cable or tree of Hodgkin-Huxley compartments along which action potentials propagate, collide and jump between nodes of Ranvier.",
          "This is the active version of the cable component: every compartment carries the Hodgkin-Huxley sodium and potassium channels, scaled per segment, on top of the passive cable. A depolarisation that reaches threshold in one compartment opens sodium channels there, the inflowing current spreads axially and pushes the neighbours over threshold, and the action potential travels along the axon at constant speed and shape like a burning fuse. Two action potentials that meet annihilate, because the membrane behind each is refractory. Segments with low capacitance and no channels (myelin) separated by short segments with dense channels (nodes of Ranvier) make the spike jump from node to node, many times faster. Geometry, boundary conditions, injection sites and ports are those of the passive cable; set active = 0 to switch the channels off.",
          deriv_h,
          "Established: Hodgkin and Huxley computed the conduction velocity of the squid axon from their channel model, and saltatory conduction in myelinated fibres is reproduced by compartment models of this kind (Moore et al. 1978). Abstraction: squid-axon channels at 6.3 C, uniform within a segment; the example myelin parameters are modified from Moore et al. and the unmyelinated ends use twice the HH densities so that the spike can re-enter them. Engineering: Crank-Nicolson in V with exponential-Euler gates; scheme 0 staggers gates and voltage by half a step, scheme 1 follows the course textbook reference program.",
          ["An action potential is pushed along the axon by the stimulus. It regenerates itself in every compartment from the local sodium current; the stimulus only starts it.",
           "Two colliding action potentials pass through each other. They annihilate, because the sodium channels behind each wave are inactivated.",
           "Any time step works for an implicit solver. Crank-Nicolson stays stable, but the rising phase of the spike lasts about 0.5 ms, so steps much above 0.1 ms smear it."],
          ["Drive both ends of a 4 mm axon and measure the arrival time at 1 mm (about 2.35 ms) and the speed (about 0.47 mm/ms).",
           "Set theta to 0 (forward Euler) at dt = 0.02 ms and see the run blow up; reduce dt to 0.01 ms and it works.",
           "Build a 189-compartment myelinated axon (internodes with cm and gL times 0.005 and no channels, nodes with 10 times the channel densities) and compare the speed across the myelinated part with the bare ends."],
          "useful abstraction")

if __name__ == "__main__":
    main(sys.argv[1])
