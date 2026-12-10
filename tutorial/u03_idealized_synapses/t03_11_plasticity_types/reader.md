# Short-term, long-term and homeostatic plasticity

## Three kinds of change {#three-kinds}

Synapses change, but in different ways.
The changes can be sorted by how long they last and by what causes them.
There are three main kinds: short-term, long-term and homeostatic [[plasticity]].

{{widget w_timescales}}

## Short-term plasticity {#short-term}

A quick burst of spikes can change a synapse for a few hundred milliseconds.
Some synapses then answer more strongly: short-term facilitation.
Others answer more weakly: short-term depression, often because ready vesicles run out.
The change fades within about a second.
So it is not thought to store lasting memories.

{{widget w_stp}}

The simulator has such a synapse: **Synapse that tires or warms up (short-term)**, the model of Tsodyks and Markram.
This model comes from their papers.
Each spike releases a fraction of the ready vesicles, and the stock refills slowly.
A second variable makes the release fraction grow from spike to spike.
Which effect wins depends on a few numbers.
The usual measure is the paired-pulse ratio: the second response divided by the first.
Above 1 means facilitation; below 1 means depression.
{{try paired_pulse}}

Now change those numbers yourself.
{{try turn_around}}

## Long-term plasticity {#long-term}

[[Long-term potentiation]] and [[long-term depression]] last from hours to months.
Lesson 3.10 describes how they were found.
They are the best candidates for storing what we learn.
How memories survive even longer is still unclear.

## A brake for local rules {#brake}

Short-term and long-term changes use only information available at the synapse.
No synapse knows how the whole circuit is doing.
A purely local rule can therefore run away: stronger synapses cause more firing, which strengthens them further.
Homeostatic plasticity is the brake.
It turns all synapses of one neuron up or down together, over minutes to hours.
It keeps firing rates in a healthy range.
The next run reuses the teacher-student network of lesson 1.7.
Its learning synapses follow the spike-timing rule of lesson 3.12.
{{try bounds_as_brake}}

The simulation uses a cruder brake: a hard upper bound on every weight.
The bound decides how far learning goes.
{{try lower_ceiling}}

:::further
Morrison A, Diesmann M, Gerstner W (2008) Phenomenological models of synaptic plasticity based on spike timing.
Abbott LF, Nelson SB (2000) Synaptic plasticity: taming the beast.
Tsodyks M, Pawelzik K, Markram H (1998) Neural networks with dynamic synapses.
:::

:::book pages=99
:::
