# Forward Euler on a grid

## The test problem {#pc-problem}

To learn the numerics, strip the [[cable equation]] down to its core:

$$ \frac{\partial V}{\partial t} = \frac{\partial^2 V}{\partial x^2} $$ {eq=5.49}

This is the heat equation: the same law describes heat spreading along a metal rod.
In words: each point moves toward its neighbours' average, faster where the profile bends more.
The rod runs from 0 to 1. Its ends are held at 0, a Dirichlet [[boundary condition]].
A boundary condition is the rule for the two end points, which have only one neighbour.
Dirichlet means "fix the value".
It starts as a triangle with a peak of 0.5.
All numbers are dimensionless.

The true solution sinks to 0. Charge leaks out through the clamped ends.

## Curvature from three points {#stencil}

Lay a grid of 21 points over the rod, $\Delta x$ = 0.05 apart.
The curvature at point $j$ is approximated from its two neighbours:

$$ \frac{\partial^2 V}{\partial x^2} \approx \frac{V_{j+1} - 2 V_j + V_{j-1}}{\Delta x^2} $$ {eq=5.53}

[[Forward Euler]] then moves each point by $\Delta t$ times its curvature.
A point above its neighbours' average goes down; one below goes up.

**Math refresher: from a PDE to a loop.** Discretising means replacing smooth $x$ and $t$ by grid points $x_j = j\,\Delta x$ and time steps $t_n = n\,\Delta t$.
We write $V_j^n$ for the voltage at point $j$ after step $n$.
Forward Euler says: new value = old value + $\Delta t$ × (rate computed from old values).
With $\eta = \Delta t/\Delta x^2$ that is $V_j^{n+1} = V_j^n + \eta\,(V_{j-1}^n - 2V_j^n + V_{j+1}^n)$.
In code: `new[j] = old[j] + eta*(old[j-1] - 2*old[j] + old[j+1])` for every inner `j`, then `old = new`.

Note the copy: every point must use the old neighbours, not ones already updated this step.

{{figure 5.6}}

{{widget w_stencil}}

## Running it {#fe-run}

With $\Delta t$ = 0.0012 the triangle rounds off and sinks.
Its tip is 0.35 after 15 steps and 0.25 after 40.

{{figure 5.5}}

{{try fe_run}}

## One matrix multiply per step {#matrix}

Collect the terms of the update: $V_j^{n+1} = \eta V_{j-1}^n + (1 - 2\eta) V_j^n + \eta V_{j+1}^n$.
Each new value is a weighted sum of three old ones.
A matrix times a vector computes exactly such weighted sums, one row per point.
So all the point updates together are one matrix product:

$$ V^{n+1} = D \, V^n $$ {eq=5.61}

$D$ has $1 - 2\eta$ on its diagonal and $\eta$ beside it, where the mesh ratio is

$$ \eta = \frac{\Delta t}{\Delta x^2} $$ {eq=5.58}

Here $\eta$ = 0.0012 / 0.0025 = 0.48.
The first and last rows just copy the clamped end values.

{{widget w_matrix}}

{{figure 5.7}}

:::note
The pseudocode of Fig. 5.7 counts grid points from 1, like MATLAB.
BioNet counts compartments from 0, so the middle point is index 10, not 11.
:::

:::erratum page=164
The text gives the grid spacing as 0.5. It is 0.05: 21 points spread over a rod of length 1.
:::

:::book pages=158-164
:::
