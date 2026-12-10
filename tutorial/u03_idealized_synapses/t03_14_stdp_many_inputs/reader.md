# STDP across a thousand inputs

## Song, Miller and Abbott {#song}

One synapse learning is not yet a memory.
What happens when many synapses on one cell learn at once?
This lesson follows Song, Miller and Abbott (2000).
Their model neuron has 1000 excitatory inputs that learn by STDP and 200 inhibitory inputs that do not.
The synaptic conductances are exponential, as in lesson 3.3:

$$ G_{syn}(t) = K_{syn}\, e^{-t/\tau_{syn}} $$ {eq=3.38}

## Balanced excitation {#balanced}

STDP drives the total excitation to a balanced state, called [[balanced excitation]].
The average input settles at or just below threshold.
The cell then fires irregularly, on upward swings of its input.
Picture a noisy signal whose average sits just under a line: it only crosses on the random peaks.
So the gaps between spikes vary a lot, unlike a cell driven steadily above threshold, which ticks like a clock.
Two ingredients matter: hard bounds on every weight, and an LTD area slightly larger than the LTP area.
With random timing LTD then wins on average.

The simulation translates Song's values into BioNet units, with a faster learning rate so that 5 minutes suffice.

{{try balanced}}

{{try frozen}}

## Competition {#broader}

Song and colleagues found two more effects.
Inputs that fire together are strengthened together.
Inputs that fire early in a volley, a brief wave of input spikes, win over late ones, so the cell responds sooner.
Both are forms of competition between inputs.

The results depend on details: additive or multiplicative updates, hard or soft bounds, how spike pairs combine.
Real plasticity also depends on firing rates, nearby synapses and dendritic voltage.
Some synapses even invert the window.

:::further
Song S, Miller KD, Abbott LF (2000) Competitive Hebbian learning through spike-timing-dependent synaptic plasticity.
Feldman DE (2012) The spike-timing dependence of plasticity.
:::

:::book pages=106-108
:::
