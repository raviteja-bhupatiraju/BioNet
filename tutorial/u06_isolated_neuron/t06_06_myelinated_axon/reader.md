# A myelinated axon

## Build it from tables {#tables}

The myelinated axon has three kinds of segment.

- Bare axon, 1.6 mm, at each end: 40 compartments of 40 um, channels at double density (twice the normal number per area).
- Ten myelinated internodes of 2 mm: 10 compartments each, capacitance and leak times 0.005, no sodium or potassium channels.
- Nine nodes of 3 um between them: one compartment each, channels at ten times the density.

That is 189 compartments, about 23.2 mm, all 2 um in radius.

{{figure 6.9}}

{{widget w_myelin_table}}

:::erratum page=221
The text counts "80 nodes compartments". It means the 80 bare compartments, 40 at each end.
:::

:::erratum page=223
The text points to Table 4.2 for these values. Table 6.2 is meant; Table 4.2 holds the base Hodgkin-Huxley values that Table 6.2 scales.
:::

## Three snapshots {#snapshots}

At 2 ms the spike is still in the left bare segment.
At 4 ms most of the myelinated stretch is raised at once, rising toward the right.
At 6 ms the spike has reached the right bare segment.
Each node fires about 0.23 ms after the one before.

{{figure 6.10}}

{{try fig610}}

{{try node_times}}

## Making it fail {#failure}

The model doubles the channel densities in the bare segments.
Leaving the myelin, the voltage sags from about +40 toward -50 mV within about 1.5 ms.
The bare membrane must regenerate the spike inside that window.
With normal densities it cannot, and the spike fizzles.

{{try failure}}

## Vectors, not type tests {#implementation}

There are two ways to code this.
Objects that ask "am I a node?" at every step are simple but slow.
Vectors of properties, one entry per compartment, are fast and run in parallel.
BioNet's cable stores per-segment scale factors and expands them into vectors once.

:::optional title=Skip_the_maths
Where does the myelin's capacitance come from?
About 200 wraps of membrane act like 200 capacitors in series, giving $c_m / 200$. The stack behaves like one membrane 200 times thicker, and a thicker wall stores less charge per volt.
The model's factor 0.005 is that estimate.
:::

:::book pages=220-225
:::
