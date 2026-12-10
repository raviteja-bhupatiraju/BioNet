# Learning lives in synapses

## Hebb's idea {#hebb}

Where are memories stored?
Most evidence points to the synapses, the connections between neurons.
In 1949 Donald Hebb made a famous guess about how they learn.
The textbook sums it up this way: Hebb

:::quote page=40 words=22
proposed that brains learn by modifying the connection strengths between their neurons depending on the correlations in pre- and post- synaptic activity.
:::

Here "correlation" just means the two cells tend to be active together.
In short: if cell A keeps helping to fire cell B, the link from A to B grows.
This is called [[Hebbian learning]].

## Timing decides {#timing}

The lesson tests a modern, timing-based version of Hebb's rule.
A teacher cell makes two student cells fire.
Student A also hears helper cells that fire 4 ms before the teacher.
Student B hears helpers that fire 8 ms after it.

The rule strengthens an input that arrives just before the student fires.
It weakens an input that arrives just after.
This rule is called [[STDP]], spike-timing-dependent plasticity.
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
The hippocampus is a curved structure deep in the brain that is key for memory.
Strong stimulation there left synapses stronger for hours.
This [[long-term potentiation]] fits Hebb's idea well.
How much of real learning it explains is still an open question.

:::note
There is one more idea.
Christoph von der Malsburg suggested that fast, short-lived changes of synapses might themselves take part in computing.
:::

## Memories as outer products {#memory}

In 1972 James Anderson and Teuvo Kohonen built simple memories from Hebb's rule.
To store a pair of patterns, add the product of their activities to every weight.
In matrix language this is an outer product.
Later, show the memory one pattern and it returns the partner.

Math refresher: a pattern is just a list of numbers, one per cell.
Say the input pattern is x = [1, 0, 1] and the output pattern is y = [1, 0].
Their outer product is a table with one entry per output-input pair: W[i][j] = y[i] * x[j].
Here W has two rows: row 1 is (1, 0, 1) and row 2 is (0, 0, 0).
In code it is two nested loops.
Recall is a matrix-vector product: each output sums W[i][j] * x[j] over its inputs.
Showing x again gives [2, 0], so output 1 lights up and output 2 stays dark.

{{widget w_outer_product}}

The lesson stores two pairs in a memory of four synapse groups.
While cue A plays, a teacher makes cell X fire, so the synapses from A to X grow.
Then cue B is paired with cell Y.
Afterwards each cue alone brings back its own partner.

{{try outer_product}}

## Model neurons {#model-neurons}

A model neuron is a mathematical description of a real neuron.
Real neurons are complex, and we do not know every detail.
Even a perfect copy would be too slow to use by the thousand.
So every model simplifies on purpose.
The next chapters build three models: integrate-and-fire, Izhikevich and Hodgkin-Huxley.

## Further reading {#further}

Three readable overviews of the brain are listed below.

:::further
Churchland PS, Sejnowski TJ (1992) The Computational Brain.
Zeki S (1993) A Vision of the Brain.
Edelman GM, Tononi G (2000) A Universe of Consciousness.
:::

:::book pages=39-40
:::
