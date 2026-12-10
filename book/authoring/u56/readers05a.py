import os
R = "/mnt/c/code/BioNet-tut-u56/tutorial/u05_cables"
READERS = {}

READERS["t05_01_why_cables"] = r"""# Why a neuron is not a point

## A burning fuse {#fuse}

Every neuron so far was a point with one [[voltage]].
Real [[axon]]s and [[dendrite]]s are long, thin tubes.
The voltage can differ from one end to the other.

The book opens Chapter 5 with two pictures of a travelling [[spike]].
One is a lit fuse. The other is a row of falling dominoes.
Each piece of membrane is pushed over by its neighbour, then pushes the next.

Your first lab: a squid-type axon, 4 mm long and 1 um in radius.
It is cut into 101 short pieces of 40 um.
Each piece has the [[Hodgkin-Huxley model]] channels of Unit 4.
A brief kick at the left end starts one spike.

{{try predict_arrival}}

## Watching it travel {#travel}

The heat map shows position across and time down.
A travelling spike is a slanted stripe.
The steeper the stripe, the slower the spike.

On this axon the spike covers 1 mm in about 2.1 ms: 0.47 mm per ms.
That is about half a metre per second, a slow walk.

{{try travels}}

## Space and time {#pde}

The voltage now depends on where you look and when.
An equation in two variables like this is a partial [[differential equation]].
The book turns it into many small ordinary equations, one per piece.
Lessons t05_02 to t05_09 build that recipe.
Lesson t05_12 then puts the channels back.

## The delay shortcut {#delay}

Large network models skip the cable.
They give each connection a fixed delay instead.
BioNet's projections do the same: each has a `delay_ms`.
The delay is the travel time of a spike that this unit shows in full.

{{try delay_value}}

:::note
The book models the axon as one-dimensional: a thin tube with voltage varying only along its length.
That is a good approximation when the tube is much longer than it is wide.
:::

:::book pages=145-146
:::
"""

READERS["t05_02_cable_equation"] = r"""# Building the cable equation from slices

## Cut it into slices {#slices}

Picture the dendrite cut into thin slices.
Each slice has a patch of membrane: a capacitor and a leak in parallel.
That is the [[RC circuit]] of Unit 2.
Neighbouring slices are joined through the salty core, which has a [[resistance]].

{{figure 5.1}}

{{widget w_slices}}

## Four steps to the cable equation {#four-steps}

The book derives the [[cable equation]] in four steps (pp. 148-150).

1. [[Ohm's law]] along the core gives the current from one slice to the next.
2. [[Kirchhoff's laws]] at each slice balance that current against the membrane current.
3. Everything is written per unit length.
4. The slices shrink to zero thickness.

:::optional title=Skip_the_maths
The result, with voltage measured from rest:

$$ c_m \frac{\partial V}{\partial t} = \frac{a}{2 r_L} \frac{\partial^2 V}{\partial x^2} - g_m V + i_{inj} $$ {eq=5.13}

The left side charges the membrane.
The first term on the right is current arriving from the neighbours.
The second is the leak; the last is injected current.
The second derivative measures curvature: a voltage bump that is higher than its surroundings loses current to them.
:::

The injected current carries a minus sign in the book's derivation.
By convention, current flowing into the cell is negative.
An electrode pushing charge in acts like an inward current.

## A slice on its own {#isolated}

Drop the neighbour term and what is left is $c_m \, dV/dt = -g_m V + i_{inj}$.
That is the RC equation of Chapter 2 (the book's eq 5.2).
The lab has a population `slice` with exactly one compartment to show it.
It charges with the familiar curve: 63% after one [[time constant]] of 20 ms.

{{try isolated_rc}}

## Joined slices share {#coupled}

The same current into the middle of the joined cable gives only about 19 mV.
Most of it flows sideways into the neighbours and leaks out along the way.

{{try coupled}}

## Per area and per length {#units}

Membrane values come per square centimetre: $r_m$ in ohm cm2 and $c_m$ in uF per cm2.
The core comes per centimetre of length: $r_L$ in ohm cm.
A cylinder of radius $a$ has $2 \pi a$ of membrane per unit length and a core cross-section of $\pi a^2$.

BioNet's cable takes the leak as a conductance, `gL`, in mS per cm2.
Conversion: $g_L = 1000 / r_m$ with $r_m$ in ohm cm2 (book eqs 5.22-5.24).
The book's squid value $r_m$ = 3.34 kilo-ohm cm2 is $g_L$ = 0.3 mS per cm2.
A typical $r_L$ for a mammal is 100 to 200 ohm cm.

{{widget w_cable_units}}

:::book pages=146-152
:::
"""

READERS["t05_03_length_constant"] = r"""# τ and λ: the two constants of a cable

## Two numbers describe a cable {#two-constants}

Two combinations of the cable's properties tell you almost everything.
The [[time constant]] says how fast the membrane charges:

$$ \tau = r_m c_m $$ {eq=5.26}

The [[length constant]] says how far a steady voltage spreads:

$$ \lambda = \sqrt{\frac{a \, r_m}{2 r_L}} $$ {eq=5.27}

For the book's thin dendrite ($a$ = 2 um, $r_m$ = 20,000 ohm cm2, $r_L$ = 200 ohm cm), $\tau$ = 20 ms and $\lambda$ = 1 mm.
A thicker or better-insulated cable has a longer $\lambda$.
The radius does not change $\tau$ at all.

{{widget w_lambda}}

## Exponential decay {#decay}

Inject a steady current at one point of a long cable.
Once everything has settled, the voltage falls off on both sides:

$$ V(x) = V_{peak} \, e^{-|x|/\lambda} $$ {eq=5.32}

That is [[exponential decay]] in space.
One $\lambda$ away 37% remains, two $\lambda$ 14%, three $\lambda$ 5%.

{{figure 5.2}}

{{try exp_decay}}

:::note
The lab cable is 10 mm long and clamped at 0 mV at both ends.
Five $\lambda$ out, the clamps lower the voltage at 3 mm from 5.0% to 4.9% of the peak. That is the only trace of them.
:::

## Input resistance {#vpeak}

How large is the peak? One $\lambda$ of membrane has the resistance $R_\lambda = r_m / (2 \pi a \lambda)$: 159 megaohm here.
The current flows out both ways, so the input sees half of it:

$$ V_{peak} = \frac{I \, R_\lambda}{2} $$ {eq=5.33}

So 0.25 nA gives 20 mV.

:::optional title=Skip_the_maths
Why half? To the left and to the right the cable looks the same.
Each side carries half the current through one $R_\lambda$.
Two equal resistors in parallel make half the resistance.
:::

## Short or long? {#electrotonic}

Divide a neurite's length by $\lambda$ to get its [[electrotonic length]].
Axons are 10 to 100 $\lambda$ long, so a steady signal dies long before the end.
That is why axons need spikes.
Many dendritic branches are under one $\lambda$, so their tips still feel the soma.

{{try electrotonic_check}}

:::book pages=152-155
:::
"""

READERS["t05_04_superposition"] = r"""# Adding inputs: superposition on a passive cable

## Two inputs {#two-inputs}

A passive cable is linear.
Double the input and every voltage doubles.
Add two inputs and their responses add.
This is [[superposition]].

The book's Fig 5.3 puts 0.1 nA at $x$ = -1 mm and another at $x$ = +1 mm.
Each alone makes 7.96 mV under itself and $7.96 \, e^{-2}$ = 1.08 mV under the other.
Together they make 9.03 mV under each input and 5.86 mV halfway between.

$$ V(x) = V_{peak} \left( e^{-|x+1|/\lambda} + e^{-|x-1|/\lambda} \right) $$ {eq=5.37}

{{figure 5.3}}

{{try superposition}}

## Building blocks {#green}

Because the responses add, any steady input pattern is a sum of point inputs.
The response to one point input is the building block, called a Green's function.
Adding up many building blocks is a convolution (book eqs 5.35-5.36).

## A spread-out input {#uniform}

The book's Fig 5.4 spreads the current evenly over the middle 2 mm.
Inside that stretch the voltage is an upside-down hyperbolic cosine.
Outside, it decays exponentially as usual.
The middle reaches

$$ V(0) = \frac{i \, r_m}{2 \pi a} \left( 1 - e^{-1} \right) = 10.06 \text{ mV} $$ {eq=5.43}

for a current of $10^{-10}$ A per mm.

{{figure 5.4}}

:::erratum page=157
The units of the input current for Fig 5.4 are muddled in the book.
The figure's values come from $10^{-10}$ A per mm of cable, which is 0.1 pA per um.
:::

{{try uniform}}

## When superposition breaks {#limits}

Real synapses open a [[conductance]], not a fixed current.
Their current, $G (E - V)$, shrinks as the voltage rises.
Active channels are even less linear.
So in a real neuron inputs do not simply add.
Current inputs on a passive cable are still useful: they have exact answers to test solvers against.

## Measure in lambda and tau {#dimensionless}

:::optional title=Skip_the_maths
Write distance as $\hat{x} = x / \lambda$ and time as $\hat{t} = t / \tau$.
The cable equation becomes the same for every passive cable:

$$ \frac{\partial V}{\partial \hat{t}} = \frac{\partial^2 V}{\partial \hat{x}^2} - V + r_m i $$ {eq=5.48}

The book marks this section "Unfinished" and stops here.
Nothing in it needs checking; the idea is the point.
:::

:::book pages=155-158
:::
"""

READERS["t05_05_fe_heat"] = r"""# Forward Euler on a grid

## The test problem {#pc-problem}

To learn the numerics, the book strips the [[cable equation]] down to its core:

$$ \frac{\partial V}{\partial t} = \frac{\partial^2 V}{\partial x^2} $$ {eq=5.49}

This is the heat equation.
The rod runs from 0 to 1. Its ends are held at 0, a Dirichlet [[boundary condition]].
It starts as a triangle with a peak of 0.5 (eq 5.50).
All numbers are dimensionless.

The true solution sinks to 0. Charge leaks out through the clamped ends.

## Curvature from three points {#stencil}

Lay a grid of 21 points over the rod, $\Delta x$ = 0.05 apart.
The curvature at point $j$ is approximated from its two neighbours:

$$ \frac{\partial^2 V}{\partial x^2} \approx \frac{V_{j+1} - 2 V_j + V_{j-1}}{\Delta x^2} $$ {eq=5.53}

[[Forward Euler]] then moves each point by $\Delta t$ times its curvature.
A point above its neighbours' average goes down; one below goes up.

{{figure 5.6}}

{{widget w_stencil}}

## Running it {#fe-run}

With $\Delta t$ = 0.0012 the triangle rounds off and sinks.
Its tip is 0.35 after 15 steps and 0.25 after 40.

{{figure 5.5}}

{{try fe_run}}

## One matrix multiply per step {#matrix}

All the point updates together are one matrix product:

$$ V^{n+1} = D \, V^n $$ {eq=5.61}

$D$ has $1 - 2\eta$ on its diagonal and $\eta$ beside it, where the mesh ratio is

$$ \eta = \frac{\Delta t}{\Delta x^2} $$ {eq=5.58}

Here $\eta$ = 0.0012 / 0.0025 = 0.48.
The first and last rows just copy the clamped end values.

{{widget w_matrix}}

{{figure 5.7}}

:::note
The book's pseudocode (Fig 5.7) counts grid points from 1, like MATLAB.
BioNet counts compartments from 0, so the middle point is index 10, not 11.
:::

:::erratum page=164
The text gives the grid spacing as 0.5. It is 0.05: 21 points spread over a rod of length 1.
:::

:::book pages=158-164
:::
"""

READERS["t05_06_stability"] = r"""# When simulations explode: conditional stability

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

{{widget w_stability}}

:::optional title=Skip_the_maths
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
The book's Fig 5.8 shows the two grids.

{{figure 5.8}}

{{try fine_stable}}

:::book pages=165-165
:::
"""

READERS["t05_07_backward_euler"] = r"""# Backward Euler: stable at any step

## Use the future {#implicit}

[[Backward Euler]] evaluates the curvature at the new time instead of the old one.
The unknown new values then appear on both sides:

$$ -\eta V^{n+1}_{j-1} + (1 + 2\eta) V^{n+1}_j - \eta V^{n+1}_{j+1} = V^n_j $$ {eq=5.65}

All points together form a linear system, $A V^{n+1} = V^n$.
Each step solves it instead of just multiplying.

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

Never compute the inverse matrix: it is slow and loses accuracy.
Solve the system instead.
For matrices with only three diagonals this takes time proportional to the number of points.
Lesson t05_13 shows how.

The book's Fig 5.9 does this with MATLAB's backslash operator.

:::book pages=166-168
:::
"""

READERS["t05_08_cn_boundaries"] = r"""# Crank-Nicolson and sealed ends

## Mix the two {#theta}

Average the forward and the backward update, with weight $\theta$ on the new time:

$$ A V^{n+1} = D V^n, \quad A = I - \theta \eta L, \quad D = I + (1 - \theta) \eta L $$ {eq=5.73}

Here $L$ stands for the three-point curvature pattern.
$\theta$ = 0 is forward Euler, $\theta$ = 1 is backward Euler.
$\theta$ = 1/2 is [[Crank-Nicolson]].

{{widget w_theta}}

{{try theta_hunt}}

## A sealed end {#sealed}

Real dendrite tips are sealed: no current leaves through the end.
So the slope of the voltage there is zero.

The naive way uses a one-sided difference at the end (eq 5.74). It is less accurate.
The better trick pretends there is a ghost point beyond the end, equal to the point just inside (eq 5.75).
In the matrix, the off-diagonal entry of the end row doubles.

{{widget w_ghost}}

{{figure 5.11}}

{{try cn_sealed}}

The lab rod is sealed on the left and clamped on the right.
The left end flattens and holds its charge longest.
At $\Delta t$ = 0.0025, twice the forward-Euler limit, Crank-Nicolson stays calm (Fig 5.10b).

{{figure 5.10}}

## Measuring the order {#orders}

The book's Table 5.1 compares the solvers.
Forward and backward Euler are first order: halve $\Delta t$, halve the error.
Crank-Nicolson is second order: halve $\Delta t$, quarter the error.

The lab measures it against the exact answer, 0.225152 at $t$ = 0.06:

- Step 0.0012: forward Euler -0.00083, backward Euler +0.00085, Crank-Nicolson -0.0000027.
- Step 0.0006: forward Euler -0.00043, backward Euler +0.00043, Crank-Nicolson -0.00000068.

{{try orders_b}}

## Quality of solvers {#quality}

The book lists what makes a solver good (pp. 170-172).
Consistency: the grid equations approach the true equation as the steps shrink.
Order: how fast the error shrinks.
Graceful degradation: big steps give rough answers, not explosions.

A problem is stiff when it has very different time scales at once, like a spike's fast rise and slow recovery.
Stable methods let you take steps sized for the slow part.

:::note
Crank-Nicolson is not perfect.
With huge steps it rings near sharp corners: try the `cn_wiggles` step at $\eta$ = 10.
The book does not discuss this.
:::

{{try cn_wiggles}}

The book's Python and MATLAB versions of this solver are in its Figs 5.18 and 5.19 (lesson t05_13).

:::book pages=168-172
:::
"""


def write():
    for k, v in READERS.items():
        with open(os.path.join(R, k, "reader.md"), "w") as f:
            f.write(v.lstrip("\n"))


if __name__ == "__main__":
    write()
