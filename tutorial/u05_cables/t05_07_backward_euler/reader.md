# Backward Euler: stable at any step

## Use the future {#implicit}

[[Backward Euler]] evaluates the curvature at the new time instead of the old one.
The unknown new values then appear on both sides:

$$ -\eta V^{n+1}_{j-1} + (1 + 2\eta) V^{n+1}_j - \eta V^{n+1}_{j+1} = V^n_j $$ {eq=5.65}

All points together form a linear system, $A V^{n+1} = V^n$.
Each step solves it instead of just multiplying.

**Math refresher: explicit versus implicit.** Forward Euler is *explicit*: the new value is a formula in old, known values, like `new = f(old)`.
Backward Euler is *implicit*: the new values appear inside the formula, like solving `new = old + dt * rate(new)` for `new`.
For a linear rate that is a set of linear equations, one per grid point, all solved together.

A one-point toy shows why this helps. Suppose a point only decays: forward Euler gives $V^{n+1} = (1 - 2\eta)\,V^n$, backward Euler $V^{n+1} = V^n / (1 + 2\eta)$.
The forward factor drops below $-1$ once $\eta > 1$, and the value explodes.
The backward factor stays between 0 and 1 for every $\eta$: it always shrinks, never flips.

{{widget w_matrix}}

{{figure 5.9}}

## Always stable {#stable}

Backward Euler damps every wiggle, whatever the step.
In the lab it takes steps of 0.01 ($\eta$ = 4) and stays smooth and positive.
Forward Euler, on the same rod and step, explodes within five steps.

{{try be_stable}}

## But is it right? {#accuracy}

The exact answer of the 21-point rod at $t$ = 0.048 is 0.2538.
Backward Euler gives 0.2547 with $\Delta t$ = 0.0012 and 0.2625 with $\Delta t$ = 0.012.
Ten times the step, ten times the error.
It is calm but wrong in the third digit: big steps over-damp.

{{try accurate_big}}

:::note
The "exact answer" here is the exact solution of the 21 grid equations in continuous time.
It isolates the error of the time stepping from the error of the grid.
:::

## Solve, do not invert {#solve}

Never compute the inverse matrix $A^{-1}$ (the matrix that undoes $A$): it is slow and loses accuracy.
Solve the system instead.
For matrices with only three diagonals this takes time proportional to the number of points.
Lesson 5.13 shows how.

Fig. 5.9 does this with MATLAB's backslash operator.

:::book pages=166-168
:::
