# A slow computer: refractory ceiling and rate reading

## Slow parts {#slow}

A computer chip switches in about a billionth of a second.
A neuron is far slower.
A spike lasts 1 to 2 ms.
Axons carry spikes at 1 to 100 metres per second.
In 1849 Hermann Helmholtz was the first to measure this speed.

After each spike, a neuron cannot fire again for a short while.
This is the [[refractory period]], about 1 to 2 ms.

## The speed limit {#ceiling}

The refractory period puts a ceiling on the [[firing rate]].
If a cell must rest 2 ms after every spike, it can fire at most once per 2 ms.
That is 500 spikes per second, or 500 hertz (Hz).
The sum is quick: 2 ms is 0.002 s, and 1 / 0.002 = 500.

In the lesson, cell A gets an enormous input and fires at 455 Hz.
It never passes 500 Hz.
Each cycle is the 2 ms rest plus a short climb back to threshold.

{{try ceiling}}

Real neurons stay far below this ceiling.
Most can keep up only 50 to 100 spikes per second.

## Reading a rate takes time {#reading}

Suppose a neuron tells you a number by its firing rate.
How long must you listen?
At 50 Hz you hear about one spike in 20 ms.
One spike cannot tell 40 Hz from 60 Hz.

Now listen to 100 neurons that all fire at 50 Hz, at random moments.
In the same 20 ms you hear about 100 spikes.
That is enough for a good estimate.
So the brain must compute massively in parallel.

{{try crowd_reads_fast}}

## The first neuron model {#threshold-unit}

In 1943 Warren McCulloch and Walter Pitts proposed a very simple model neuron.
It adds up weighted inputs.
If the sum passes a threshold, it outputs 1; otherwise it outputs 0.
In code it is one line: `out = 1 if sum(w[i] * x[i]) >= theta else 0`.
Many artificial neural networks still use this idea.
This course adds time, voltage and biology to it.

## The 100-step puzzle {#hundred-steps}

People can recognise a scene and respond in under half a second.
Each neuron needs roughly 1 to 10 ms per step.
So the brain has time for only about 100 to 200 steps in a row.
This is called the 100-step constraint.
It suggests the brain does many things at once rather than one long program.

:::book pages=17-18
:::
