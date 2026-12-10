# State, phase space and trajectories

## The state of a system {#state}
Units 4 to 6 modelled neurons by their currents. Unit 7 changes the point of view. It treats a neuron as a **dynamical system**: a few numbers, the **state variables**, that together say everything about the system at one moment, plus rules for how they change.
In code, the state is a struct with a few fields, and the rules say how each field changes.

The number of state variables is the system's **order** or dimension. The Hodgkin-Huxley patch has four: V, m, h and n. It can be reduced to two, a fast voltage and a slow recovery variable, without losing the essence of the spike.

## Arrows everywhere {#field}
A two-dimensional system has two rules:

$$ \dot x_1 = f(x_1, x_2), \qquad \dot x_2 = g(x_1, x_2) $$ {eq=7.1}

Each rule may depend on both variables, so the system is **coupled**.

**Math refresher: rates of change.** The dot means "rate of change in time": $\dot x_1$ is $dx_1/dt$, how fast x₁ grows right now.
These rules are [[differential equation]]s: they give speeds, not positions.
To get positions, a solver takes many tiny steps, as in Unit 2's [[forward Euler]] loop.
Each step computes both rates from the current state, then moves: `x1 += dt * f` and `x2 += dt * g`.
A positive rate means the variable is growing; zero means it is momentarily still.

Plot x₁ across and x₂ up: every point of this [[phase plane]] is a possible state. At each point the pair (f, g) is an arrow showing where the state goes next. Draw many arrows and you have a **vector field**; draw them all the same length and it is a **direction field**.

{{widget w_field}}

## Run it {#trajectory}
A [[trajectory]] is the path a state traces as time runs. Start the spring system ẋ₁ = x₂, ẋ₂ = −2x₁ at (1, 0). There f = 0 and g = −2 × 1 = −2: no sideways motion, fast downward motion. So the arrow points straight down. The state curves round clockwise and comes back to (1, 0) after about 4.44 time units.

## No crossings {#no-crossing}
Time does not appear on the right-hand side of the rules. Such a system is an [[autonomous system]]: the same point always has the same arrow. So two trajectories can never cross: at the crossing the state would need two different directions.

:::quote page=257 words=21
In an autonomous system, a trajectory cannot cross itself for then there would be two different derivative vectors at that point
:::

## Why reduce to two? {#why-2d}
Planes can be drawn, and two-dimensional systems can be understood completely: every trajectory either settles to a point, circles a loop, or runs away. That is why Unit 7 works in two dimensions.

:::book pages=253-255
Read along: Maida, *Brain Simulation*, §7.1, pp. 253–255. The no-crossing rule is stated at the end of §7.2.1, p. 257.
:::
