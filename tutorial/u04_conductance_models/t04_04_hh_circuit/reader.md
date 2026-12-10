# The Hodgkin-Huxley circuit and its gates

## Five branches in parallel {#circuit}
Draw a patch of squid membrane as a circuit with five parallel branches:
- a **capacitor**, the lipid membrane itself;
- the **injected current**, our input;
- a **sodium** branch: a variable conductance in series with the sodium battery E_Na;
- a **potassium** branch: a variable conductance with the battery E_K;
- a **leak** branch: a small, constant conductance with its battery E_leak, for everything else.

{{widget w_circuit}}

{{widget w_hh_circuit}}

Kirchhoff's current law says the currents into a point must add up to zero: charge cannot pile up in a wire. Applied to this circuit, it gives one equation:

$$ C_m \dot V = I_{inj} - \left[ G_{Na}(V - E_{Na}) + G_K(V - E_K) + G_{leak}(V - E_{leak}) \right] $$ {eq=4.6}

Read it like this: the capacitor charges at a rate set by the input minus the three ion currents. Each ion current is a conductance times a driving force $(V - E)$, the distance from that ion's battery. The current is zero when V sits exactly on the battery, and it grows the further V is from it.

**Math refresher: the dot means a rate.** $\dot V$ (also written $dV/dt$) is how fast V changes, in mV per ms. Positive means rising, negative means falling, zero means V is steady for that instant. A simulator uses it like a loop: `v += dt * dvdt` each step. Worked number: with $C_m = 100$ pF and a net current of 100 pA, $\dot V = 100/100 = 1$ mV/ms.

Compare the integrate-and-fire circuit of Unit 2: it had one resistor and a switch that made the spike. Here there is no switch. The variable resistors do the work.

## Per square centimetre {#per-area}
The classic constants are given per unit area: c_m = 1 µF/cm², g_Na = 120, g_K = 36 and g_leak = 0.3 mS/cm² (millisiemens), E_Na = 50, E_K = −77 and E_leak = −54.387 mV. Per-area quantities are called **specific** and get lower-case letters. To model a real piece of membrane, multiply by its area. BioNet's patch is 0.01 mm² = 10⁻⁴ cm², so every specific value is multiplied by 10⁻⁴:

- 1 µF/cm² becomes 100 pF.
- 120 mS/cm² becomes 12000 nS.
- 1 µA/cm² becomes 100 pA.

{{widget w_units}}

## Gates that open and close {#gates}
The conductance of a branch is its maximum times the fraction of channels that are open. Hodgkin and Huxley imagined each channel as a set of independent **gating particles**. A sodium channel needs three activation particles (m) and one inactivation particle (h) to be open at once. Independent chances multiply, so the probability is m·m·m·h = m³h. A potassium channel needs four n particles: n⁴.

Each particle flips between closed and open with first-order kinetics: the flow out of each state is proportional to how much is in it.

$$ \dot m = \alpha_m(V')(1 - m) - \beta_m(V')\,m $$ {eq=4.13a}

In words: closed gates (fraction $1 - m$) open at rate $\alpha_m$, and open gates (fraction $m$) close at rate $\beta_m$. The rates are per ms. When the two flows balance, m stops changing. V′ = V − V_r is the voltage measured from rest. The rate functions α and β were fitted to measurements. h and n follow the same law with their own rates.

{{widget w_gate}}

## Experiments {#experiments}
Remove the sodium channels and push hard: no spike at all, just a modest rise. Halve the potassium conductance: spikes come faster and peak higher. Double it: the patch falls silent at the same input.

## Fitted, not seen {#fitted}
:::quote page=133 words=14
The rate functions are best interpreted as a phenomenological model of hypothetical gating particles.
:::
Nobody had seen a channel protein in 1952. Today we know channels are built from protein subunits, but these do not map one-to-one onto m, h and n. The model still works remarkably well, and the m^a h^b form is used for hundreds of other channels.

## Speeding up the gates {#q10}
The rates were fitted at 6.3 °C. Many reactions speed up about three times per 10 °C, a Q10 of 3. To simulate at 18.5 °C, multiply every α and β by φ = 3^((18.5 − 6.3)/10) ≈ 3.82.

:::book pages=128-133
Read along: Maida, *Brain Simulation*, §4.3.4, pp. 128–133, Table 4.2 and Figure 4.5.
:::
