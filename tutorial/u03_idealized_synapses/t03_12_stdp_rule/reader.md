# Spike-timing-dependent plasticity

## Before or after {#causal}

Causes come before effects.
If the presynaptic cell fires just before the postsynaptic cell, it may have helped cause that spike.
If it fires just after, it could not have.
Many synapses change according to this order.
The rule is called spike-timing-dependent plasticity, or [[STDP]].

## The window {#window}

{{figure 3.8}}

The version used here, after Froemke and Dan, gives the fractional change for one pair of spikes:

$$ \Delta w_{ji} = \begin{cases} \frac{A_{ltp}}{100} e^{-|t_j^f - t_i^f|/\tau_{ltp}} & t_j^f - t_i^f > 0 \\ -\frac{A_{ltd}}{100} e^{-|t_j^f - t_i^f|/\tau_{ltd}} & t_j^f - t_i^f < 0 \end{cases} $$ {eq=3.27}

Here $i$ is presynaptic and $j$ postsynaptic, and $t^f$ is a spike time.
In words: take the gap, post spike time minus pre spike time.
If the gap is positive (pre came first), the synapse grows by up to $A_{ltp}$ percent.
If it is negative (post came first), it shrinks by up to $A_{ltd}$ percent.
Either way the effect fades exponentially as the gap widens.

The bars $|\,|$ mean the size of the gap, ignoring its sign.
We use $A_{ltp} = 103$, $\tau_{ltp} = 14$ ms, $A_{ltd} = 51$ and $\tau_{ltd} = 34$ ms.
Worked number: pre 20 ms before post gives $103 \times e^{-20/14} \approx 103 \times 0.24 = 25$ percent growth, so $\Delta w = 0.25$.
The LTD side is lower but wider, and its area is slightly larger.

{{widget w_window}}

## A multiplicative update {#multiplicative}

The change is applied to the synapse's strength:

$$ \Delta K_{ji} = \Delta w_{ji}\, K_{ji} $$ {eq=3.26}

So the change is a percentage of the present strength.
Example: $K = 2$ nS and $\Delta w = 0.5$ add 1 nS; the same pairing on a 4 nS synapse adds 2 nS.
If $\Delta w_{ji}$ fell below $-1$, $K_{ji}$ would become negative.
A synapse cannot change its sign.
Hard bounds $K_{min}$ and $K_{max}$ keep it in range.

:::erratum page=101
The text says that "there are not inhibitory synapses".
Inhibitory synapses do exist.
The point is that a synapse cannot change from excitatory to inhibitory.
:::

## Not the only window {#anti-hebbian}

Some synapses invert the window.
They then store a negative image of the expected input, so that surprises stand out.
Lesson 3.14 shows what STDP does across many inputs.

:::further
Froemke RC, Dan Y (2002) Spike-timing-dependent synaptic modification induced by natural spike trains.
Feldman DE (2012) The spike-timing dependence of plasticity.
:::

:::book pages=99-102
:::
