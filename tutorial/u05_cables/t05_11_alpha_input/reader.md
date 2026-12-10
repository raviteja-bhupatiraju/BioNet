# A brief input spreading along a cable

## A brief input {#brief}

A synapse delivers a short pulse of current, not a steady one.
Now inject an [[alpha function]] current at the middle of a 6 mm dendrite.
It peaks at 0.5 ms and is almost over by 2.5 ms.

An alpha function rises fast, peaks at time $\tau$, then decays more slowly: $i(t) = I_{peak} \, (t/\tau) \, e^{1 - t/\tau}$.
At $t = \tau$ the formula gives exactly $I_{peak}$; by $5\tau$ it has fallen below 5% of the peak.
In BioNet units the input is an alpha current with a 551.8 pA peak and $\tau$ = 0.5 ms.

{{figure 5.14}}

{{try fig514a}}

At the input the voltage peaks at 8.9 mV at 1.1 ms.
One millimetre away it starts to move after about 1.6 ms and peaks near 7 ms at only 1 mV.
Two millimetres away it is still rising at 10 ms.

:::note
Fig. 5.14 labels its three curves 0, 1 and 2 mm.
The labels sit beside the curves, not on their peaks.
:::

## Spreading out {#spread}

Snapshots of the whole cable tell the same story in space.
At 2.5 ms the profile is a tall, narrow hill of about 6 mV.
At 10 ms it is low and wide, about 1.6 mV in the middle.
The membrane capacitance holds the charge and releases it slowly, so the voltage outlasts the current.

{{try fig514b}}

## The step must follow the input {#step}

A step of 0.31 ms was fine for steady inputs.
For an input that rises and falls within 2 ms it is too coarse.
The whole rise of the input fits inside two steps, so the solver sees only a few samples of it.
A rule of thumb: the step should be several times shorter than the fastest change you care about.
The peak comes out 3% low.
A safer choice is 0.05 ms, with the input evaluated at both time levels.

{{try big_step}}

:::book pages=178-179
:::
