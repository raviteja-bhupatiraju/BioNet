# Why a neuron is not a point

## A burning fuse {#fuse}

Every neuron so far was a point with one [[voltage]].
Real [[axon]]s and [[dendrite]]s are long, thin tubes.
The voltage can differ from one end to the other.

Two pictures of a travelling [[spike]] open this unit.
One is a lit fuse. The other is a row of falling dominoes.
Each piece of membrane is pushed over by its neighbour, then pushes the next.

Your first lab: a squid-type axon, 4 mm long and 1 um in radius.
Here um is a micrometre, a thousandth of a millimetre.
It is cut into 101 short pieces of 40 um.
Each piece has the [[Hodgkin-Huxley model]] channels of Unit 4.
A brief kick at the left end starts one spike.

{{try predict_arrival}}

## Watching it travel {#travel}

The heat map shows position across and time down.
A travelling spike is a slanted stripe.
The steeper the stripe, the slower the spike.

On this axon the spike covers 1 mm in about 2.1 ms: 0.47 mm per ms.
That is about half a metre per second, a slow walk.

{{try travels}}

## Space and time {#pde}

The voltage now depends on where you look and when.
An equation in two variables like this is a partial [[differential equation]] (PDE).
The ODEs of Units 2 to 4 had one variable, time: they were "ordinary".
In a PDE, V changes in time and in space, and the two changes are linked.
Unit 5 turns it into many small ordinary equations, one per piece.
In code terms: the single `v` becomes an array `v[0..101]`, and each step updates every entry.
Lessons 5.2 to 5.9 build that recipe.
Lesson 5.12 then puts the channels back.

## The delay shortcut {#delay}

Large network models skip the cable.
They give each connection a fixed delay instead.
BioNet's projections do the same: each has a `delay_ms`.
The delay is the travel time of a spike that this unit shows in full.

{{try delay_value}}

:::note
The course models the axon as one-dimensional: a thin tube with voltage varying only along its length.
That is a good approximation when the tube is much longer than it is wide.
:::

:::book pages=145-146
:::
