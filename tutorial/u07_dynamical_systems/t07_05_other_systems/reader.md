# Predators, prey and chaos

The gallery of examples closes with two famous systems that are not neurons. They are here because they show what else dynamical systems can do.

## Rabbits and foxes {#rabbits}
Alfred Lotka and Vito Volterra described a predator and its prey, the [[Lotka-Volterra equations]]:

$$ \dot x_1 = a x_1 - \alpha x_1 x_2, \qquad \dot x_2 = -c x_2 + \gamma x_1 x_2 $$ {eq=7.14}

x₁ counts rabbits, x₂ foxes. Without foxes, rabbits multiply; without rabbits, foxes die out. Meetings, counted by the product x₁x₂, cost rabbits and feed foxes. The product is the nonlinear part: more rabbits and more foxes mean many more meetings. Here we use a = c = 1 and α = γ = 0.5, starting with 2 rabbits and 1 fox.

The result is a cycle with a lag: rabbits boom, then foxes boom, rabbits crash, foxes crash. The quantity γx₁ − c ln x₁ + αx₂ − a ln x₂ never changes along an orbit (ln is the natural logarithm). You do not need the formula. The point is that something stays constant, like the spring's energy, so each orbit closes on itself, like the linear centre.

## Twins in the Lorenz system {#lorenz}
Edward Lorenz built a three-variable model of air heated from below:

$$ \dot x_1 = \sigma(-x_1 + x_2), \quad \dot x_2 = r x_1 - x_2 - x_1 x_3, \quad \dot x_3 = -b x_3 + x_1 x_2 $$ {eq=7.15}

With σ = 10, r = 28 and b = 8/3 it shows [[chaos]]. Start two copies one hundred-millionth apart. For a while they move together. Then the difference grows exponentially, doubling again and again at a steady pace. By t = 40 they are on different wings of the attractor: the butterfly-shaped set of states that trajectories settle onto. Yet neither ever leaves a bounded region.

:::quote page=263 words=21
If a system is chaotic, then it is impossible to make long term predictions about the details of the system's behavior
:::
The overall character of the motion, though, stays predictable: the trajectory never leaves the butterfly-shaped attractor.

## Why three dimensions? {#why-3d}
In a plane, trajectories cannot cross. A bounded trajectory must then settle on a point or a cycle. Chaos needs space to stretch and fold without crossing, which takes at least three dimensions. Chaotic processes may occur in the brain, but the rest of the unit stays in the plane.

:::book pages=262-263
Read along: Maida, *Brain Simulation*, §7.2.3, pp. 262–263.
:::
