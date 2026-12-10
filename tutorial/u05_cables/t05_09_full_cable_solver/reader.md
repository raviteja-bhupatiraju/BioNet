# A solver for the full cable

## Add leak and input {#add-terms}

The full [[cable equation]] adds two terms to the heat equation: the leak and the injected current.
With real units the [[forward Euler]] update for point $j$ reads

$$ V^{n+1}_j = \delta V^n_{j-1} + (1 - 2\delta - \varphi g_m) V^n_j + \delta V^n_{j+1} + \varphi \, i_{inj,j} $$ {eq=5.81}

with two dimensionless numbers:

$$ \delta = \frac{\Delta t \, a}{2 r_L c_m \Delta x^2}, \qquad \varphi = \frac{\Delta t}{c_m} $$ {eq=5.79}

Read it as the rod update of lesson 5.5 with two extras.
The leak takes a share $\varphi g_m$ of the point's own voltage away each step.
The input adds $\varphi \, i_{inj,j}$ on top.
$\delta$ couples neighbours, like $\eta$ did; $\varphi$ turns a current density (current per cm2 of membrane) into a voltage step.
The widget below collects these constants.

{{widget w_delta_phi}}

## Forward Euler's real limit {#fe-limit}

Think of the zig-zag of lesson 5.6 again: up, down, up, down.
For it, both neighbours push the opposite way, so each step multiplies it by $1 - 4\delta - \varphi g_m$.
That factor must not go below -1.
So forward Euler needs $4\delta + \varphi g_m \le 2$.
On the course's grid that allows $\Delta t$ = 0.0062 ms but not 0.00625 ms.

The lab runs both, 24,000 steps each.
At 0.0062 the voltage at $x$ = 0 slopes smoothly away from the input.
At 0.00625 it has turned the wrong way: a zig-zag has grown out of rounding noise.

{{try fe_bad}}

:::optional title=Skip_the_maths
Backward Euler moves the coupling and leak terms to the new time.
Crank-Nicolson splits them half and half.
Both give a three-diagonal system per step, like the heat equation, just with $\delta$ in place of $\eta$.
:::

## Crank-Nicolson's big step {#cn-step}

Lesson 5.10 runs Crank-Nicolson with $\Delta t$ = 0.31 ms: $\delta$ = 24.8, fifty times forward Euler's limit.
It reaches the same 7.96 mV in 484 steps.

{{try cn_big_step}}

In Crank-Nicolson the input enters at both time levels, weighted $1 - \theta$ and $\theta$.
For a steady input this changes nothing.
For a brief input it matters, as lesson 5.11 shows.

:::note
Watch the units here.
$\delta$ and $\varphi g_m$ must come out without units.
BioNet works in um, ms, mV, pA, uF per cm2 and mS per cm2 throughout.
:::

:::book pages=172-176
:::
