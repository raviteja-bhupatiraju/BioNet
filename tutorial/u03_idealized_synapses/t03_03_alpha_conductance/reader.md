# The synaptic equivalent circuit and the alpha function

## A conductance with a battery {#circuit}

Unit 2 drove the integrate-and-fire neuron with an injected current.
Now a synapse drives it instead.
A synapse adds one branch to the membrane circuit: a [[synaptic conductance]] in series with a battery.

{{figure 3.2}}

The circuit copies what the synapse does, not how it does it.
In the textbook's words:

:::quote page=82 words=15
It simulates the effect of the underlying process, but not the mechanism of the process.
:::

## Postsynaptic current {#psc}

The membrane equation gains one term:

$$ C\dot{V} = -\frac{V - E_{rest}}{R} + G_{syn}(t - t^f)(E_{syn} - V) $$ {eq=3.4}

In words: the voltage changes because of two currents.
The leak term pulls $V$ back to rest, harder the further away it is.
The synaptic term pulls $V$ toward $E_{syn}$, but only while the conductance is open.
Here $C$ is the membrane capacitance, $R$ its resistance and $\dot{V}$ the rate of change of voltage, $dV/dt$.
$t^f$ is the time the spike arrives, so $G_{syn}(t - t^f)$ is the conductance that much time after arrival.

The new term is the postsynaptic current:

$$ I_{syn}(t) = G_{syn}(t)\,(E_{syn} - V) $$ {eq=3.5}

This is Ohm's law for one branch: current equals conductance times the voltage across it.
With $G$ in nS and voltages in mV the current comes out in pA.
Example: $G = 1$ nS, $E_{syn} = 0$ mV and $V = -65$ mV give $I = 1 \times 65 = 65$ pA.

When $E_{syn} - V$ is positive the current pushes the voltage up: an excitatory postsynaptic current, or EPSC.
When it is negative, the current is inhibitory: an IPSC.
Because $V$ appears in the formula, the same conductance pushes less when the voltage is near the battery.
{{try driving_force}}

:::erratum page=85
Page 85 states the sign rule twice, with opposite signs.
The first statement is right: $E_{syn} - V > 0$ gives an EPSC, and $E_{syn} - V < 0$ gives an IPSC.
:::

## The alpha function {#alpha}

Math refresher: $e \approx 2.718$ is a fixed number, like $\pi$.
The curve $e^{-t/\tau}$ is exponential decay.
It starts at 1 and drops to 37 percent ($1/e$) after one $\tau$, then 14 percent after two, 5 percent after three.
The time constant $\tau$ (tau, in ms) sets how fast the decay is.
In code it is what you get from a loop that does `g = g * (1 - dt/tau)` every step.

The conductance rises and falls after each spike.
A popular description is the [[alpha function]]:

$$ G_{syn}(t) = K_{syn}\, t\, e^{-t/\tau_\alpha} $$ {eq=3.1}

Read it as two factors multiplied together.
The factor $t$ grows from zero, so the conductance starts at zero and rises.
The factor $e^{-t/\tau_\alpha}$ shrinks toward zero, so eventually it wins and the curve falls.
$K_{syn}$ only scales the height.
It starts at zero, peaks at $t = \tau_\alpha$, and decays.
It falls to 1 percent of its peak at $7.64\,\tau_\alpha$.
For an AMPA synapse we use $\tau_\alpha = 0.5$ ms.

{{widget w_alpha}}

## Setting the strength {#calibrate}

Experiments report a peak conductance, typically about 1 nS.
Put $t = \tau_\alpha$ into the alpha function and set it equal to that peak:

$$ G_{syn}(\tau_\alpha) = \frac{K_{syn}\,\tau_\alpha}{e} = G_{peak} $$ {eq=3.3}

So $K_{syn} = e\,G_{peak}/\tau_\alpha$.
Worked number: $G_{peak} = 1$ nS and $\tau_\alpha = 2$ ms give $K_{syn} = 2.718 \times 1 / 2 \approx 1.36$ nS per ms.
BioNet's alpha synapse is set by its peak directly: the weight is $G_{peak}$.

{{figure 3.3}}

{{try alpha_peak}}

## Other shapes {#other-shapes}

The decaying exponential jumps to its peak at once and then decays:

$$ G_{syn}(t) = K_{syn}\, e^{-t/\tau_{syn}} $$ {eq=3.7}

It is simpler and cheaper, but less realistic.
The dual exponential lets the rise and decay times differ.
The modeller chooses the trade-off.

:::further
Koch C (1999) Biophysics of Computation.
Roth A, van Rossum MCW (2009) Modeling synapses.
:::

{{try dual_exp}}

:::book pages=81-86
:::
