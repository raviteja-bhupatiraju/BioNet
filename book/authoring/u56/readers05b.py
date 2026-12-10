import os
R = "/mnt/c/code/BioNet-tut-u56/tutorial/u05_cables"
READERS = {}

READERS["t05_09_full_cable_solver"] = r"""# A solver for the full cable

## Add leak and input {#add-terms}

The full [[cable equation]] adds two terms to the heat equation: the leak and the injected current.
With real units the [[forward Euler]] update for point $j$ reads

$$ V^{n+1}_j = \delta V^n_{j-1} + (1 - 2\delta - \varphi g_m) V^n_j + \delta V^n_{j+1} + \varphi \, i_{inj,j} $$ {eq=5.81}

with two dimensionless numbers:

$$ \delta = \frac{\Delta t \, a}{2 r_L c_m \Delta x^2}, \qquad \varphi = \frac{\Delta t}{c_m} $$ {eq=5.79}

$\delta$ couples neighbours; $\varphi$ turns a current density into a voltage step.
The book's Table 5.2 collects these constants.

{{widget w_delta_phi}}

## Forward Euler's real limit {#fe-limit}

The middle coefficient must not go below -1 for the zig-zag.
So forward Euler needs $4\delta + \varphi g_m \le 2$.
On the book's grid that allows $\Delta t$ = 0.0062 ms but not 0.00625 ms.

The lab runs both, 24,000 steps each.
At 0.0062 the voltage at $x$ = 0 slopes smoothly away from the input.
At 0.00625 it has turned the wrong way: a zig-zag has grown out of rounding noise.

{{try fe_bad}}

:::optional title=Skip_the_maths
Backward Euler moves the coupling and leak terms to the new time (eqs 5.83-5.87).
Crank-Nicolson splits them half and half (eqs 5.88-5.90).
Both give a three-diagonal system per step, like the heat equation, just with $\delta$ in place of $\eta$.
:::

## Crank-Nicolson's big step {#cn-step}

The book runs Crank-Nicolson with $\Delta t$ = 0.31 ms: $\delta$ = 24.8, fifty times forward Euler's limit.
It reaches the same 7.96 mV in 484 steps.

{{try cn_big_step}}

In Crank-Nicolson the input enters at both time levels, weighted $1 - \theta$ and $\theta$.
For a steady input this changes nothing.
For a brief input it matters, as lesson t05_11 shows.

:::note
The book warns about units here.
$\delta$ and $\varphi g_m$ must come out without units.
BioNet works in um, ms, mV, pA, uF per cm2 and mS per cm2 throughout.
:::

:::book pages=172-176
:::
"""

READERS["t05_10_constant_input"] = r"""# Two steady inputs on a real dendrite

## The book's Fig 5.12, live {#fig-512}

The book now solves lesson t05_04's two-input problem numerically.
The dendrite is 10 mm long, clamped at both ends, with 401 points 25 um apart.
Each input of 100 pA becomes a current density over its compartment's area, $2 \pi a \Delta x$ (eq 5.91).

After 150 ms the profile matches the analytic answer: 9.03 mV under each input and 5.86 mV between them.

{{figure 5.12}}

{{try steady}}

## Time courses {#fig-513}

How long does it take to get there?
The membrane [[time constant]] is 20 ms (eqs 5.92-5.94).
A cable settles more slowly than a single RC circuit, but by about 5 $\tau$, 100 ms, it is within a few percent.

Look at one place, $x$ = +1 mm.
The local input gives 7.96 mV and gets there fast.
The remote input, 2 mm away, gives 1.08 mV and rises slowly.
Distance makes signals smaller and later.

{{figure 5.13}}

{{try time_courses}}

:::erratum page=177
The caption of Fig 5.13 says the cable reaches steady state after 100 sec. It means 100 ms.
:::

## 50 times fewer steps {#cost}

Crank-Nicolson with $\Delta t$ = 0.31 ms took 484 steps.
Forward Euler needs 24,194 steps of 0.0062 ms for the same 150 ms.
The answers agree; the work differs fifty-fold.
The book's Fig 5.20 gives the full algorithm.

:::erratum page=190
The appendix text mixes up some units.
$g_m$ is 0.05 mS per cm2; the text writes 10^1 S per m2.
The compartment area is $2 \pi a \Delta x$ = 314 um2; the text writes 0.314 x 10^-3 um2.
:::

:::book pages=176-178
:::
"""

READERS["t05_11_alpha_input"] = r"""# A brief input spreading along a cable

## A brief input {#brief}

A synapse delivers a short pulse of current, not a steady one.
The book injects an [[alpha function]] current at the middle of a 6 mm dendrite.
It peaks at 0.5 ms and is almost over by 2.5 ms.

In BioNet units the book's input is an alpha current with a 551.8 pA peak and $\tau$ = 0.5 ms.

{{figure 5.14}}

{{try fig514a}}

At the input the voltage peaks at 8.9 mV at 1.1 ms.
One millimetre away it starts to move after about 1.6 ms and peaks near 7 ms at only 1 mV.
Two millimetres away it is still rising at 10 ms.

:::note
The book's figure labels its three curves 0, 1 and 2 mm.
The labels sit beside the curves, not on their peaks.
:::

## Spreading out {#spread}

Snapshots of the whole cable tell the same story in space.
At 2.5 ms the profile is a tall, narrow hill of about 6 mV.
At 10 ms it is low and wide, about 1.6 mV in the middle.
The membrane capacitance holds the charge and releases it slowly, so the voltage outlasts the current.

{{try fig514b}}

## The step must follow the input {#step}

A step of 0.31 ms was fine for steady inputs.
For an input that rises and falls within 2 ms it is too coarse.
The peak comes out 3% low.
The book's appendix uses 0.05 ms and evaluates the input at both time levels (Fig 5.21).

{{try big_step}}

:::book pages=178-179
:::
"""

READERS["t05_12_ap_propagation"] = r"""# The action potential travels

## Add the channels {#active-cable}

Put the [[Hodgkin-Huxley model]] currents into every compartment of the cable.
Each point gets its own [[gating variable]]s $m$, $h$ and $n$.
The membrane current splits into a part proportional to $V$ and a rest:

$$ i_m = \sigma_1 V - \sigma_2, \quad \sigma_1 = \bar{g}_{Na} m^3 h + \bar{g}_K n^4 + g_L $$ {eq=5.101}

$\sigma_1$ and $\sigma_2$ change every step, so the matrices must be rebuilt every step.
The book updates the gates half a step out of phase with the voltage. BioNet does the same.

{{figure 5.15}}

:::optional title=Skip_the_maths
The book derives forward Euler (eqs 5.98-5.107), backward Euler (eqs 5.108-5.112) and Crank-Nicolson (eqs 5.113-5.115) for the active cable.
The algorithm needs seven changes to the passive one (pp. 183-184): rates, gates, $\sigma$ vectors, and fresh matrices each step.
Its listings are Figs 5.22-5.24.
:::

## A sanity check {#decouple}

Set the coupling to zero and the cable falls apart into separate patches.
Each one behaves like Chapter 4's single compartment.
The book suggests this as a test of any active-cable code.

{{try decouple}}

## Head-on collision {#collision}

On the 4 mm axon the spike travels at 0.47 mm per ms with a constant shape.
Its peak is about 38 mV everywhere, and behind it the voltage undershoots to about -76 mV.

Two spikes started at both ends meet in the middle and annihilate.
Behind each spike the sodium channels are inactivated, so the membrane is refractory.

{{figure 5.16}}

{{figure 5.17}}

{{try annihilation}}

:::erratum page=186
The book reads the speed as about 1 mm per 2.5 ms. That is the arrival time at 1 mm, start-up included.
Between 0.5 and 1.5 mm the spike moves at 0.47 mm per ms.
:::

:::erratum page=195
The book starts its spikes by changing the end rows of its matrices.
This course kicks the end compartments with short current pulses instead; the speed is the same.
The text also says $\delta$ needs a factor 1000 for the units to cancel. With the code's units the factor is 10.
:::

## Robust to the step {#robust}

The spike's upstroke takes about 0.5 ms.
A step of 0.1 ms still resolves it: the speed changes by 2%.

A thicker axon conducts faster, roughly with the square root of the radius.
That result comes from standard cable theory; the book does not derive it.

{{try thicker_faster}}

:::book pages=179-186
:::
"""

READERS["t05_13_tridiagonal"] = r"""# Under the hood: tridiagonal solvers

## Only three diagonals {#three}

Every implicit cable step solves $A x = r$, where $A$ has entries only on its main diagonal and the two beside it.
This is a [[tridiagonal system]] (eq 5.116).
Most entries are zero, and that makes it cheap.

## The Thomas algorithm {#thomas}

The Thomas algorithm solves it in two sweeps (book Figs 5.25-5.26).

1. Down: use each row to remove the entry below the diagonal in the next row. The matrix becomes upper triangular.
2. Up: the last row has one unknown. Solve it, then work back to the top, one row at a time.

{{widget w_thomas}}

:::optional title=Skip_the_maths
After the downward sweep each row reads $x_i + c'_i x_{i+1} = r'_i$, with

$$ c'_i = \frac{c_i}{b_i - a_i c'_{i-1}}, \qquad r'_i = \frac{r_i - a_i r'_{i-1}}{b_i - a_i c'_{i-1}} $$ {eq=5.124}

Then $x_n = r'_n$ and $x_i = r'_i - c'_i x_{i+1}$ going up.
:::

## How the cost grows {#big-o}

The Thomas algorithm does a fixed amount of work per row: it costs O(n) time and memory.
Gaussian elimination on a full matrix costs about $n^3$.
The book compares counts such as $100 n + 20 n^2$ with $n^3$ (eqs 5.129-5.130); for large $n$ the cube always wins.

{{widget w_big_o}}

## Why it is safe {#dominance}

Elimination divides by diagonal entries, and rounding errors could build up.
They do not here, because the matrix is diagonally dominant (eq 5.131): each diagonal entry is at least as big as the rest of its row.
For backward Euler the diagonal is $1 + 2\eta$ against two off-diagonals of $\eta$.

{{try huge_step}}

## Reading the book's code {#code}

The appendices give the Crank-Nicolson solver in Python (Fig 5.18) and MATLAB (Fig 5.19), and pseudocode for the later examples (Figs 5.20-5.24).

{{figure 5.18}}

:::erratum page=188
In the Python listing of Fig 5.18, `A[20, 20]` is set to `-2*eta*theta`.
It should be 1, as in the MATLAB version, so that the right end stays clamped.
:::

The book's summary looks ahead: an object-oriented design, and graphics cards that update all gates at once.
On such hardware the sequential solve becomes the bottleneck.

:::further
- Gerstner W, Kistler WM (2002) Spiking Neuron Models.
- Morton KW, Mayers DF (2005) Numerical Solution of Partial Differential Equations.
- Mascagni MV, Sherman AS (1998) Numerical methods for neuronal modeling.
:::

:::book pages=186-202
:::
"""


def write():
    for k, v in READERS.items():
        with open(os.path.join(R, k, "reader.md"), "w") as f:
            f.write(v.lstrip("\n"))


if __name__ == "__main__":
    write()
