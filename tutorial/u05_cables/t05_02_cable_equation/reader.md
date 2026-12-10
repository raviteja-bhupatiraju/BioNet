# Building the cable equation from slices

## Cut it into slices {#slices}

Picture the dendrite cut into thin slices.
Each slice has a patch of membrane: a capacitor and a leak in parallel.
That is the [[RC circuit]] of Unit 2.
Neighbouring slices are joined through the salty core, which has a [[resistance]].

{{figure 5.1}}

{{widget w_slices}}

## Four steps to the cable equation {#four-steps}

The [[cable equation]] follows in four steps.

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

**Math refresher: partial derivatives.** V now depends on two inputs, $V(x, t)$.
$\partial V / \partial t$ is how fast V changes in time at one fixed place.
$\partial V / \partial x$ is the slope along the cable at one fixed instant.
The curly $\partial$ just means "change one input, hold the other still".
$\partial^2 V / \partial x^2$ is the slope of the slope: how the voltage profile bends.

On slices of width $\Delta x$ it becomes $(V_{i-1} - 2V_i + V_{i+1}) / \Delta x^2$.
That is twice (the neighbours' average minus me), divided by $\Delta x^2$.
Worked number: neighbours at 10 and 10 mV, me at 16 mV gives $10 - 32 + 10 = -12$: I am a peak, so I lose charge.
If the profile is a straight line, the term is zero: what flows in on one side flows out on the other.
:::

The injected current carries a minus sign in this derivation.
By convention, current flowing into the cell is negative.
An electrode pushing charge in acts like an inward current.

## A slice on its own {#isolated}

Drop the neighbour term and what is left is $c_m \, dV/dt = -g_m V + i_{inj}$.
That is the RC equation of Unit 2.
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
Conversion: $g_L = 1000 / r_m$ with $r_m$ in ohm cm2.
Conductance is one over resistance; the factor 1000 turns siemens into millisiemens.
The classic squid value $r_m$ = 3.34 kilo-ohm cm2 is $g_L$ = 0.3 mS per cm2.
A typical $r_L$ for a mammal is 100 to 200 ohm cm.

{{widget w_cable_units}}

:::book pages=146-152
:::
