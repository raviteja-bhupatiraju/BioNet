# Keeping the simulation stable; spike-time interpolation

## Too much conductance {#unstable}

A neuron can have ten thousand excitatory synapses.
Their summed conductance can be large.
Forward Euler with a 1 ms step may then become unstable.

The Izhikevich model with synaptic input reads:

$$ C\dot{V} = k(V - V_{rest})(V - V_{thresh}) - U + I_{inj} + I_{syn} $$ {eq=3.18}

Here $f(V,U)$ below stands for the first two terms, with $U$ the recovery variable from unit 2.

Forward Euler moves $V$ by $\Delta t\, G_{tot}/C$ times its distance to the batteries in one step.
Call that factor $a$.
After one step the distance is multiplied by $1 - a$.
With $a = 0.5$ it halves; with $a = 1.5$ it flips sign but still shrinks.
With $a = 3$ it flips and doubles, so it grows every step.
When that factor exceeds 2, each step overshoots further than the last.
For $C = 100$ pF and $\Delta t = 1$ ms the limit is 200 nS.

{{widget w_stability_1d}}

{{try blowup}}

## The semi-implicit fix {#semi-implicit}

Izhikevich's fix uses the new voltage $V(t + \Delta t)$ in the synaptic term only.
A method that uses the unknown new value is called implicit; one that uses only old values is explicit.
That term is linear in $V$, so the equation can be solved directly.
With $\phi = \Delta t / C$:

$$ V(t+\Delta t) = \frac{V + \phi\,[f(V,U) + I_{inj} + \sum_k E_{syn,k} G^{tot}_{syn,k}]}{1 + \phi \sum_k G^{tot}_{syn,k}} $$ {eq=3.23}

How do we get there? Write the step with the new voltage on both sides.
Move every term with $V(t+\Delta t)$ to the left and divide by what multiplies it.
More conductance only enlarges the denominator.
For a huge conductance the new voltage simply lands on the batteries' average, never beyond it.
The textbook's verdict:

:::quote page=95 words=9
This guarantees that the calculation will never become unstable.
:::

With moderate input both methods give nearly the same spikes.
{{try same_when_moderate}}

## Spike times between steps {#interpolation}

With a 1 ms step we only see $V$ before and after it crossed $V_{peak}$.
A straight line between the two samples estimates the crossing time.
Example: if $V$ goes from 20 to 40 mV and $V_{peak} = 30$ mV, the crossing is halfway through the step:

$$ t_{spike} = t + \Delta t\,\frac{V_{peak} - V(t)}{V(t+\Delta t) - V(t)} $$ {eq=3.24}

{{widget w_interp}}

:::erratum page=95
The printed equation 3.24 omits the factor $\Delta t$.
With $\Delta t = 1$ ms the numbers are the same, but the factor is needed for any other step.
:::

{{try t_spike}}

:::book pages=94-95
:::
