# Fast answers from slow neurons: population coding

## A snapshot of a crowd {#snapshot}

One neuron is a slow messenger.
You would need to watch one cell for at least 10 ms to estimate its rate.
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
Here r is the rate and dt the step length.
For small steps this chance is almost exactly r times dt: 200 Hz times 0.0001 s is 0.02.
At 200 Hz and dt = 0.1 ms that gives a long-run rate of 198 Hz, a hair below 200.
:::

## Adrian's discovery {#adrian}

In the 1920s Edgar Adrian recorded from sensory nerves, the nerves that carry touch, stretch and pain to the brain.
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
