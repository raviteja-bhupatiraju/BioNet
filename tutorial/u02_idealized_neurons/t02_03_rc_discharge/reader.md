# Letting go: the RC discharge

## Currents must balance {#kirchhoff}

Charge cannot pile up in a wire junction.
So the currents flowing into a point must add up to zero.
This is Kirchhoff's junction rule, one of [[Kirchhoff's laws]].

Picture a charged capacitor connected to a resistor.
This is an [[RC circuit]].
Whatever current leaves the capacitor must flow through the resistor.

$$ I_C + I_R = 0 $$ {eq=2.12}

Using $I_C = C\,dV/dt$ and $I_R = V/R$ gives the equation of the discharge.

$$ C \frac{dV}{dt} = -\frac{V}{R} $$ {eq=2.14}

In words: the voltage drains away, and it drains faster when it is large.
The minus sign means "downhill toward zero".
This is a [[differential equation]]: a rule for the slope of V, not a formula for V itself.
It is like a loop body that says how to change v at each tick, without telling you where v ends up.

{{widget w_rc_decay}}

## The exponential decay {#decay}

The solution is an [[exponential decay]].
"Solution" means a curve V(t) whose slope obeys the rule above at every moment.

$$ V(t) = V(0)\, e^{-t/\tau}, \qquad \tau = R C $$ {eq=2.16}

The [[time constant]] $\tau$ (the Greek letter tau) sets the speed.

:::note
Math refresher: e is a fixed number, about 2.718.
The curve e^(-t/tau) starts at 1 when t = 0 and shrinks toward 0.
It loses the same fraction in every equal stretch of time.
At t = tau it is e^-1 = 0.368, at 2 tau it is 0.135, at 3 tau it is 0.050.
Its slope is always minus itself divided by tau, which is exactly what eq. 2.14 asks for.
So the decay is fast when V is big and slow when V is small.
:::

After one time constant, $e^{-1}$, or 36.8 percent, of the start voltage is left.
After five, less than 1 percent remains.

A classic example is a cat motor neuron, a cell that drives a muscle, with R = 1.2 megaohms and C = 3 nF.
A nanofarad (nF) is a thousand picofarads.
Handy units: megaohms times nanofarads gives milliseconds.
That gives $\tau$ = 3.6 ms.
In the lesson, the voltage starts at 10 mV and falls to 3.68 mV at 3.6 ms.

{{figure 2.4}}

{{try decay}}

Double R and $\tau$ doubles too.
Start below zero and the curve rises toward zero instead.
Either way, the voltage loses the same fraction of what is left in each time constant.

## Fit a real cell {#fit}

A neuron whose voltage falls to 37 percent in 20 ms has $\tau$ = 20 ms.
With R = 80 megaohms, that needs C = 250 pF.
These are exactly the values of BioNet's standard model cell.

{{try match_tau}}

## For readers of the printed book {#erratum}

:::erratum page=51
The book gives the cat motor neuron's capacitance as 3 x 10^-19 F.
The exponent should be -9: C = 3 x 10^-9 F, which is 3 nF.
Only that value gives $\tau$ = R C = 1.2 megaohms x 3 nF = 3.6 ms, as the book states.
:::

:::book pages=49-51
:::
