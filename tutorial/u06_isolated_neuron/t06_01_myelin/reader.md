# Myelin and the need for compartments

## Trees of cylinders {#compartments}

Unit 6 models a whole neuron as a one-dimensional tree of short cylinders, called [[compartment]]s.
Unit 5 cut a cable into equal pieces on a uniform grid. Compartments have three advantages over that grid.
Each piece can have its own length, its own radius and its own channels.
And pieces can branch.

{{figure 6.3}}

A [[node of Ranvier]] is 3 um long (um = micrometre, a thousandth of a mm); the [[internode]] next to it is 2000 um.
A uniform grid fine enough for the node would waste thousands of points on the internode.

## Wrapped in fat {#myelin}

Glial cells, the support cells of the nervous system, wrap many axons in [[myelin]], layer upon layer.
The gaps between wraps, the nodes of Ranvier, are packed with sodium channels.
Myelin lowers the membrane's [[capacitance]] and its leak.
Lower capacitance means less charge is needed to change the voltage, so the voltage changes faster.
Lower leak means less current is lost through the wall on the way.
Think of a garden hose: myelin is thick insulation that stops it bulging and leaking.

{{figure 6.1}}

{{widget w_myelin}}

## Hop from node to node {#saltatory}

Under the myelin the voltage spreads passively and fast, like on a well-insulated cable.
At the next node it is still above [[threshold]], so a new [[spike]] fires there.
The node behind is in its [[refractory period]], unable to fire again so soon, so the spike can only go forward.
The spike seems to jump: [[saltatory conduction]].

{{figure 6.2}}

{{widget w_saltatory}}

## The race {#race}

Unmyelinated cortical axons conduct at about 2 m/s, myelinated ones at up to 100 m/s.
Bare axons speed up with the square root of their diameter, myelinated ones in proportion to it.

In the lab both axons are 2 um in radius.
The bare one conducts at 0.73 mm per ms.
Across the nodes, the myelinated one averages 8.7 mm per ms: twelve times faster.

{{try compare}}

Multiple sclerosis strips myelin from axons.
The bonus step shows what one bare internode does to conduction.

{{try demyelinate}}

:::book pages=203-207
:::
