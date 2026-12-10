# Errata found by re-creating the book

[Back to the companion overview](README.md)

Re-creating the models, listings and numbers of the book in a simulator is a strict proofreading exercise. Where the simulation (or a re-derivation) and the printed text disagree, the lesson's reader shows an *erratum* box next to the passage, so a student is never left wondering whether the software or the book is wrong. There are **37** such boxes in 29 lessons, listed here by book page. 16 of the slips also became *Spot the slip* minigames in the game layer.

They are offered in the spirit of a reader's errata list for the May 2025 draft: most are typos, unit slips or swapped signs; a few (the lowest sustained HH rate on p. 141, the FitzHugh-Nagumo Jacobian on p. 275) change a number the text derives.

| Page | Lesson | What the simulation shows |
|---|---|---|
| 51 | [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md) | The book gives the cat motor neuron's capacitance as 3 x 10^-19 F. The exponent should be -9: C = 3 x 10^-9 F, which is 3 nF. Only that value gives τ = R C = 1.2 megaohms x 3 nF = 3.6 ms, as the book states. |
| 57 | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md) | The caption of Fig. 2.7 gives t_ref = 0.2 s for both dashed curves. For the 'realistic' curve (b), with τ = 10 ms, rates of hundreds of spikes per second need a refractory period near 0.2 ms. A 0.2 s rest would cap the rate at 5 Hz. |
| 64 | [02.09 Real units, and what the IF neuron cannot do](../../tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md) | The book's example injects 7 nA into 7 megaohms and gives a steady voltage of 47 mV. Ohm's law gives 7 x 7 = 49 mV. |
| 85 | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md) | Page 85 states the sign rule twice, with opposite signs. The first statement is right: E_syn - V > 0 gives an EPSC, and E_syn - V < 0 gives an IPSC. |
| 89 | [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md) | The text says the direct method's memory requirement came from formula 3.17. It is the direct sum, formula 3.11. |
| 95 | [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md) | The printed equation 3.24 omits the factor Δ t. With Δ t = 1 ms the numbers are the same, but the factor is needed for any other step. |
| 101 | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md) | The text says that "there are not inhibitory synapses". Inhibitory synapses do exist. The point is that a synapse cannot change from excitatory to inhibitory. |
| 104 | [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md) | In eq. 3.30 the LTP trace is driven by postsynaptic spike times t_j^f, but the text says presynaptic. The LTP trace must jump at presynaptic spikes and be read at postsynaptic spikes; the LTD trace the other way round. Eq. 3.37 also adds the trace to K directly. To match the multiplicative rule, the change must be K times the trace, with a minus sign for LTD. |
| 114 | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md) | With N = 10 and s = 0.2 the chance of no release is 0.8^10 = 0.107; the book rounds it to 0.1. Pages 113 and 116 also call the distribution "binary" and "Bernoulli"; it is the binomial distribution. |
| 123 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) | Footnote 7 says a valence of ±1 corresponds to 6.2 × 10⁻¹⁹ coulombs. The charge of one ion with valence ±1 is 1.6 × 10⁻¹⁹ C (6.2 × 10¹⁸ such charges make one coulomb). |
| 124 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) | The sentence before eq 4.4 says the potassium potential is "−80 millivolts", but the book's own calculation in eq 4.4 gives −75.9 mV. BioNet's `book.nernst` (with the book's constants) gives −76.0 mV. Trust the calculation. |
| 126 | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md) | The book calls the inactivated state of the sodium channel "deactivated". The usual word is **inactivated**: deactivation means the activation gate (m) closing again. |
| 138 | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) | In Figure 4.8, line 9 sets α_n to 1.0 at V′ = 10 mV. The limit of eq 4.14c there is 0.1 (line 7 is right for α_m). The MATLAB listing of Figure 4.11 has no special case at all, and BioNet's `book.hh_book` uses 0.1. |
| 141 | [04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md) | The book counts "about 6 spikes over 100 milliseconds" and concludes a lowest rate of 60 Hz. Six spikes in 100 ms include the first spike at 2.6 ms; the intervals are 19 ms, so the steady rate is about 52 Hz. The book's own reference program gives the same six spikes. |
| 157 | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md) | The units of the input current for Fig 5.4 are muddled in the book. The figure's values come from 10^-10 A per mm of cable, which is 0.1 pA per um. |
| 164 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md) | The text gives the grid spacing as 0.5. It is 0.05: 21 points spread over a rod of length 1. |
| 177 | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) | The caption of Fig 5.13 says the cable reaches steady state after 100 sec. It means 100 ms. |
| 186 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) | The book reads the speed as about 1 mm per 2.5 ms. That is the arrival time at 1 mm, start-up included. Between 0.5 and 1.5 mm the spike moves at 0.47 mm per ms. |
| 188 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md) | In the Python listing of Fig 5.18, `A[20, 20]` is set to `-2*eta*theta`. It should be 1, as in the MATLAB version, so that the right end stays clamped. |
| 190 | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) | The appendix text mixes up some units. g_m is 0.05 mS per cm2; the text writes 10^1 S per m2. The compartment area is 2 π a Δ x = 314 um2; the text writes 0.314 x 10^-3 um2. |
| 195 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) | The book starts its spikes by changing the end rows of its matrices. This course kicks the end compartments with short current pulses instead; the speed is the same. The text also says δ needs a factor 1000 for the units to cancel. With the code's units the factor is 10. |
| 213 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | Equation 6.24 writes g_μ,μ+1 where the membrane conductance g_m is meant. |
| 214 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | The book calls this quantity a "resistance density". It is a conductance density, in mS per cm2. |
| 218 | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) | Equation 6.42 uses γ^n where the new time level γ^n+1 belongs. |
| 221 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md) | The text counts "80 nodes compartments". It means the 80 bare compartments, 40 at each end. |
| 223 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md) | The text points to Table 4.2 for these values. Table 6.2 is meant; Table 4.2 holds the base Hodgkin-Huxley values that Table 6.2 scales. |
| 226 | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md) | The caption of Fig 6.11 calls compartment 1 the root. The text and the matrix use compartment 6. Either choice is valid after renumbering. |
| 235 | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md) | The back substitution in Fig 6.17 uses x_i+1. For a tree it must use x_p[i], the parent's value. x_i+1 is only right for a chain. |
| 239 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | The cable of the Fig 6.19 listing has 241 compartments of 25 um: 6.025 mm, not the 5 mm the text suggests. |
| 242 | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md) | In Fig 6.22 one diagonal entry of D lacks its leading "1 -". |
| 244 | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md) | The caption of Fig 6.23 says sealed-end, but the listing sets up the Dirichlet A matrix. One of its lines also lacks a minus sign. |
| 249 | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md) | Equations 6.74 (page 243) and 6.89 give the injected current opposite signs. In this course a positive injected current always depolarises. |
| 261 | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md) | The book calls I an inward current, but with these signs it is a **negative** I that drives the model to fire (I = −0.4 oscillates, I = 0 rests). Read I as the input with its sign flipped, or as −(inward current). |
| 269 | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md) | In the "star" case the book writes "If there is only one eigenvalue, then the node is said to be degenerate". It means only one **eigenvector**: a repeated eigenvalue with two independent eigenvectors gives a star, with one eigenvector a degenerate node. In the next case, "If ≠ 0" should read "If τ ≠ 0". |
| 271 | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md) | The book says ẋ₁ is negative above the cubic nullcline and ẋ₂ is negative left of the vertical one, and concludes that the trajectory turns counter-clockwise. Both signs are swapped: with eq 7.11, ẋ₁ = 3(x₁ − x₁³/3 + x₂) grows with x₂, so it is positive above the cubic, and ẋ₂ = −x₁/3 is positive for x₁ < 0. The flow, and the limit cycle, run clockwise. The conclusion that trajectories stay bounded is unaffected. |
| 275 | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md) | In eqs 7.53 and 7.58 the lower-right entry of the Jacobian is printed as −(1/3)(0.08). The derivative of −(x₁ + 0.8x₂ − 0.7)/3 with respect to x₂ is −0.8/3 ≈ −0.267, not −0.027. So at I = 0 the book's τ ≈ −1.34, Δ ≈ 1.04 should be τ ≈ −1.58, Δ ≈ 1.35. At I = −0.4 its τ ≈ 0.51, Δ ≈ 0.99 should be τ ≈ 0.268, Δ ≈ 0.857. The equilibria and their types (stable spiral, unstable spiral) do not change. Also, eq 7.52 is printed as "x³ + 0.25x − 0.875"; the cubic term is (1/3)x³. |
| 276 | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md) | The paragraph on the Poincaré-Bendixson theorem says "the case I = 0.4". It means I = −0.4, the case with the unstable equilibrium (Fig 7.7b uses I = −0.4). |

## Spot-the-slip minigames

| Minigame | Book pages |
|---|---|
| A tiny capacitor | 51 |
| A very long rest | 57 |
| Check the product | 64 |
| Which way does the current flow? | 85 |
| A missing factor | 95 |
| Do inhibitory synapses exist? | 101 |
| The charge of one ion | 123 |
| Two values for one battery | 124 |
| Seconds or milliseconds? | 157, 177, 189, 195 |
| Grid spacing | 164 |
| How fast is the spike? | 185, 194 |
| The clamped end | 188 |
| Resistance or conductance? | 210, 214, 244 |
| Back-substitution on a tree | 234 |
| A stable spiral, twice | 275, 276 |
| Plus or minus? | 276 |

*Generated from the `:::erratum` boxes of tutorial/u*/*/reader.md and game/minigames/mg_slip_*.json.*
