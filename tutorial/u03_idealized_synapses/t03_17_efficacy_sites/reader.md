# Synaptic efficacy and where learning can happen

## Three numbers {#efficacy}

[[Synaptic efficacy]] is the mean response to one presynaptic spike.
It is a product of three numbers:

$$ E = N \cdot s \cdot K_{syn} $$ {eq=3.39}

$N$ is the number of active zones and $s$ their release probability.
$K_{syn}$ is the response to one quantum.
Read it as: $N \cdot s$ is the average number of quanta per spike, and each is worth $K_{syn}$.
Example: 20 zones that each release with probability 0.1 give 2 quanta on average.
Very different synapses can share the same efficacy.
They then differ in reliability.

{{widget w_efficacy}}

{{try mean_response}}

## Where learning can act {#sites}

Plasticity could act at several sites.
A synapse can change its release probability or its number of active zones.
It can change how fast transmitter is cleared away.
It can insert stored channels into the membrane, or build new ones.
The first three are presynaptic, the last two postsynaptic.
None of them changes the sign of a synapse.

## An unfinished page {#revised-circuit}

The draft stops before drawing its revised equivalent circuit.
One possibility, BioNet's own sketch: a quantal generator set by $N$ and $s$ drives the conductance box, scaled by $K_{syn}$.

{{widget w_revised_circuit}}

## Further reading {#reading}

For more, see the open-access special issues on STDP in Frontiers in Synaptic Neuroscience.

:::further
Markram H, Gerstner W, Sjostrom PJ (2011) A history of spike-timing-dependent plasticity.
:::

:::book pages=114-115
:::
