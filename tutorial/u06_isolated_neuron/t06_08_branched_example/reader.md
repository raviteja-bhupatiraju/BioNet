# A branched dendrite responds

## A branched dendrite {#tree}

The example tree has four 1 mm segments of 40 compartments, 160 in all, numbered as in lesson 6.7.
It uses the passive cable of lesson 6.3 and puts a brief [[alpha function]] input, a smooth current bump, at compartment 61 in segment 2.
BioNet counts from 0, so that is index 60.

Two versions run side by side.
One clamps the three tips at 0, a [[Dirichlet boundary]] condition: charge can drain out there.
The other seals them: a [[sealed end]] lets no current out.

{{figure 6.15}}

{{try fig615}}

At 2.5 ms the clamped tree peaks at 5.7 mV at the input, the sealed one at 6.2 mV.
By 10 ms the sealed tree still holds 2.1 mV there.

## Reading a tree on a line {#plot}

Fig 6.15 lines up segments 1, 2, 3 and 4 from left to right on one axis.
At $x$ = 1 mm the end of segment 1 sits next to the tip of segment 2.
They are not connected, so the plot jumps there.
Along real connections the voltage is continuous.

{{try continuity}}

## The pseudocode {#code}

The code has three parts: the tree set-up, the D matrix with Dirichlet ends and the A matrix.

:::erratum page=242
In Fig 6.22 one diagonal entry of D lacks its leading "1 -".
:::

:::erratum page=244
The caption of Fig 6.23 says sealed-end, but the listing sets up the Dirichlet A matrix. One of its lines also lacks a minus sign.
:::

:::book pages=231-233
:::

:::book pages=243-244
:::
