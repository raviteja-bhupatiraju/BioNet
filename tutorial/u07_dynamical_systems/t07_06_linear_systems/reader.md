# Linear systems, eigenvalues and the trace-determinant map

## Write it as a matrix {#matrix}
So far each system came with its own trick.
This lesson gives one recipe that classifies any linear system.
The next two lessons then use it on nonlinear neurons, by zooming in.
It is the most mathematical lesson of the unit, so take it slowly.

A linear two-dimensional system has the form

$$ \dot x_1 = m_{11}x_1 + m_{12}x_2 + b_1, \qquad \dot x_2 = m_{21}x_1 + m_{22}x_2 + b_2 $$ {eq=7.16}

Linear means each rate is a weighted sum of the variables, plus a constant.
In matrix notation it is **ẋ = Mx + b**.

**Math refresher: a matrix as a machine.** A 2 × 2 matrix M is a table of four numbers.
Multiplying it by a state x = (x₁, x₂) gives a new pair.
The first entry is row 1 times x: m₁₁x₁ + m₁₂x₂. The second is row 2 times x.
So Mx is the right-hand side of eq 7.16 without b.
In code, M is a function that takes a point and returns its arrow.

For the spring, M has rows (0, 1) and (−2, 0). At x = (1, 0) it gives Mx = (0, −2): the downward arrow of Lesson 7.1.
The inverse M⁻¹ undoes M. It exists when the [[determinant]] is not zero.

 The spring of Lesson 7.2 has m₁₂ = 1, m₂₁ = −2 and everything else zero. Setting ẋ = 0 gives the [[equilibrium]] x_eq = −M⁻¹b, which exists and is unique when M has an inverse. Shifting the origin to x_eq removes b, so we can study ẋ = Mx. In words: b only moves the equilibrium, M decides what happens around it.

{{widget w_matrix2}}

## Special directions {#eigen}
Most arrows Mx point in a new direction compared with x.
But a matrix usually has a few special directions that it only stretches or shrinks, never turns.
Along such a direction the state slides straight in or straight out.
The direction is an **eigenvector**; the stretch factor is its [[eigenvalue]].
A negative eigenvalue means sliding in, like [[exponential decay]]. A positive one means sliding out.

Find them like this. Guess a solution x = ξe^(λt). Substituting gives Mξ = λξ: ξ must be an **eigenvector** of M and λ its **eigenvalue**. For a 2 × 2 matrix with [[trace]] τ (the sum of the diagonal) and determinant Δ = m₁₁m₂₂ − m₁₂m₂₁:

$$ \lambda_{1,2} = \frac{\tau \pm \sqrt{\tau^2 - 4\Delta}}{2} $$ {eq=7.30}

You never need to solve for λ by hand beyond this formula.
Worked example: M with rows (1, 0) and (0, −1) has τ = 0 and Δ = −1.
Then λ = (0 ± √4)/2 = ±1: one direction grows like eᵗ, the other shrinks like e⁻ᵗ.

**Math refresher: complex eigenvalues.** When τ² − 4Δ is negative, the formula needs the square root of a negative number.
Mathematicians write it with the imaginary unit i, where i² = −1. So √−8 = i√8.
Then λ = α ± iω has a real part α and an imaginary part ω.
Euler's formula splits $e^{\lambda t}$ into $e^{\alpha t}$ times a cosine and a sine of ωt.
So the real part sets growth or shrinking, and the imaginary part sets rotation.
You can use that rule without ever computing with i.

For the spring, τ = 0 and Δ = 2, so λ = ±i√2. Purely imaginary eigenvalues mean pure rotation at angular speed √2: the solution cos(√2 t) of the spring in lesson 7.2.

The **real parts** sit in the exponent. Negative real parts make solutions decay, positive ones make them grow, and imaginary parts add rotation.

## The map of behaviours {#map}
Here is every case. Drawn as a map with τ across and Δ up:

- Δ < 0: a saddle, with one positive and one negative eigenvalue.
- Δ > 0 and τ² < 4Δ: a spiral, stable if τ < 0 and unstable if τ > 0.
- Δ > 0 and τ = 0: a centre.
- Δ > 0 and τ² > 4Δ: a node, stable if τ < 0 and unstable if τ > 0.
- τ² = 4Δ: a star or a degenerate node.
- Δ = 0: a line of non-isolated fixed points.

In pictures: a [[saddle]] is like a mountain pass, downhill one way and uphill the other.
A [[node]] pulls in (or pushes out) straight, without circling.
A [[spiral]] circles while it comes in or goes out. A [[centre]] circles forever, like the spring.
As a program, the map is a short chain of if-tests:

:::code lang=python
def classify(tau, delta):
    if delta < 0: return "saddle"
    if tau == 0: return "centre"
    kind = "spiral" if tau**2 < 4*delta else "node"
    return ("stable " if tau < 0 else "unstable ") + kind
:::

{{widget w_trace_det}}

:::erratum page=269
In the "star" case the book writes "If there is only one eigenvalue, then the node is said to be degenerate". It means only one **eigenvector**: a repeated eigenvalue with two independent eigenvectors gives a star, with one eigenvector a degenerate node. In the next case, "If ≠ 0" should read "If τ ≠ 0".
:::

## Matrices compose {#appendix}
The chapter appendix recalls two facts. Multiplying matrices means applying one transformation after another, which is associative but not commutative. And the determinant is the area of the parallelogram that the matrix makes from the unit square: zero area, no inverse.

:::quote page=268 words=19
Because the real parts of the eigenvalues drive the exponential functions, they drive the asymptotic behavior of the system.
:::

So the sign of the real parts decides whether the state settles or runs away.

:::further
- Boyce WE, DiPrima RC (1997) Elementary Differential Equations and Boundary Value Problems.
:::

:::book pages=263-270
Read along: Maida, *Brain Simulation*, §7.3–7.3.1, pp. 263–270, and the appendix §7.7, pp. 278–280.
:::
