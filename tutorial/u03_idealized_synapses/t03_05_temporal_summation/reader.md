# Temporal summation of spike trains

## When responses overlap {#summation}

A synaptic conductance lasts several milliseconds.
A fast presynaptic cell can fire again before the last response is over.
The responses then add up: this is [[temporal summation]].

{{figure 3.3}}

Write the total conductance as a sum over recent arrival times $t_i^f$:

$$ G^{tot}_{syn}(t) = \sum_{i=1}^{N_{rec}} G_{syn}(t - t_i^f) $$ {eq=3.11}

The $\sum$ sign just means add up.
Each recent spike $i$ contributes one bump, started at its own arrival time.
In code: set g to 0, then for each stored arrival time do g += G(t - t_i).

The current follows from the total:

$$ I_{syn}(t) = G^{tot}_{syn}(t)\,(E_{syn} - V(t)) $$ {eq=3.12}

{{try pair_sum}}

## How far back to look {#n-rec}

Old spikes stop mattering.
An alpha response falls to 1 percent of its peak after $7.64\,\tau_\alpha$.
An exponential response needs about $5\,\tau_{syn}$.
So we only remember the $N_{rec}$ spikes inside that window.

{{widget w_nrec}}

## A random train {#train}

Here a random train of 30 spikes per second drives the synapse.
Random here means a [[Poisson process]]: a spike is equally likely at any moment.

Close spikes pile up into tall peaks.
Isolated spikes leave single bumps.
On average the conductance equals the rate times the area of one response.
The area is the conductance added up over time, in nS ms.
Why does this work? Each spike adds the same area, and the rate says how many spikes come per ms.
Example: 10 spikes per second is 0.01 per ms, and $0.01 \times 4$ nS ms gives 0.04 nS.
For an alpha response the area is $K\,\tau_\alpha^2$.
For an exponential one it is $K\,\tau_{syn}$.

{{figure 3.4}}

{{try train_sum}}

## Four assumptions {#assumptions}

Adding responses linearly assumes four things.
First, the conductance is proportional to the number of open AMPA channels.
Second, the number of open channels is proportional to the transmitter present.
Third, every spike releases the same amount of transmitter.
Fourth, there are always free channels left to open.
The third fails when vesicles run out or release is random (lesson 3.16).
The fourth may fail when learning changes the number of channels.

:::book pages=86-88
:::
