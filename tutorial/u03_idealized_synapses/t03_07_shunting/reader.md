# Many synapses: excitation, inhibition, shunting

## Synapses side by side {#parallel}

A real neuron receives thousands of synapses.
In the point-neuron circuit (the whole cell treated as one spot, with no shape) each synapse is one more branch in parallel.
Each branch has its own conductance and its own battery.

{{figure 3.6}}

The currents add:

$$ I_{syn}(t) = \sum_{k=1}^{N_{syn}} G_{syn,k}(t)\,(E_{syn,k} - V(t)) $$ {eq=3.16}

Sorting the terms gives a useful second form:

$$ I_{syn} = \sum_k E_{syn,k} G^{tot}_{syn,k} - V \sum_k G^{tot}_{syn,k} $$ {eq=3.17}

The second sum is the total open conductance.
Every open synapse adds to it, whatever its battery.

## Three kinds of synapse {#shunting}

The battery, compared with the resting potential, decides the job.
Well above rest: an [[excitatory synapse]].
Well below rest: an [[inhibitory synapse]].
Close to rest: a shunting synapse.

A shunting synapse alone moves nothing, because no current flows when $E_{syn} = V$.
But its open channels make the membrane leaky, like a hole in a bucket you are trying to fill.
Excitatory current then escapes through them.
The [[EPSP]] (the voltage bump an excitatory input makes) shrinks, and a spike can be blocked.
With numbers: a 50 nS shunt at -65 mV adds nothing at rest.
Once excitation lifts the cell to -60 mV, it pulls back with $50 \times (-5) = -250$ pA.
This is [[shunting inhibition]].
{{try shunt_blocks}}

## GABA_A and GABA_B {#gaba}

GABA is the main inhibitory transmitter of the neocortex.
It opens two kinds of channel.
GABA_A channels are fast and pass chloride, whose battery lies near rest, so they mostly shunt.
GABA_B channels are much slower and pass potassium, whose battery lies below rest, so they truly inhibit.
{{try gaba_a_b}}

:::note
Whether a synapse shunts depends on the present voltage.
At -55 mV a synapse with a -65 mV battery pulls the cell down: it now looks inhibitory.
:::

:::book pages=90-92
:::
