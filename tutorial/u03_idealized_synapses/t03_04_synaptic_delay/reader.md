# Synaptic delay and the step function

## A mathematical switch {#heaviside}

Real synapses respond a millisecond or two after the spike arrives.
We model this with the unit step function, also called the Heaviside function:

$$ H(x) = \begin{cases} 0 & x < 0 \\ 1 & x \ge 0 \end{cases} $$ {eq=3.8}

Multiplying a curve by $H(t)$ switches it off for negative times.
In code it is an if: return 0 when $t < 0$, else the curve's value.
This keeps the alpha formula from producing nonsense before the spike:

$$ G_{syn}(t) = K_{syn}\, t\, e^{-t/\tau_\alpha}\, H(t) $$ {eq=3.9}

{{widget w_heaviside}}

## Shift, then switch {#delayed-kernel}

To delay the response by $s_d$, shift the curve right and switch it on at $s_d$.
Shifting means writing $t - s_d$ wherever the formula had $t$.
The curve's start, where $t - s_d = 0$, now falls at $t = s_d$.
Example: with $s_d = 2$ ms, the value at 5 ms is what the undelayed curve had at 3 ms:

$$ G_{syn}(t) = K_{syn}\,(t - s_d)\, e^{-(t - s_d)/\tau_\alpha}\, H(t - s_d) $$ {eq=3.10}

Before $s_d$ the conductance is zero.
After $s_d$ it follows the usual shape.
The same trick works for the exponential shape.
A delay moves the response.
It does not change its size or shape.
{{try shifted}}

## Arrival time {#arrival}

What reaches the receiver depends on two things.
When did the sender fire, and how long is the delay?
Arrival time is the spike time plus the delay.
A sender with a long delay still wins if it fires early enough.
{{try align}}

All delays are zero for the rest of Unit 3.
BioNet always has a delay of at least one time step.

:::book pages=86
:::
