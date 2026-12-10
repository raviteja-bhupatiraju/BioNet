# τ and λ: the two constants of a cable

## Two numbers describe a cable {#two-constants}

Two combinations of the cable's properties tell you almost everything.
The [[time constant]] says how fast the membrane charges:

$$ \tau = r_m c_m $$ {eq=5.26}

The [[length constant]] says how far a steady voltage spreads:

$$ \lambda = \sqrt{\frac{a \, r_m}{2 r_L}} $$ {eq=5.27}

For the course's thin dendrite ($a$ = 2 um, $r_m$ = 20,000 ohm cm2, $r_L$ = 200 ohm cm), $\tau$ = 20 ms and $\lambda$ = 1 mm.
In words: a fat core (large $a$) and a tight membrane (large $r_m$) let current travel far before it leaks out; a resistive core (large $r_L$) stops it sooner.
The square root means you must quadruple the radius to double $\lambda$.
A thicker or better-insulated cable has a longer $\lambda$.
The radius does not change $\tau$ at all.

{{widget w_lambda}}

## Exponential decay {#decay}

Inject a steady current at one point of a long cable.
Once everything has settled, the voltage falls off on both sides:

$$ V(x) = V_{peak} \, e^{-|x|/\lambda} $$ {eq=5.32}

That is [[exponential decay]] in space. $|x|$ is the distance from the input, on either side.
Because it falls off both ways, this profile is called a double exponential.

**Math refresher: $e^{-x}$.** The number $e \approx 2.718$ is the natural base.
$e^{-x}$ starts at 1 when $x = 0$ and loses the same fraction for every equal step in $x$.
Each step of one $\lambda$ multiplies the voltage by $1/e \approx 0.37$.
So one $\lambda$ away 37% remains, two $\lambda$ 14% ($0.37^2$), three $\lambda$ 5% ($0.37^3$).
Worked number: a 20 mV peak leaves $20 \times 0.37 = 7.4$ mV one $\lambda$ away.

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

A neurite is any branch of a neuron: an axon or a dendrite.
Divide a neurite's length by $\lambda$ to get its [[electrotonic length]].
Axons are 10 to 100 $\lambda$ long, so a steady signal dies long before the end.
That is why axons need spikes.
Many dendritic branches are under one $\lambda$, so their tips still feel the soma.

{{try electrotonic_check}}

:::book pages=152-155
:::
