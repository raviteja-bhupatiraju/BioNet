# Two steady inputs on a real dendrite

## Two inputs, live {#fig-512}

Now solve lesson 5.4's two-input problem numerically.
The dendrite is 10 mm long, clamped at both ends, with 401 points 25 um apart.
Each input of 100 pA becomes a current density over its compartment's area, $2 \pi a \Delta x$.

After 150 ms the profile matches the analytic answer: 9.03 mV under each input and 5.86 mV between them.

{{figure 5.12}}

{{try steady}}

## Time courses {#fig-513}

How long does it take to get there?
The membrane [[time constant]] is 20 ms.
A cable settles more slowly than a single RC circuit, but by about 5 $\tau$, 100 ms, it is within a few percent.
For a single RC circuit $e^{-5} \approx 0.007$, so less than 1% of the gap is left after 5 $\tau$.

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
Forward Euler needs 24,194 steps of 0.0062 ms for the same 150 ms (150 / 0.0062).
The answers agree; the work differs fifty-fold.
Each step is one tridiagonal solve, the topic of lesson 5.13.

:::erratum page=190
The appendix text mixes up some units.
$g_m$ is 0.05 mS per cm2; the text writes 10^1 S per m2.
The compartment area is $2 \pi a \Delta x$ = 314 um2; the text writes 0.314 x 10^-3 um2.
:::

:::book pages=176-178
:::
