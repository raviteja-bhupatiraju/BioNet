# Neural networks as directed graphs

## Dots and arrows {#graphs}

Unit 3 turns from single neurons to the links between them.
Those links are synapses.
A neuron that sends a signal across a synapse is called presynaptic.
The neuron that receives it is postsynaptic.

Draw every neuron as a dot and every chemical [[synapse]] as an arrow.
The arrow points from sender to receiver, because a chemical synapse passes signals one way only.
Mathematicians call this picture a directed graph.

Three patterns appear in any such graph.
Many arrows into one dot is convergence, or fan-in.
Many arrows out of one dot is divergence, or fan-out.
Arrows that lead back to where they started are recurrence, or feedback.
In the [[neocortex]] both fan-in and fan-out can reach about 10,000.

{{figure 1.16}}

{{widget w_graph}}

When the hub fires, its axon copies the spike into every branch.
Each receiver gets the full signal.
{{try divergence}}

## One synapse is weak {#weak-synapses}

Most models assume that a single excitatory synapse has little effect.
The textbook puts it plainly:

:::quote page=77 words=15
it takes simultaneous activity from many excitatory synapses working in concert to fire a neuron
:::

In BioNet one 1 nS synapse lifts a resting cell by about 0.8 mV.
The threshold is 15 mV away.
Fifteen inputs together give only 11 mV, because each open synapse pulls toward its own battery near 0 mV.
That battery is the synapse's [[reversal potential]].
The pull weakens as the voltage rises.
Thirty inputs are enough.
{{try one_crowd}}

## Signs, Dale's law and balance {#dale}

Each arrow can carry a number: the synapse's strength, or [[synaptic efficacy]].
Learning can change the size of that number.
It cannot change its sign.
Excitatory and inhibitory synapses open different kinds of channel, so one cannot turn into the other.

Neurons follow [[Dale's law]]: a neuron releases the same transmitter at all its synapses.
So we can call a whole neuron excitatory or inhibitory.
About 80 percent of cortical neurons are excitatory.
Inhibition still keeps the balance, because of where it is placed.

## Privileged synapses {#privileged}

A few synapses break the rule of weakness.
The calyx of Held in the brainstem makes its target fire for every spike.
No such privileged synapse is known in the cortex.

## Inhibition near the cell body {#veto}

Excitatory synapses spread over the whole dendritic tree.
Inhibitory synapses often sit on the cell body or at the base of the dendrites.
From there a small amount of inhibition can cancel a large amount of excitation.
Lesson 3.7 shows one mechanism, [[shunting inhibition]].

## More than one arrow {#multigraph}

A graph with one arrow per pair of neurons is a simplification.
In the cerebellum, one input axon (a climbing fibre) can make up to ten thousand contacts on one Purkinje cell.
A graph that allows several arrows between the same two dots is called a multigraph.
Merging the contacts into one composite synapse loses their separate delays and separate learning.

:::book pages=75-78
:::
