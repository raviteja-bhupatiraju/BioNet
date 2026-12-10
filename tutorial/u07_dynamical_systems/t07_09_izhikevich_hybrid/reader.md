# The Izhikevich model as a hybrid dynamical system

## Smooth, then jump {#hybrid}
The unit ends with the [[Izhikevich model]] of Unit 2, in dimensionless form (all quantities scaled to plain numbers, without units):

$$ \dot x_1 = x_1^2 - x_2 + I, \qquad \dot x_2 = a(b x_1 - x_2), \qquad \text{if } x_1 \ge 1:\; x_1 \leftarrow c,\; x_2 \leftarrow x_2 + d $$ {eq=7.59}

The arrow ← means "is set to", as in code: when x₁ reaches 1, x₁ = c and x₂ += d.
It is a [[hybrid system]]: a smooth flow plus a discrete jump, like the [[integrate-and-fire neuron]]. The difference is where the jump happens. The integrate-and-fire neuron jumps at threshold; the Izhikevich neuron climbs over its own threshold smoothly and is reset only at the peak of the spike.

:::quote page=277 words=18
Its advantage over an I/F neuron is that it captures the bifurcation properties of the spike generation mechanism.
:::

Here we use the version with physical units from Unit 2 (**Izhikevich neuron in physical units**, with its regular-spiking parameter set): C V̇ = k(V − V_rest)(V − V_thresh) − U + I and U̇ = a(b(V − V_rest) − U).

## The phase plane {#plane}
In the (V, U) plane the V-nullcline, U = k(V − V_rest)(V − V_thresh) + I, is a **parabola**. The U-nullcline, U = b(V − V_rest), is a **straight line**. For small inputs they cross twice: a stable rest point and a [[saddle]] that acts as the threshold. Start on the rest side of the saddle and you fall back to rest; push past it and you run off into a spike. A spike leaves the plane through V_peak and re-enters at (c, U + d).

## When do the crossings vanish? {#rheobase}
**Math refresher: when does a quadratic have solutions?** The equation Ax² + Bx + C = 0 has real solutions only while its discriminant B² − 4AC is zero or positive.
Graphically: the parabola must still dip down to touch the axis.
Here the crossings of the two nullclines are such solutions, so they vanish when the discriminant turns negative.

Write x = V − V_rest and use the RS values: k = 0.7, V_thresh − V_rest = 20 and b = −2. Then the crossings satisfy 0.7x² − 12x + I = 0. Here B² − 4AC = 144 − 4 × 0.7 × I = 144 − 2.8I. Crossings exist while 144 − 2.8I ≥ 0, that is up to I = 51.4 pA.

At that current the rest point and the saddle merge and disappear: a [[saddle-node bifurcation]]. Just above it, the state passes slowly through the place where the two used to be, so the cell can fire at any low rate: 1 spike per second at 52 pA, 3 per second at 55 pA. That is **type I** excitability, as for a [[type I neuron]].

## Change a and b {#resonator}
Here a and b decide whether the neuron is an **integrator** or a **resonator**, and c and d shape the reset.
An integrator adds up its inputs and fires when the sum is big enough. A resonator responds best to inputs that arrive with the right rhythm, like a pushed swing. Make b positive (+0.5) and the line tilts the other way: now the crossings survive up to about 75 pA, and 55 pA no longer fires.

## Three models, three onsets {#compare}
- **Integrate-and-fire:** a threshold rule; firing can start at any low rate.
- **Izhikevich RS:** a saddle-node bifurcation; firing can start at any low rate (type I).
- **Hodgkin-Huxley and FitzHugh-Nagumo:** a Hopf bifurcation; firing starts suddenly at a finite rate (type II).

## Where to go next {#further}
Four books make good next steps. Boyce and DiPrima cover differential equations, and Wilson brings neuroscience examples. Strogatz treats nonlinear dynamics in general. Izhikevich tells the full story of how neurons start to fire.

:::further
- Boyce WE, DiPrima RC (1997) Elementary Differential Equations and Boundary Value Problems.
- Wilson HR (1999) Spikes, Decisions, and Actions.
- Strogatz SH (1994) Nonlinear Dynamics and Chaos.
- Izhikevich EM (2007) Dynamical Systems in Neuroscience.
:::

For more practice, open the lab lesson *Two neurons, one spring* (`lessons/13_book_ch7_dynamics`).

:::book pages=277-278
Read along: Maida, *Brain Simulation*, §7.5–7.6, pp. 277–278.
:::
