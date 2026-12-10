# The one equation behind it all

## One form, many circuits {#one-form}

Look back over this unit.
The RC discharge, the battery circuit and the integrate-and-fire neuron below threshold all follow one equation.

$$ \dot v = a v + b $$ {eq=2.50}

In words: the slope of v is a straight-line function of v itself.
That is why it is called a linear differential equation, or linear ODE (ordinary differential equation: one variable, changing in time).
Only the numbers a and b change.
For the RC discharge, $a = -1/(RC)$ and $b = 0$.
For the model cell, $a = -1/\tau$ and $b = E_{rest}/\tau + I/C$.
The [[gating variable]]s of Unit 4's sodium and potassium channels follow the same form.

## The solution {#solution}

Solve it once and you have solved them all.
With a start value $v_0$ at time 0, the solution is

$$ v(t) = -\frac{b}{a} + \left(v_0 + \frac{b}{a}\right) e^{a t} $$ {eq=2.53}

If a is negative, the exponential shrinks.
Then v settles at the fixed point $-b/a$.
A fixed point is a value where the slope is zero, so v stops changing.
You can find it without the full solution: set $a v + b = 0$ and solve, giving $v = -b/a$.
Its time constant is

$$ \tau = -\frac{1}{a} $$ {eq=2.55}

If a were positive, the exponential would grow.
Then v would run away from $-b/a$ instead of settling.
Unit 7 calls such a fixed point unstable.

{{widget w_linear_ode}}

## Check the formula {#fixed-point}

For the model cell with 250 pA, $-b/a = E_{rest} + I \tau / C$ = -65 + 20 = -45 mV.
The 20 comes from 250 pA x 20 ms / 250 pF: the pA and pF cancel, leaving 20 mV.
The formula predicts -57.13 mV at 10 ms and -52.36 mV at 20 ms.
The simulation agrees to the last digit shown.

{{try formula_check}}

## Further reading {#further}

These books go further.
Koch's textbook is the origin of the integrate-and-fire circuit used here.
Dayan and Abbott, and Protopapas and colleagues, describe exponential Euler.
Gabbiani and Cox cover the maths of this and later chapters.

:::further
Koch C (1999) Biophysics of Computation.
Dayan P, Abbott LF (2001) Theoretical Neuroscience.
Protopapas AD, Vanier M, Bower JM (1998) Simulating large networks of neurons.
Gabbiani F, Cox SJ (2010) Mathematics for Neuroscientists.
:::

:::book pages=73-74
:::
