# Active compartments

## The backbone {#backbone}

Give every compartment the [[Hodgkin-Huxley model]] channels.
Each compartment now has a voltage and three gates, the [[gating variable]]s m, h and n of Unit 4.
In code, each compartment is a struct with four fields: V, m, h and n.
The voltages are coupled to their neighbours.
Each gate depends only on its own compartment's voltage.

{{figure 6.6}}

{{figure 6.7}}

{{widget w_coupling_graph}}

:::optional title=Skip_the_maths
The membrane current of compartment $\mu$ splits as $\sigma_{1,\mu} V_\mu - \sigma_{2,\mu}$, exactly as in Unit 5.
Crank-Nicolson again gives one three-diagonal system per step, rebuilt every step.
:::

:::erratum page=218
Equation 6.42 uses $\gamma^n$ where the new time level $\gamma^{n+1}$ belongs.
:::

## Same speed {#same-speed}

The lab rebuilds Unit 5's axon from four segments of 40 um compartments.
Both ends are driven by changing the end rows of the matrix (Fig. 6.20).
The spike travels at 0.473 mm per ms and peaks at 37.9 mV, as before.

{{figure 6.20}}

{{try same_speed}}

:::note
Pseudocode for this part is easy to get slightly wrong.
BioNet's engine follows the equations and is checked against an independent implementation.
:::

## Parallel gates {#gates}

Because gates are local, all of them can be updated at once, for example on a graphics card.
Only the voltage solve links compartments.
In code: the gate update is one independent loop iteration per compartment, while the voltage update solves one linked system for all of them.

Locality also means that a stretch without sodium channels cannot carry a spike.
[[Tetrodotoxin]] (TTX), a puffer-fish poison, blocks them.
The lab poisons one segment and both spikes die at its edges.

{{try ttx}}

:::book pages=214-218
:::

:::book pages=240-242
:::
