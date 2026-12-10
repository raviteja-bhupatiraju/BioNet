# A cortical cell listening to three synapses

## The experiment {#experiment}

Now everything so far comes together.
The cell is Izhikevich's regular-spiking neuron, the most common cell type of the cortex.
It receives three alpha synapses and an injected current.

{{figure 3.6}}

The injected current is 115 pA steady plus 30 pA swinging at 25 Hz, that is, 25 cycles per second.
It stands for the summed background of many other inputs.
The steady part keeps the cell close to threshold.
The 25 Hz swing mimics a rhythm at the low end of the gamma band, the brain rhythms of roughly 25 to 100 Hz.

Each synapse has $K_{syn} = 2$ nS/ms, $\tau_\alpha = 2$ ms and a battery at 0 mV.
Each is driven by its own random train at 30 spikes per second.
The simulation uses forward Euler at a 1 ms step.

{{figure 3.7}}

{{try baseline}}

## Small inputs move spikes {#shift}

Compare the cell with and without the three synapses in the [[raster plot]]: one row per cell, one tick per spike.
The synaptic currents are small.
But the cell sits near threshold, so a small push changes the moment it crosses.
Spikes shift, and extra ones appear.

{{try synapses_shift}}

:::note
The input trains have a 2 ms dead time after each spike.
This lesson uses plain random trains; the difference is small at 30 spikes per second.
At 115 pA the cell fires at its own rate of about 18 per second, so it does not lock to the 25 Hz wave.
:::

## What is missing {#limits}

This example has two limits.
The synapses never change, so nothing is learned.
And the inputs are random, so there would be nothing to learn.
Lesson 3.10 starts on learning driven by patterned input.

:::book pages=92-94
:::
