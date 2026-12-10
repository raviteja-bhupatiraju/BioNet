# The compartment equation

## Values at centres {#centres}

Shift Unit 5's grid by half a step.
Now each grid point is the centre of a short cylinder, and the cylinders tile the cable end to end.
Each cylinder is a [[compartment]] with one voltage.

{{figure 6.4}}

{{widget w_compartment_grid}}

## The coupling conductance {#coupling}

Neighbouring compartments are joined by the core, the conducting inside of the cable.
The [[coupling conductance]] says how easily current flows from one compartment to the next.
For compartment $\mu$ with neighbour $\mu'$, the coupling per unit area of $\mu$ is

$$ g_{\mu,\mu'} = \frac{a_\mu a_{\mu'}^2}{r_L L_\mu \left( a_{\mu'}^2 L_\mu + a_\mu^2 L_{\mu'} \right)} $$ {eq=6.11}

It looks fierce, but the message is simple.
Thicker compartments couple more strongly: wider pipes carry more current.
Longer ones couple more weakly: current must travel further between centres.
For equal compartments it simplifies to $a / (2 r_L L^2)$.
With $a$ = 1 um, $L$ = 40 um and $r_L$ = 100 ohm cm it is 31.25 mS per cm2.

{{figure 6.5}}

{{widget w_coupling}}

Note that $g_{\mu,\mu'}$ differs from $g_{\mu',\mu}$ when the compartments differ in size.
That looks like a mistake but is not.
The conductance $G$ between the two is symmetric.
Per square centimetre, though, the smaller compartment feels the same current more strongly.

:::erratum page=214
The book calls this quantity a "resistance density". It is a conductance density, in mS per cm2.
:::

:::optional title=Skip_the_maths
Each compartment then obeys an [[RC circuit]] equation plus one coupling term per neighbour.
The [[Crank-Nicolson]] version gives a [[tridiagonal system]] again, with $\varphi_\mu g_{\mu,\mu'}$ in place of $\delta$.
:::

:::erratum page=213
Equation 6.24 writes $g_{\mu,\mu+1}$ where the membrane conductance $g_m$ is meant.
:::

## Same as the grid {#same}

Equal compartments are the grid of Unit 5.
The lab builds the 6 mm cable once as one segment and once from three segments.
The two agree to the last digit and reproduce lesson 5.11's result: 8.93 mV at the input.
The pseudocode of Fig. 6.19 regenerates the same result.

{{figure 6.19}}

{{try equals_grid}}

:::erratum page=239
The cable of the Fig 6.19 listing has 241 compartments of 25 um: 6.025 mm, not the 5 mm the text suggests.
:::

## Thick meets thin {#junction}

The coupling between unequal compartments depends on both their radii and their lengths.
It quotes $r_L$ = 34.5 ohm cm for squid and about 200 ohm cm for mammals.

The lab joins a 2 um cable to a 1 um cable and injects 100 pA at the join.
The voltage is continuous across the join.
It falls to 37% after 1 mm on the thick side, but after only 0.71 mm on the thin side. Those distances are the two cables' length constants: λ grows with the square root of the radius, and √(1/2) ≈ 0.71.

{{try thick_thin}}

:::book pages=238-240
:::

:::book pages=208-214
:::
