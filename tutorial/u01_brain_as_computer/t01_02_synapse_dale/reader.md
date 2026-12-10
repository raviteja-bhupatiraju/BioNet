# Synapses: excite or inhibit, never both

## A gap, not a wire {#cleft}

Neurons do not touch each other.
Where one cell's axon meets the next cell, there is a tiny gap.
This junction is a [[synapse]], and the gap is the synaptic cleft.
It is only about 20 nanometres wide.

{{figure 1.3}}

{{figure 1.16}}

Two words first.
Ions are atoms with an electric charge, such as sodium, potassium or calcium.
An [[ion channel]] is a tiny pore in the membrane that lets certain ions through when it opens.

Here is what happens when a spike reaches the end of an axon.

1. The spike opens channels that let calcium ions in.
2. Calcium makes tiny bags, called vesicles, fuse with the cell wall.
3. The vesicles spill a chemical, the [[neurotransmitter]], into the cleft.
4. The chemical drifts across and binds to receptors on the next cell.
5. The receptors open channels, and ions flow in or out.

This takes about a millisecond.
It is slow by computer standards, but it lets the signal change sign or strength.

## Up or down {#sign}

A cell at rest sits at its [[resting potential]], about -65 mV here.
Every synapse has a [[reversal potential]].
It is the voltage its channels pull the cell toward.
Think of it as the synapse's target voltage.
If that voltage is above the cell's resting voltage, the synapse pushes the cell up.
That is an [[excitatory synapse]].
If it is below, the synapse pulls the cell down.
That is an [[inhibitory synapse]].

In the lesson, ten senders fire at the same moment onto two listeners.
One listener's synapses pull toward 0 mV, the other's toward -80 mV.
The first listener rises by 7.7 mV, the second dips by about 3.3 mV.

{{try epsp_ipsp}}

## Dale's law {#dale}

A neuron releases the same transmitter at all of its axon endings.
So its outgoing synapses are all excitatory or all inhibitory.
This is known as [[Dale's law]].
It lets us call whole neurons excitatory or inhibitory.

Learning can make a synapse stronger or weaker.
But it cannot turn an excitatory synapse into an inhibitory one.
Many artificial neural networks ignore this and let weights change sign.
In BioNet, a synapse's strength is a [[conductance]]: how easily its channels let current through.
It is measured in nanosiemens (nS).
This weight can shrink to zero but never go negative.

{{try weaker_not_negative}}

:::note
A few kinds of neuron release more than one transmitter.
Dale's law is a strong rule of thumb, not an absolute law.
:::

## Strength can change {#plasticity}

Some synapses get stronger after strong use.
This is [[long-term potentiation]], or LTP.
Others get weaker, which is [[long-term depression]], or LTD.
If every synapse only grew, all of them would end up at the maximum.
So models need a way to keep the system balanced.

One well-known model is the BCM rule of Bienenstock, Cooper and Munro.
The textbook quotes a summary by Abbott and Nelson:

:::quote page=17 words=22
In the BCM model, correlated pre- and postsynaptic activity evokes LTP when the postsynaptic firing rate is higher than a threshold value
:::

The threshold itself slides with the cell's average activity.
That keeps the strengths from all piling up at one end.
Unit 3 returns to synaptic learning in detail.

:::book pages=14-17
:::
