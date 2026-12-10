# Teaching a computer to integrate: two Euler methods

## When there is no formula {#why-numeric}

With a constant input we could solve the integrate-and-fire equation by hand.
With a changing input we usually cannot.
So we let the computer creep forward in small time steps, $\Delta t$.
The rule for one step is called a numerical method.
For a programmer this is familiar: a fixed-step loop that updates the state from its current value.
The differential equation tells us the slope; the method turns the slope into a step.

## Forward Euler {#forward-euler}

The simplest method is [[forward Euler]].
Stand at the present point, compute the slope, and follow it for one step.

$$ V(t + \Delta t) \approx V(t) + \dot V(t)\,\Delta t $$ {eq=2.36}

The dot over V is shorthand for the slope dV/dt.
In words: new value = old value + slope x step.
The slope line at a point is called the tangent.
For example, say V = 10 mV, the slope is -2 mV per ms and the step is 0.5 ms.
Then the next V is 10 - 2 x 0.5 = 9 mV.
In code it is one line: `v = v + dt * slope(v)`.

{{figure 2.9}}

On a curve that bends, the straight step lands a little off the curve.
The error is roughly proportional to the step size.
Halve the step and the error halves; such a method is called first-order.
A second-order method would cut the error to a quarter when you halve the step.

{{widget w_euler_geometry}}

## Exponential Euler {#exp-euler}

For the integrate-and-fire equation we know more than the slope.
Over a short step with constant input, the voltage moves exponentially toward $V_\infty$.
[[Exponential Euler]] uses that shape directly.

$$ \hat V(t + \Delta t) = V_\infty + (V(t) - V_\infty)\, e^{-\Delta t/\tau} $$ {eq=2.42}

The hat on V marks a computed value.
In words: shrink the gap to the target by the exact factor $e^{-\Delta t/\tau}$, every step.
It is the charging formula from earlier lessons, applied one step at a time.

When the input is constant during the step, this is exact.
BioNet's standard model cell uses this update.
So its voltage below threshold has no integration error.

{{figure 2.10}}

## How accurate? {#accuracy}

The lesson runs a normalised cell three ways.
Here $\tau$ = 1 s, $R I_{inj}$ = 1 V, the threshold is 0.9 V and the step is 20 ms.
These round numbers are not realistic; they make the arithmetic easy to follow.
The voltage is measured from rest, as in the last lesson.
The true first crossing is at $\tau \ln 10$ = 2.303 s.

- The exact cell and exponential Euler both log the spike at the end of that step, 2.32 s.
- Forward Euler logs it at 2.28 s, two steps early.
- At t = 1 s, forward Euler's voltage is 3.7 mV too high; exponential Euler is off only by rounding.

{{figure 2.11}}

{{try spike_times}}

With a 2 ms step, forward Euler's error at 1 s drops about tenfold, to 0.37 mV.

:::note
Published Fig. 2.11 lists the spike at 2.26 s for forward Euler and 2.30 s for exponential Euler.
BioNet logs a spike at the end of the step that crosses the threshold, so its times are one step later: 2.28 s and 2.32 s.
:::

:::book pages=59-64
:::
