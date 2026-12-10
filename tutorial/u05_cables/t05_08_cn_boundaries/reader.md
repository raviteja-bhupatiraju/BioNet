# Crank-Nicolson and sealed ends

## Mix the two {#theta}

Average the forward and the backward update, with weight $\theta$ on the new time:

$$ A V^{n+1} = D V^n, \quad A = I - \theta \eta L, \quad D = I + (1 - \theta) \eta L $$ {eq=5.73}

Here $L$ stands for the three-point curvature pattern, and $I$ is the identity matrix (1 on the diagonal, 0 elsewhere: it leaves a vector unchanged).
In words: the new values are found using a $\theta$ share of the future curvature and a $1 - \theta$ share of the present one.
$\theta$ = 0 is forward Euler, $\theta$ = 1 is backward Euler.
$\theta$ = 1/2 is [[Crank-Nicolson]].

{{widget w_theta}}

{{try theta_hunt}}

## A sealed end {#sealed}

Real dendrite tips are sealed: no current leaves through the end.
So the slope of the voltage there is zero.

The naive way uses a one-sided difference at the end. It is less accurate.
The better trick pretends there is a ghost point beyond the end, equal to the point just inside.
In the matrix, the off-diagonal entry of the end row doubles.
Why? At end point 0 the stencil needs $V_{-1}$, which does not exist. Set it equal to $V_1$.
Then $V_{-1} - 2V_0 + V_1$ becomes $2V_1 - 2V_0$: the inside neighbour counts twice.

{{widget w_ghost}}

{{figure 5.11}}

{{try cn_sealed}}

The lab rod is sealed on the left and clamped on the right.
The left end flattens and holds its charge longest.
At $\Delta t$ = 0.0025, twice the forward-Euler limit, Crank-Nicolson stays calm (Fig. 5.10).

{{figure 5.10}}

## Measuring the order {#orders}

A table of errors compares the solvers.
Forward and backward Euler are first order: halve $\Delta t$, halve the error.
Crank-Nicolson is centred in time, half old and half new, so its errors cancel better.
Crank-Nicolson is second order: halve $\Delta t$, quarter the error.

The lab measures it against the exact answer, 0.225152 at $t$ = 0.06:

- Step 0.0012: forward Euler -0.00083, backward Euler +0.00085, Crank-Nicolson -0.0000027.
- Step 0.0006: forward Euler -0.00043, backward Euler +0.00043, Crank-Nicolson -0.00000068.

{{try orders_b}}

## Quality of solvers {#quality}

Three things make a solver good.
Consistency: the grid equations approach the true equation as the steps shrink.
Order: how fast the error shrinks.
Graceful degradation: big steps give rough answers, not explosions.

A problem is stiff when it has very different time scales at once, like a spike's fast rise and slow recovery.
Stable methods let you take steps sized for the slow part.

:::note
Crank-Nicolson is not perfect.
With huge steps it rings near sharp corners: try the `cn_wiggles` step at $\eta$ = 10.
This is easy to overlook.
:::

{{try cn_wiggles}}

Python and MATLAB versions of this solver are in lesson 5.13.

:::book pages=168-172
:::
