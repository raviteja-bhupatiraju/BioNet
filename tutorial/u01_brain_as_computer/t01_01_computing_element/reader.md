# The neuron and its all-or-none spike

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

Classic drawings of real neurons show many shapes.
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
The voltage here is the [[membrane potential]]: the inside of the cell compared with the outside.
The membrane is the thin skin of fat that wraps the cell.
A millivolt (mV) is a thousandth of a volt.

{{figure 1.1}}

The key fact is that, in one neuron, every spike looks almost the same.
A stronger input does not make a bigger spike.
It makes more spikes, or earlier ones.
This is called all-or-none signalling.

In the lesson you push two patches of membrane with 700 pA and 1000 pA.
A picoampere (pA) is a tiny electric current, a trillionth of an amp.
"Push" means current injected into the cell, as an electrode would.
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

The [[threshold]] is the voltage the cell must reach before a spike starts.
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
The brain probably uses both, with the rate code most common.

:::book pages=11-14
:::
