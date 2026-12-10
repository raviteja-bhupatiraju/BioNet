# A spring: the linear oscillator

## Two first-order equations {#first-order}
A mass on a spring obeys

$$ m\ddot x + k\dot x + ax = 0 $$ {eq=7.3}

three forces adding to zero: inertia, friction (k) and the spring's pull (a).
Here x is the position, ẋ the speed and ẍ the acceleration; m is the mass.
In words: the spring pulls back harder the further it is stretched, and friction brakes harder the faster it moves.

**Math refresher: first and second derivatives.** The speed ẋ is the rate of change of position.
The acceleration ẍ is the rate of change of speed: a "second derivative".
Solvers such as Euler only step first derivatives, so we give the speed a name and track it as a second state variable. With x₁ = x (position) and x₂ = ẋ (speed):

$$ \dot x_1 = x_2, \qquad \dot x_2 = -\frac{1}{m}(a x_1 + k x_2) $$ {eq=7.5}

The first rule says position changes by the speed. The second says speed changes by the force divided by the mass. Take a = 2, m = 1 and no friction (k = 0):

$$ \dot x_1 = x_2, \qquad \dot x_2 = -2x_1 $$ {eq=7.6}

## The period {#period}
From (1, 0) the solution is x₁ = cos(√2 t) and x₂ = −√2 sin(√2 t). A cosine repeats each time its argument grows by 2π, so cos(√2 t) repeats after 2π/√2 ≈ 4.44 time units. Position and speed are a quarter cycle apart.

{{figure 7.1}}

Start a second spring at (1, 1). It traces a bigger ellipse. Along each orbit x₁² + x₂²/2 stays constant (it is the spring's energy), so the outer one reaches x₁ = √1.5 ≈ 1.225.

## A centre {#centre}
Every start point has its own closed orbit, nested inside the others. At the origin both rates are zero: a **fixed point**, also called an [[equilibrium]]. A state placed exactly there never moves. Nested closed orbits around a fixed point make a [[centre]]. Push the spring onto a neighbouring orbit and it stays there: a centre is neutrally stable.

## Friction {#friction}
Put friction back (k > 0). Each turn loses a little energy, and the ellipse becomes an inward spiral toward the fixed point. Lesson 7.6 will classify this as a stable spiral.

## Back to neurons {#neurons}
A neuron's spike has a fixed size that comes back after a disturbance. A linear oscillator cannot do that: its size is set by where it starts. For that we need nonlinear systems, next lesson.

:::quote page=257 words=18
They form a set of nested, closed elliptic orbits. This configuration of global trajectories is called a center.
:::

:::book pages=255-258
Read along: Maida, *Brain Simulation*, §7.2 and §7.2.1, pp. 255–258, Figure 7.1.
:::
