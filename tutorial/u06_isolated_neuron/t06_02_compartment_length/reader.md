# How long should a compartment be?

## The d-lambda rule {#d-lambda}

A compartment has one voltage.
So it should be short enough that the voltage hardly varies along it.

The [[length constant]] λ is the distance over which a steady voltage falls to 37%. A static rule asks for compartments under 0.1 λ.
But fast signals decay over shorter distances than steady ones.
A voltage that wiggles 100 times a second spends its current charging the membrane, not travelling. So we use a frequency-dependent length constant, the [[d-lambda rule]]:

$$ \lambda_f \approx \frac{1}{2} \sqrt{\frac{2a}{\pi f r_L c_m}} $$ {eq=6.1}

In words: λ_f grows with the square root of the radius $a$, and shrinks as the frequency $f$ rises.
Here $r_L$ is the resistance of the axon's core (its axial resistivity) and $c_m$ the membrane capacitance per area.

For $a$ = 1 um, $r_L$ = 100 ohm cm, $c_m$ = 1 uF per cm2 and $f$ = 100 Hz, $\lambda_{100}$ = 0.40 mm.
A tenth of that is 0.04 mm: exactly the 40 um compartments of Unit 5's axon.

{{widget w_dlambda}}

:::note
One question stays open: which $r_m$ to use for the static $\lambda_{DC}$.
With the squid's $r_m$ = 3.34 kilo-ohm cm2 it comes out at 0.41 mm, close to $\lambda_{100}$.
:::

## Shrink until it stops changing {#convergence}

The lab cuts the same 4 mm axon into 10, 25, 50, 100 and 200 compartments.
With 10 pieces of 400 um the spike stumbles and arrives 1.5 ms late at 3 mm.
With 25 it is 0.3 ms late.
From 50 compartments on the speed changes by about 1% or less: the answer has converged. Converged means that refining further no longer changes the result you care about.

{{try convergence}}

The same reasoning splits each 2 mm internode of the next lessons into ten 0.2 mm compartments.
One compartment per internode would pretend that the whole internode has one voltage.

:::book pages=207-208
:::
