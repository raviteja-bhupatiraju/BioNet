# Van der Pol: an oscillator that keeps its size

## Damping that changes sign {#negative-damping}
Balthasar van der Pol changed one term of the spring equation. He replaced the constant friction k by c(x² − 1):

$$ \ddot x + c(x^2 - 1)\dot x + x = 0 $$ {eq=7.8}

When |x| > 1 the friction is positive and big swings shrink. When |x| < 1 it is **negative** and small swings grow. Negative friction pushes instead of braking, like someone pumping a playground swing. In between there is one size where the two balance.

To simulate it, rename the variables. This is Liénard's change of variables, x₁ = x and x₂ = ẋ/c + x³/3 − x, which gives

$$ \dot x_1 = c\left(x_1 - \frac{x_1^3}{3} + x_2\right), \qquad \dot x_2 = -\frac{x_1}{c} $$ {eq=7.10}

with c = 3 here.
You do not need to derive this step. It only relabels the state so that both rules are first-order, as in the last lesson.
Read the result like this: c multiplies the rate of x₁ and divides the rate of x₂.
So with c = 3, x₁ moves about nine times faster than x₂.

The cubic term $x_1^3$ makes the system **nonlinear**.
A linear rule only adds up multiples of the variables, like −2x₁.
In a linear system, doubling the start doubles the whole response.
A nonlinear term breaks that, and lets the system prefer one size of swing.

## One cycle {#one-cycle}
Start at (1, 0) and at (−1, 0). Both trajectories end on the same loop: period 8.86 time units, x₁ swinging between about −2.02 and +2.02. The time course is not a sine wave. x₁ drifts slowly, then jumps quickly to the other side. This shape is called a [[relaxation oscillation]]. The slow drifts are the slow x₂ catching up; the jumps are the fast x₁.

{{figure 7.2}}

## A stable attractor {#attractor}
:::quote page=259 words=20
Deviations from the trajectory return to the limit cycle and this is what is meant by the term stable attractor.
:::
The loop is a [[limit cycle]]: an isolated closed orbit. Isolated means no other closed orbit lies right next to it. Start inside, outside or far away; you end up on it. Compare the linear spring, where every start point keeps its own orbit. Limit cycles exist only in nonlinear systems. Because the system needs no input to keep going, it is called an **intrinsic oscillator**.

## Hearts and circuits {#heart}
The van der Pol equation was first used for electronic valve circuits and has been used to model the heartbeat: rhythms with a fixed size that recover after a disturbance. Next lesson, FitzHugh adds an input to it and gets a model neuron.

:::book pages=258-260
Read along: Maida, *Brain Simulation*, §7.2.2 (first part), pp. 258–260, Figure 7.2.
:::
