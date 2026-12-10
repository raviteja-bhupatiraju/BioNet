# Nullclines, equilibria and the Jacobian

The last lesson's recipe works only for linear systems, and neuron models are nonlinear. Most nonlinear systems have no useful formula for their solution. Lessons 7.7 and 7.8 show how to understand them anyway, in steps: draw the phase plane, draw the **nullclines**, find the **equilibria**, test their **stability**, and look for **bifurcations**.
The key trick is zooming in: close to an equilibrium, a curved flow looks almost straight, so last lesson's recipe applies.

## Lines of no change {#nullclines}
A [[nullcline]] is a curve on which one rate is zero ("null" for zero, "cline" for slope). On the x₁-nullcline the flow has no horizontal part, so it crosses the curve vertically; on the x₂-nullcline it crosses horizontally. Where both nullclines meet, both rates are zero: an equilibrium.

For the van der Pol system, set ẋ₁ = 0 and solve for x₂. The x₁-nullcline is the cubic

$$ x_2 = \frac{1}{3}x_1^3 - x_1 $$ {eq=7.45}

Setting ẋ₂ = −x₁/3 = 0 gives the x₂-nullcline, the vertical line x₁ = 0. They cross once, at the origin.

{{figure 7.5}}

## Which way round? {#direction}
Above the cubic, ẋ₁ is positive; below it, negative. Right of the line x₁ = 0, ẋ₂ is negative; left of it, positive. So at the top the flow moves right, on the right side it moves down: the cycle turns **clockwise**, just like the spring in lesson 7.2.

:::erratum page=271
The book says ẋ₁ is negative above the cubic nullcline and ẋ₂ is negative left of the vertical one, and concludes that the trajectory turns counter-clockwise. Both signs are swapped: with eq 7.11, ẋ₁ = 3(x₁ − x₁³/3 + x₂) grows with x₂, so it is positive above the cubic, and ẋ₂ = −x₁/3 is positive for x₁ < 0. The flow, and the limit cycle, run clockwise. The conclusion that trajectories stay bounded is unaffected.
:::

## Linearise at the origin {#jacobian}
Near an equilibrium, a nonlinear system behaves almost like a linear one. The matrix of that linear system is the [[Jacobian]], the four partial derivatives at the equilibrium.

**Math refresher: partial derivatives.** Write the rules as ẋ₁ = f(x₁, x₂) and ẋ₂ = g(x₁, x₂).
The partial derivative ∂f/∂x₁ is the slope of f when only x₁ changes and x₂ is held fixed.
In code: nudge x₁ by a tiny h, see how much f changes, divide by h.
The Jacobian is the 2 × 2 table of these four slopes: row 1 for f, row 2 for g; column 1 for x₁, column 2 for x₂.
Evaluated at an equilibrium, it plays the role of M from the last lesson.

Worked example for van der Pol: f = 3(x₁ − x₁³/3 + x₂) and g = −x₁/3.
Holding x₂ fixed, f has slope 3(1 − x₁²) in x₁. Holding x₁ fixed, f has slope 3 in x₂.
g has slope −1/3 in x₁, and 0 in x₂ because x₂ does not appear in g. At the origin:

$$ J = \begin{bmatrix} 3(1 - x_1^2) & 3 \\ -\frac{1}{3} & 0 \end{bmatrix}_{(0,0)} = \begin{bmatrix} 3 & 3 \\ -\frac{1}{3} & 0 \end{bmatrix} $$ {eq=7.48}

τ = 3, Δ = 1 and τ² − 4Δ = 5, so λ = (3 ± √5)/2 ≈ 2.62 and 0.38: an **unstable node**. A tiny deviation grows like e^(2.62 t), about 13.7 times per time unit, which you can measure in the simulation.

The linear picture is trustworthy when both eigenvalues have non-zero real parts: the [[Hartman-Grobman theorem]].
In plain words: if the zoomed-in system clearly grows or clearly shrinks, the real one does the same near the point.
If a real part is exactly zero, as at a centre, the small nonlinear terms decide, and the linear test says nothing.

:::quote page=272 words=21
This is the case if the real parts of both eigenvalues of the coefficient matrix for the linearized system are nonzero.
:::

## Pushed out, but caught {#bounded}
Near the origin the flow pushes outward; far away it points inward. Trapped in between, a trajectory has nowhere to settle and circles forever. For Liénard systems, a family of oscillators that includes van der Pol, a theorem guarantees exactly one stable limit cycle (Strogatz 1994).

:::book pages=270-273
Read along: Maida, *Brain Simulation*, §7.4 and §7.4.1, pp. 270–273, Figure 7.5.
:::
