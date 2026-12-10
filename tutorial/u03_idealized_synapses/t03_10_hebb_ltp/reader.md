# Hebb's idea and the discovery of LTP

## Learning lives in synapses {#hebb}

A network with fixed synapses cannot learn.
Most neuroscientists believe that memories are stored by changing synapses.
Much learning is associative, like Pavlov's dog linking a bell with food.

In 1949 Donald Hebb proposed how such links could form:

:::quote page=96 words=22
When an axon of cell A is near enough to excite cell B and repeatedly or persistently takes part in firing it
:::

He continued that some growth makes A more effective at firing B.
Two features made the idea powerful.
It is causal: A must help cause B's spike.
And it is local: the synapse needs no outside teacher.
Rules of this family are called [[Hebbian learning]].

## The 1973 discovery {#bliss-lomo}

Bliss and Lomo stimulated a pathway in the hippocampus of anaesthetised rabbits.
The hippocampus is a brain region needed for forming new memories.
They gave a [[tetanus]], a fast burst of pulses: 10 to 20 per second for 10 to 15 seconds.
Afterwards the pathway transmitted better.
The effect lasted from thirty minutes to ten hours.
This was [[long-term potentiation]].
Later, long stimulation at about 1 per second was found to weaken synapses: [[long-term depression]].

{{widget w_protocol}}

{{try tetanus}}

:::note
The simulation produces LTP with BioNet's built-in spike-timing rule, which lesson 3.12 explains.
That rule weakens synapses only around postsynaptic spikes, so the slow LTD protocol is described here, not simulated.
:::

## A first rule {#rate-rule}

The protocols suggest a rule based on firing rates over a few hundred milliseconds:

$$ \Delta w_{syn} \propto r_{pre}\, r_{post} $$ {eq=3.25}

Read it as: the change in weight $w$ grows with the sender's rate times the receiver's rate.
The sign $\propto$ means proportional to: double either rate and the change doubles.
If either cell is silent, the product is zero and nothing changes.
Both rates are above baseline and never negative.
So the rule can only strengthen.
Stronger synapses cause more firing, which strengthens them further.
Without weakening or bounds the loop runs away.
{{try runaway}}

:::further
Hebb DO (1949) The Organization of Behavior.
Bliss TVP, Lomo T (1973) Long-lasting potentiation of synaptic transmission in the dentate area of the anaesthetized rabbit.
Markram H, Gerstner W, Sjostrom PJ (2011) A history of spike-timing-dependent plasticity.
:::

:::book pages=95-99
:::
