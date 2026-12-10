# Assembling a neuron

## Put the pieces together {#assemble}

This unit ends by sketching a whole neuron.
Take the branched dendrite of lesson 6.8.
Enlarge one compartment into a [[soma]].
Replace a segment with an active [[axon]].

A sphere is awkward in a cable model, so the model uses a cylinder with the same surface area.
A sphere 20 um across has area $4 \pi r^2$; a cylinder of radius 10 um needs length 20 um to match.

The lab neuron: a soma, two passive dendrites of 1 mm and a 2 mm active axon, 131 compartments.

:::note
Our passive dendrites keep only the Hodgkin-Huxley leak, which pulls them toward -54 mV.
So they rest about 10 mV above a lone Hodgkin-Huxley soma. The lesson's conclusions do not depend on it.
:::

## Near or far? {#location}

A brief synaptic current of 400 pA next to the soma fires the cell.
The spike reaches the end of the axon at about 7.8 ms.
The same current at the far tip of a dendrite does almost nothing at the soma.

{{try near_fires}}

{{try far_input}}

The boss level asks you to fire the cell from the tip anyway.
It takes ten times the current, and the tip is driven far above any real synapse's [[reversal potential]], the most a synapse could ever push it to.
Real neurons solve this with many synapses at once, or with active channels in the dendrites.

{{try boss_tip}}

## Another way to write it {#delta-v}

The same method can be derived a second way, solving for the change in voltage each step, as in Dayan and Abbott's textbook.
It covers a staggered algorithm (6.16.1) and the branched case (6.16.2).
The results are the same by construction.

:::erratum page=249
Equations 6.74 (page 243) and 6.89 give the injected current opposite signs. In this course a positive injected current always depolarises.
:::

## Where to go next {#next}

Real neuron shapes can be loaded from standard files such as NeuroML, a file format for neuron models.
Synapses on dendrites and active dendritic channels make neurons rich computers.
Unit 7 looks at spiking as a dynamical system.

:::further
- Mascagni MV, Sherman AS (1998) Numerical methods for neuronal modeling.
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
- Hines M (1984) Efficient computation of branched nerve equations.
:::

:::book pages=237-237
:::

:::book pages=243-251
:::
