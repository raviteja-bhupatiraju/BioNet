import os
from lib import TUT

U = "u01_brain_as_computer"
R = {}

R["t01_01_computing_element"] = r"""# The neuron and its all-or-none spike

## Three parts of a neuron {#parts}

Your brain is built from cells called [[neuron]]s.
Most neurons have the same three main parts.
The [[dendrite]]s are thin branches that collect signals from other cells.
The [[soma]], or cell body, adds those signals up.
The [[axon]] is a long cable that carries the result away.

The place where the axon leaves the soma is called the trigger zone.
This is where the cell decides whether to send a signal.

{{widget w_neuron}}

{{figure 1.4}}

{{figure 1.2}}

The book shows classic drawings of real neurons (p. 13).
They look very different from each other.
Some are bushy, some are long and thin.
Yet they share the same plan: inputs in, one output out.

## How many, how big {#numbers}

An adult human brain holds about 86 billion neurons.
About 16 billion of them sit in the cerebral cortex, the folded outer layer.
A typical cell body is only 10 to 20 micrometres across.
An axon, though, can be a metre long.
Each neuron connects to thousands of others.

{{widget w_scale}}

## The spike is all or none {#all-or-none}

Neurons signal with brief electrical pulses.
These pulses are called action potentials, or [[spike]]s.
A spike lasts about 1 to 2 ms.
During that time the inside of the cell swings from about -65 mV to about +40 mV and back.

{{figure 1.1}}

The key fact is that, in one neuron, every spike looks almost the same.
A stronger input does not make a bigger spike.
It makes more spikes, or earlier ones.
This is called all-or-none signalling (p. 38).

In the lesson you push two patches of membrane with 700 pA and 1000 pA.
The model is the Hodgkin-Huxley membrane, which Unit 4 explains in detail.
The peaks match within a millivolt, spike for spike.
Only the number of spikes changes.

{{try predict_spike_size}}

:::note
Look closely and you will see that the very first spike is about 9 mV taller than the later ones.
It starts from rest, when more sodium channels are ready to open.
After that, every spike in the train has the same height.
Real neurons show small changes like this too, for example in fast bursts.
:::

## Below threshold, nothing {#threshold}

A weak input only bends the voltage a little.
At 200 pA the patch bumps up to about -60 mV and settles near -63.5 mV.
No spike appears.
There is no half-sized spike in between.

When the voltage at the trigger zone gets high enough, a spike starts.
It travels down the axon without shrinking.
Where the axon branches, every branch carries a full copy.

{{try below_threshold}}

## Where the message lives {#code}

If all spikes look alike, the size of a spike cannot carry information.
What is left is how often the cell fires and exactly when.
The first is called a rate code; the second a temporal code.
The book argues the brain probably uses both, with the rate code most common (p. 18).

:::book pages=11-14
:::
"""

R["t01_02_synapse_dale"] = r"""# Synapses: excite or inhibit, never both

## A gap, not a wire {#cleft}

Neurons do not touch each other.
Where one cell's axon meets the next cell, there is a tiny gap.
This junction is a [[synapse]], and the gap is the synaptic cleft.
It is only about 20 nanometres wide.

{{figure 1.3}}

{{figure 1.16}}

Here is what happens when a spike reaches the end of an axon.

1. The spike opens channels that let calcium ions in.
2. Calcium makes tiny bags, called vesicles, fuse with the cell wall.
3. The vesicles spill a chemical, the [[neurotransmitter]], into the cleft.
4. The chemical drifts across and binds to receptors on the next cell.
5. The receptors open channels, and ions flow in or out.

This takes about a millisecond.
It is slow by computer standards, but it lets the signal change sign or strength.

## Up or down {#sign}

Every synapse has a [[reversal potential]].
It is the voltage its channels pull the cell toward.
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
But it cannot turn an excitatory synapse into an inhibitory one (p. 16).
Many artificial neural networks ignore this and let weights change sign.
In BioNet, a conductance weight can shrink to zero but never go negative.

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
The book quotes a summary by Abbott and Nelson (p. 17):

:::quote page=17 words=22
In the BCM model, correlated pre- and postsynaptic activity evokes LTP when the postsynaptic firing rate is higher than a threshold value
:::

The threshold itself slides with the cell's average activity.
That keeps the strengths from all piling up at one end.
Unit 3 returns to synaptic learning in detail.

:::book pages=14-17
:::
"""

R["t01_03_speed_limits"] = r"""# A slow computer: refractory ceiling and rate reading

## Slow parts {#slow}

A computer chip switches in about a billionth of a second.
A neuron is far slower.
A spike lasts 1 to 2 ms.
Axons carry spikes at 1 to 100 metres per second.
In 1849 Hermann Helmholtz was the first to measure this speed (p. 17).

After each spike, a neuron cannot fire again for a short while.
This is the [[refractory period]], about 1 to 2 ms.

## The speed limit {#ceiling}

The refractory period puts a ceiling on the [[firing rate]].
If a cell must rest 2 ms after every spike, it can fire at most once per 2 ms.
That is 500 spikes per second.

In the lesson, cell A gets an enormous input and fires at 455 Hz.
It never passes 500 Hz.
Each cycle is the 2 ms rest plus a short climb back to threshold.

{{try ceiling}}

Real neurons stay far below this ceiling.
Most can keep up only 50 to 100 spikes per second (p. 18).

## Reading a rate takes time {#reading}

Suppose a neuron tells you a number by its firing rate.
How long must you listen?
At 50 Hz you hear about one spike in 20 ms.
One spike cannot tell 40 Hz from 60 Hz.

Now listen to 100 neurons that all fire at 50 Hz, at random moments.
In the same 20 ms you hear about 100 spikes.
That is enough for a good estimate.
The book uses this to argue that the brain computes massively in parallel (p. 18).

{{try crowd_reads_fast}}

## The first neuron model {#threshold-unit}

In 1943 Warren McCulloch and Walter Pitts proposed a very simple model neuron.
It adds up weighted inputs.
If the sum passes a threshold, it outputs 1; otherwise it outputs 0.
Many artificial neural networks still use this idea.
This course adds time, voltage and biology to it.

## The 100-step puzzle {#hundred-steps}

People can recognise a scene and respond in under half a second.
Each neuron needs roughly 1 to 10 ms per step.
So the brain has time for only about 100 to 200 steps in a row (p. 38).
This is called the 100-step constraint.
It suggests the brain does many things at once rather than one long program.

:::book pages=17-18
:::
"""

R["t01_04_cortex_map"] = r"""# A tour of the cortex: sheets, areas, layers

## Two crumpled sheets {#sheets}

The [[neocortex]] is the thin outer layer of the brain.
It is really two sheets of grey matter, one in each hemisphere.
Each sheet is about 2 to 3 mm thick.
Together they cover about 2600 square centimetres.
To fit in the skull they are folded into ridges and grooves.

{{figure 1.5}}

{{figure 1.6}}

{{figure 1.8}}

Under the grey matter lies the white matter.
It is made of axons that link distant parts of the cortex.
Its large volume shows how much the areas need to talk to each other.

## Areas, not lobes {#areas}

The brain is often divided into lobes: frontal, parietal, temporal and occipital.
Lobes are useful landmarks, but they are not the working units.
Early in the 20th century Korbinian Brodmann divided the cortex into about 50 areas.
He did it by looking at how the cells are arranged under a microscope.
Later work showed that many of these areas have different jobs.
Area 17, at the back of the brain, is the first visual area, called V1.

## Six layers {#layers}

Neocortex is built in six layers, numbered I at the surface to VI at the bottom.
Layer IV is the main input layer.
The other layers send outputs to different targets.
For example, cells in layers II and III talk to other cortical areas.
Cells in layer V send axons down to structures below the cortex.

{{figure 1.7}}

## The pyramidal neuron {#pyramidal}

About 70 to 80 percent of cortical neurons are [[pyramidal neuron]]s.
The cell body is shaped like a pyramid.
One long apical dendrite climbs toward the surface.
Several basal dendrites spread out sideways.
The dendrites are covered with tiny spines, where most excitatory synapses sit.
A pyramidal cell receives 5,000 to 10,000 excitatory inputs.
Its axon is the only way for a signal to leave a cortical area.

## Feedforward and feedback {#connections}

Areas are linked in a rough hierarchy.
A connection from a lower area to a higher one is called feedforward.
It ends in layer IV of the higher area.
A connection back down is called feedback.
It ends in layers I and VI (p. 27).

{{figure 1.9}}

The lesson builds a toy version with three groups of cells.
Random input drives a toy V1, and V1 drives a toy V2.
Spikes appear in V1 first and in V2 a few milliseconds later.

{{try two_areas}}

## Cortical networks {#networks}

Real visual areas form a large network.
Most connections run in both directions.
One stream of areas, the 'what' pathway, recognises objects.
Another, the 'where' pathway, guides movement.

{{figure 1.10}}

Colour, motion and shape are handled in different areas.
Yet you see one coloured, moving object.
How the brain ties the pieces together is called the binding problem.
It is still not solved.

:::book pages=18-29
:::
"""

R["t01_05_columns_maps"] = r"""# Columns, minicolumns and maps

## Columns {#columns}

Push a thin electrode straight down through the visual cortex.
Most cells you meet respond best to an edge at the same angle.
Move the electrode sideways and the preferred angle turns slowly.
It shifts by about 10 degrees for every 50 micrometres.
A full half-turn takes 0.5 to 1 mm (p. 31).

{{figure 1.11}}

Such vertical groups of cells with shared preferences are called columns.
A group of columns that covers every angle for one spot of the visual field is a hypercolumn.

Columns may be general-purpose circuits.
In ferrets, input from the eyes was rewired to the hearing cortex.
That cortex then learned to process vision (p. 30).

## Minicolumns {#minicolumns}

Columns are built from smaller units called [[minicolumn]]s.
A minicolumn is a thin cylinder 40 to 50 micrometres wide.
It holds 80 to 100 neurons, spanning layers II to VI.
Vernon Mountcastle proposed that it is the basic repeating unit of the cortex.

{{figure 1.12}}

{{figure 1.13}}

Inside a minicolumn, pyramidal cells excite each other and their neighbours.
Inhibitory cells, such as basket and chandelier cells, hold them in check.
About 15 to 20 percent of cortical neurons are inhibitory.

## Why inhibition matters {#inhibition}

Excitatory cells that excite each other form a loop.
Without brakes, activity in such a loop can grow until every cell fires flat out.
In a brain that would be a seizure.
Cells firing at their maximum also carry little information (p. 33).

The lesson uses a network of 400 excitatory and 100 inhibitory cells.
With inhibition, the cells fire about 10 times per second at irregular moments.
Silence the inhibitory cells and the excitatory ones jump to about 140 Hz.
They fire like clocks.

{{try no_brakes}}

## Maps of the world {#maps}

Neighbouring cells in the retina look at neighbouring points in the world.
This order is kept in the thalamus and in V1.
Such an arrangement is called a topographic map.
The centre of gaze gets much more cortex than the edges.

{{figure 1.14}}

## Centre and surround {#receptive-fields}

Each visual neuron responds to light in a small patch of the visual field.
That patch is its [[receptive field]].
Many cells in the retina have a centre and a ring-shaped surround that work against each other.
An on-centre cell fires most for a bright spot with a dark ring around it.
An off-centre cell prefers the opposite.

{{figure 1.15}}

{{widget w_receptive_field}}

:::book pages=29-37
:::
"""

R["t01_06_population_code"] = r"""# Fast answers from slow neurons: population coding

## A snapshot of a crowd {#snapshot}

One neuron is a slow messenger.
The book notes that you would need to watch one cell for at least 10 ms to estimate its rate (p. 38).
Now imagine 100 neurons that all do the same job, each at its own random moments.

Take a snapshot of all 100 for just 1 ms.
If 20 of them are spiking, each fires on average once every 5 ms.
You learned the rate without waiting 5 ms.
This simplest form of teamwork is called a [[population code]].

:::quote page=38 words=19
This neuron could identify the 1-spike-per-5 msec average firing rate without actually waiting for a duration of 5 msec.
:::

In the lesson, a 1 ms snapshot of 100 random neurons gives a rate between about 130 and 290 Hz.
The true rate is about 200 Hz.
One millisecond is rough but quick; averaging a few snapshots sharpens it.

{{try snapshot_rate}}

:::note
BioNet's random spikes use the chance 1 - e^(-r dt) per step.
At 200 Hz and dt = 0.1 ms that gives a long-run rate of 198 Hz, a hair below 200.
:::

## Adrian's discovery {#adrian}

In the 1920s Edgar Adrian recorded from sensory nerves.
He found that the size and shape of the spikes never changed.
What changed with stimulus strength was the firing rate.
The rate rose steadily with the stimulus and then levelled off.

{{figure 1.17}}

The lesson rebuilds this curve with five model cells.
They get 150, 250, 400, 1000 and 5000 pA.
The weakest stays silent.
The others fire at about 29, 58, 135 and 323 Hz.
Five times the current from 1000 to 5000 pA gives only 2.4 times the rate.

{{try adrian_curve}}

## Rate, population and timing {#codes}

Artificial neural networks often give each unit an S-shaped activation function.
That curve is a summary of Adrian's finding: a neuron's average rate rises with its input and saturates.

But rates alone are too slow for the brain's fastest decisions.
So the brain likely also uses populations and the precise timing of spikes.
Networks of spiking model neurons, sometimes called pulsed networks, try to capture this.

:::book pages=37-39
:::
"""

R["t01_07_learning_memory"] = r"""# Learning lives in synapses

## Hebb's idea {#hebb}

Where are memories stored?
Most evidence points to the synapses, the connections between neurons.
In 1949 Donald Hebb made a famous guess about how they learn.
The book summarises it this way (p. 40): Hebb

:::quote page=40 words=22
proposed that brains learn by modifying the connection strengths between their neurons depending on the correlations in pre- and post- synaptic activity.
:::

In short: if cell A keeps helping to fire cell B, the link from A to B grows.
This is called [[Hebbian learning]].

## Timing decides {#timing}

The lesson tests a modern, timing-based version of Hebb's rule.
A teacher cell makes two student cells fire.
Student A also hears helper cells that fire 4 ms before the teacher.
Student B hears helpers that fire 8 ms after it.

The rule strengthens an input that arrives just before the student fires.
It weakens an input that arrives just after.
After 2.5 s, the early helpers have grown so strong that student A fires on their cue alone.
The late helpers have faded.

{{try learned}}

Use alone is not enough.
Switch the teacher off and the helpers still fire 600 spikes.
The students never fire, so nothing is learned.

{{try no_teacher}}

## LTP in the lab {#ltp}

Synapses are too small to watch with an ordinary microscope.
Only in the 1970s could scientists measure lasting changes in synaptic strength.
Strong stimulation in the hippocampus left synapses stronger for hours.
This [[long-term potentiation]] fits Hebb's idea well.
How much of real learning it explains is still an open question.

:::note
The book's section 1.4.1 mentions one more idea.
Christoph von der Malsburg suggested that fast, short-lived changes of synapses might themselves take part in computing.
:::

## Memories as outer products {#memory}

In 1972 James Anderson and Teuvo Kohonen built simple memories from Hebb's rule.
To store a pair of patterns, add the product of their activities to every weight.
In matrix language this is an outer product.
Later, show the memory one pattern and it returns the partner.

{{widget w_outer_product}}

## Model neurons {#model-neurons}

A model neuron is a mathematical description of a real neuron.
Real neurons are complex, and we do not know every detail.
Even a perfect copy would be too slow to use by the thousand.
So every model simplifies on purpose.
The next chapters build three models: integrate-and-fire, Izhikevich and Hodgkin-Huxley.

## Further reading {#further}

The book recommends three readable overviews of the brain (p. 40).

:::further
Churchland PS, Sejnowski TJ (1992) The Computational Brain.
Zeki S (1993) A Vision of the Brain.
Edelman GM, Tononi G (2000) A Universe of Consciousness.
:::

:::book pages=39-40
:::
"""


if __name__ == "__main__":
    for lid, text in R.items():
        with open(os.path.join(TUT, U, lid, "reader.md"), "w", newline="\n") as f:
            f.write(text.lstrip("\n"))
    print("ok", len(R))
