# Real units, and what the IF neuron cannot do

## Units that fit together {#units}

First examples often use volts, amperes and seconds, which keeps the maths clean.
Real neurons need smaller units.
Neuroscientists use millivolts, picoamperes, picofarads, nanofarads, megaohms and milliseconds.

A nanoampere (nA) is 1000 pA, and a nanofarad (nF) is 1000 pF.
The prefixes cancel in pairs, so no powers of ten leak into the answers.
These units fit together nicely:

- megaohms times nanofarads give milliseconds;
- picoamperes divided by picofarads give millivolts per millisecond;
- nanoamperes times megaohms give millivolts.

A classic example cell has C = 8 nF and R = 7 megaohms.
Its time constant is 56 ms.

{{widget w_units}}

In the lesson, 5 nA lifts the cell 35 mV above rest.
After one time constant it has covered 63 percent of that rise.

{{try real_units}}

:::erratum page=64
The book's example injects 7 nA into 7 megaohms and gives a steady voltage of 47 mV.
Ohm's law gives 7 x 7 = 49 mV.
:::

## What the IF neuron cannot do {#limits}

Real cortical neurons fire in many patterns.
Some fire a burst of spikes and then pause.
Some slow down as a steady input goes on; this is called adaptation.
Some 'chatter' in fast groups of spikes.
A cell that fires a steady train is called regular spiking.

The integrate-and-fire neuron has one variable and a fixed threshold.
Under a steady input it can only fire regularly.
To burst or adapt, a model needs a second, slower variable.

The lesson previews such a model, which the next lesson builds.
Three cells differ only in how they reset.
Under the same input they fire 8, 11 and 26 spikes in 300 ms, in three different patterns.

{{figure 2.12}}

{{try teaser_patterns}}

## Cheap or realistic? {#cost}

More detail costs more computing.
Izhikevich estimated the cost of simulating 1 ms of one neuron.
An operation here is one arithmetic step, such as an add or a multiply.
Integrate-and-fire needs about 5 operations.
His simple model needs 13.
The Hodgkin-Huxley model of Unit 4 needs about 1200.
A good modeller picks the simplest model that still shows the behaviour that matters.

:::book pages=64-65
:::
