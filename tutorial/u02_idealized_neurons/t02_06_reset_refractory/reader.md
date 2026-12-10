# Reset and the refractory period

## Fire, reset, repeat {#reset}

After each spike the voltage resets and starts climbing again.
The formula measures time from the last spike, $t_f$.

$$ V(t) = E_{rest} + R I_{inj}\,(1 - e^{-(t - t_f)/\tau}) $$ {eq=2.27}

It is the charging curve of the last lessons, with the clock restarted at each spike.
With a steady input, every climb is the same.
So the cell fires like a clock.

How long does a climb take? Ask when the charging curve hits the threshold.
Take an easier case first: 500 pA, so the cell heads for -65 + 40 = -25 mV.
The gap to -25 mV starts at 40 mV and is 25 mV when the voltage reaches -50 mV.
The gap shrinks by the factor e^(-t/tau), so e^(-t/tau) = 25/40.
The natural log, ln, undoes e: t = tau ln(40/25) = 20 x 0.470 = 9.4 ms.
The rule is: t = tau ln(gap at the start / gap at threshold).

Your calculator's ln key does the last step.
In the lesson you use the same rule for a bigger current, 1000 pA, which drives the cell toward +15 mV.
BioNet checks the threshold at the end of each 0.1 ms step, so a spike is logged at the end of the step that crosses it.

## Watch the clamp {#clamp}

After a spike, a real neuron cannot fire again for a moment.
The standard approach models this [[refractory period]] by setting the membrane resistance to zero for a while.
That holds the voltage at its reset value.

BioNet's model cell works the same way.
For 2 ms after each spike, the voltage sits flat at -70 mV, even under 1000 pA.

{{try clamp}}

## The rest adds up {#rate}

The time between two spikes is the [[interspike interval]].
Every interval is the climb time plus the refractory period.
At 1000 pA the climb takes 5.4 ms.
That is longer than the first climb because it starts from the -70 mV reset, not from -65 mV rest: 20 ln(85/65) = 5.4 ms.
With a 2 ms rest the interval is 7.4 ms, so the cell fires at 135 Hz.
With no rest it would fire at 185 Hz.
With a 5 ms rest it fires at about 96 Hz.

{{try tref_sweep}}

## Two ways to be refractory {#two-ways}

There is a second method.
Instead of clamping the voltage, keep integrating the input but ignore the threshold for a while.
That is closer to biology.
In a real cell, input still charges the membrane during the refractory period.
What is blocked is the sodium channels that make the spike.

The two methods give different voltage traces.
Their rates differ most when the input is strong, because the blocked-threshold cell keeps climbing during its rest.

{{widget w_refractory}}

:::book pages=56-56
:::
