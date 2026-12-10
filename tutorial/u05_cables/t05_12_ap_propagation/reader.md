# The action potential travels

## Add the channels {#active-cable}

Put the [[Hodgkin-Huxley model]] currents into every compartment of the cable.
Each point gets its own [[gating variable]]s $m$, $h$ and $n$.
The membrane current splits into a part proportional to $V$ and a rest:

$$ i_m = \sigma_1 V - \sigma_2, \quad \sigma_1 = \bar{g}_{Na} m^3 h + \bar{g}_K n^4 + g_L $$ {eq=5.101}

$\sigma_1$ is the total conductance of the patch, as in lesson 4.5; $\sigma_2$ collects the battery terms.
The equation is now nonlinear: the conductances depend on $V$ itself, so superposition no longer holds.
The trick is to freeze the gates during one voltage step.
Then the voltage step is linear again, and the tridiagonal solve still works.
$\sigma_1$ and $\sigma_2$ change every step, so the matrices must be rebuilt every step.
BioNet updates the gates half a step out of phase with the voltage, as in lesson 4.6.

{{figure 5.15}}

:::optional title=Skip_the_maths
Forward Euler, backward Euler and Crank-Nicolson all extend to the active cable.
The algorithm needs seven changes to the passive one: rates, gates, $\sigma$ vectors, and fresh matrices each step.
Each change takes only a few lines of code.
:::

## A sanity check {#decouple}

Set the coupling to zero and the cable falls apart into separate patches.
Each one behaves like Unit 4's single compartment.
This makes a good test of any active-cable code.

{{try decouple}}

## Head-on collision {#collision}

On the 4 mm axon the spike travels at 0.47 mm per ms with a constant shape.
Its peak is about 38 mV everywhere, and behind it the voltage undershoots to about -76 mV.

Two spikes started at both ends meet in the middle and annihilate.
Behind each spike the sodium channels are inactivated, so the membrane is refractory (unable to fire again for a few ms, as in lesson 4.3).
When the spikes meet, each one faces only refractory membrane, so neither can continue.

{{figure 5.16}}

{{figure 5.17}}

{{try annihilation}}

:::erratum page=186
The book reads the speed as about 1 mm per 2.5 ms. That is the arrival time at 1 mm, start-up included.
Between 0.5 and 1.5 mm the spike moves at 0.47 mm per ms.
:::

:::erratum page=195
The book starts its spikes by changing the end rows of its matrices.
This course kicks the end compartments with short current pulses instead; the speed is the same.
The text also says $\delta$ needs a factor 1000 for the units to cancel. With the code's units the factor is 10.
:::

## Robust to the step {#robust}

The spike's upstroke takes about 0.5 ms.
A step of 0.1 ms still resolves it: the speed changes by 2%.

A thicker axon conducts faster, roughly with the square root of the radius.
That result comes from standard cable theory.

{{try thicker_faster}}

:::book pages=179-186
:::
