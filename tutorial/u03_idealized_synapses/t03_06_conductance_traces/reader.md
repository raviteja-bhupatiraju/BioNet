# Conductance traces: memory without a list

## A running total {#trace}

The direct sum of lesson 3.5 needs a list of recent spike times for every synapse.
For a large simulation that costs memory and time.
For exponential synapses there is a cheaper way.

Between spikes the conductance simply decays:

$$ \tau_{syn}\frac{dG}{dt} = -G $$ {eq=3.13}

Read it as: $G$ shrinks at a rate proportional to its own size, so it decays exponentially with time constant $\tau_{syn}$.
At each arrival it jumps by $K_{syn}$.
The present value of $G$ already holds the whole history.
This stored value is called a conductance trace.

{{widget w_trace}}

## The exact update {#three-methods}

Over one time step the decay has an exact solution:

$$ \hat{G}(t + \Delta t) = G(t)\, e^{-\Delta t/\tau_{syn}} $$ {eq=3.14}

The hat on $\hat{G}$ marks the value just before any new spike is added.
This is the [[exponential Euler]] method again.
The factor $e^{-\Delta t/\tau_{syn}}$ is computed once.
A spike in the step adds $K_{syn}$ on top.

[[Forward Euler]] instead multiplies by $1 - \Delta t/\tau_{syn}$.
That is the first two terms of the exponential, a straight-line guess from the slope at the start of the step.
With $\Delta t = 1$ ms and $\tau_{syn} = 2$ ms that is 0.5 instead of $e^{-0.5} = 0.61$.
The forward-Euler trace decays too fast.

{{figure 3.5}}

{{try three_methods}}

:::erratum page=89
The text says the direct method's memory requirement came from formula 3.17.
It is the direct sum, formula 3.11.
:::

## Why simulators use traces {#efficiency}

A trace costs one multiplication per synapse and step, plus an addition at each spike.
No lists are kept.
In code the whole synapse is one field and two lines per step: `g *= decay; if spike { g += k }`.
The same idea makes learning rules cheap, as lesson 3.13 shows.

:::book pages=89-90
:::
