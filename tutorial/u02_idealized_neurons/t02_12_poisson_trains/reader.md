# Irregular spikes from a Poisson process

## Spikes as points in time {#point-process}

All spikes of a neuron look alike.
So a spike train can be written as a plain list of spike times.
Or cut time into small bins of width $\Delta t$ and write 1 for a bin with a spike and 0 otherwise.
Mathematicians call such a list of event times a point process.

## One coin per bin {#coin}

The [[Poisson process]] is the simplest random point process.
Each bin is independent of the others: what happened in earlier bins never changes the odds.
The chance of a spike in a bin is the rate times the bin width, $r \Delta t$, if the bin is short.
The recipe draws one random number per bin and emits a spike if it is below $r \Delta t$.
At 25 Hz with 1 ms bins, that is a 2.5 percent chance per bin.
The units must match: 25 spikes per second is 0.025 per ms, times 1 ms is 0.025.
In code it is one comparison per bin: `spike = random() < r * dt`.

:::note
BioNet uses the chance $1 - e^{-r \Delta t}$.
It is almost the same as $r \Delta t$ for short bins and never exceeds 1 for long ones.
:::

{{widget w_coin}}

## How irregular? {#cv}

Poisson intervals are not spread evenly around their mean.
Short intervals are common and long ones are rare.
The coefficient of variation, CV, measures this: the spread of the intervals divided by their mean.
The spread here is the standard deviation, the typical distance of an interval from the mean.
For example, intervals of 30, 40 and 50 ms have mean 40 ms and spread about 8 ms, so CV is about 0.2.
A clock has CV = 0.
A Poisson train has CV = 1.

The interspike intervals are often shortened to ISIs.
The lesson makes 20 trains at 25 Hz, one per 'trial', for 10 s each.
A trial is one repeat of the same experiment.
They fire at 25 Hz on average with a CV near 1.
Every trial looks different, yet all share the same statistics.

{{figure 2.15}}

{{try poisson_stats}}

## Noisier in life {#in-vivo}

Neurons kept alive in a dish often fire fairly regularly.
In an awake animal they fire much more irregularly.
Poisson trains are a simple stand-in for this background input.
They need no model of the neurons that produce it.

## Add a dead time {#dead-time}

A real neuron cannot fire twice within about a millisecond or two.
So the recipe gets one more step: after each spike, skip the coin for a dead time (Fig. 2.15: 30 Hz, 2 ms).
The shortest intervals disappear, so the trains become slightly more regular.
With a 2 ms dead time at 30 Hz the CV drops to about 0.94.

{{try refractory_poisson}}

## A changing rate {#changing-rate}

The rate can also change with time, $r(t)$.
Then the chance in each bin is $r(t) \Delta t$.
This works well as long as the rate changes slowly compared with the bin width.
Such a train is called an inhomogeneous Poisson process.

In the lesson the rate swings between 5 and 45 Hz twice a second.
A rate plot of 100 trains follows the swing.

{{try inhomogeneous}}

:::book pages=70-73
:::
