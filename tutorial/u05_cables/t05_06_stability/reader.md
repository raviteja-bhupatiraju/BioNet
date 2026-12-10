# When simulations explode: conditional stability

## A cliff in step size {#cliff}

[[Forward Euler]] worked at $\Delta t$ = 0.0012.
At 0.0013, only 8% more, it fails completely.
After 80 steps the middle sits above the starting peak and its neighbour below zero.
The true solution never does either.

{{figure 5.5}}

{{try unstable}}

## Overshooting {#why}

Look at the shortest wiggle the grid can hold: up, down, up, down.
Forward Euler multiplies it by about $1 - 4\eta$ every step.
When $\eta$ is above 1/2, that factor is below -1.
The wiggle flips sign and grows. That is the zig-zag.
Worked numbers: at $\eta$ = 0.48 the factor is $1 - 1.92 = -0.92$, so the wiggle flips but shrinks by 8% a step.
At $\eta$ = 0.52 it is $-1.08$: the wiggle flips and grows by 8% a step.
After 80 steps that is $1.08^{80} \approx 470$ times bigger.

{{widget w_stability}}

:::optional title=Skip_the_maths
Any profile on the grid can be written as a sum of sine waves (a Fourier sum).
The wavenumber $k$ says how fast a wave wiggles: large $k$ means short waves.
Forward Euler treats each wave separately and multiplies it by a fixed factor each step.
For a wiggle with wavenumber $k$, the amplification per step is $1 - 4\eta \sin^2(k \Delta x / 2)$.
Its size stays at most 1 for every $k$ only when

$$ \eta = \frac{\Delta t}{\Delta x^2} \le \frac{1}{2} $$ {eq=5.62}

This is conditional [[stability]]: stable only under a condition on the step.
:::

## Finding the edge {#edge}

With $\Delta x$ = 0.05 the condition gives $\Delta t \le$ 0.00125.
The lesson scans seven step sizes and finds the cliff exactly there.

{{try find_limit}}

## Finer grid, more work {#cost}

Halve $\Delta x$ for more accuracy and $\Delta t$ must shrink by 4 to stay stable.
Twice the points times four times the steps is 8 times the work.
Fig. 5.8 shows the two grids.

{{figure 5.8}}

{{try fine_stable}}

:::book pages=165-165
:::
