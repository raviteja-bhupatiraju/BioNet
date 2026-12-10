# Stability of FitzHugh-Nagumo and the Hopf bifurcation

## I = 0: a stable spiral {#i0}
This lesson runs the whole recipe of the last lesson on the [[FitzHugh-Nagumo model]] of Lesson 7.4.
Nullclines, equilibrium, Jacobian, then τ and Δ.

With I = 0 the x₁-nullcline is van der Pol's cubic and the x₂-nullcline is the straight line

$$ x_2 = -1.25\,x_1 + 0.875 $$ {eq=7.50}

You get the line by setting ẋ₂ = 0: x₁ + 0.8x₂ − 0.7 = 0, so x₂ = (0.7 − x₁)/0.8.
They cross where (1/3)x₁³ + 0.25x₁ − 0.875 = 0, at x₁ ≈ 1.199, so the equilibrium is (1.199, −0.624). The Jacobian there is

$$ J = \begin{bmatrix} 3(1 - x_1^2) & 3 \\ -\frac{1}{3} & -\frac{0.8}{3} \end{bmatrix} \approx \begin{bmatrix} -1.316 & 3 \\ -0.333 & -0.267 \end{bmatrix} $$ {eq=7.53}

Only the lower-right entry differs from van der Pol: it comes from the new term bx₂ in the second rule.
τ ≈ −1.58, Δ ≈ 1.35 and τ² − 4Δ < 0: a **stable spiral**. Push the state off the equilibrium and it circles back in.

{{figure 7.6}}

:::erratum page=275
In eqs 7.53 and 7.58 the lower-right entry of the Jacobian is printed as −(1/3)(0.08). The derivative of −(x₁ + 0.8x₂ − 0.7)/3 with respect to x₂ is −0.8/3 ≈ −0.267, not −0.027. So at I = 0 the book's τ ≈ −1.34, Δ ≈ 1.04 should be τ ≈ −1.58, Δ ≈ 1.35. At I = −0.4 its τ ≈ 0.51, Δ ≈ 0.99 should be τ ≈ 0.268, Δ ≈ 0.857. The equilibria and their types (stable spiral, unstable spiral) do not change. Also, eq 7.52 is printed as "x³ + 0.25x − 0.875"; the cubic term is (1/3)x³.
:::

## I = −0.4: an unstable spiral {#i04}
The input shifts the cubic up by 0.4. The equilibrium moves to (0.907, −0.258), where τ ≈ 0.268 > 0 and τ² − 4Δ < 0: an **unstable spiral**. A state started next to it spirals out, slowly at first, until it joins the limit cycle.

## The Hopf bifurcation {#hopf}
Somewhere between I = 0 and I = −0.4 the trace of the Jacobian changes sign while Δ stays positive: the pair of complex eigenvalues crosses into the right half-plane. This is a **Hopf** [[bifurcation]]. For FitzHugh-Nagumo it happens at I ≈ −0.3465.

Picture the spiral around the rest point.
With τ < 0 each turn is a little smaller than the last, so the state winds in and rests.
With τ > 0 each turn is a little bigger, so the state winds out.
Because Δ stays positive, the circling never stops.
So when the rest point fails, a rhythm takes over, not a runaway.

Lower I slowly and watch x₁ (Fig. 7.7). Nothing visible happens, then x₁ suddenly swings between about +2 and −2 at a finite frequency. The oscillation does not grow from zero. This is called a **subcritical** Hopf bifurcation. Hopf bifurcations come in two flavours. In a supercritical one the rhythm grows smoothly from zero size; in a subcritical one it appears at full size.

{{figure 7.7}}

:::quote page=276 words=18
the amplitude of the oscillations does not gradually increase from zero but, instead starts with a finite amplitude
:::

On a slow ramp the jump comes later than the linear Hopf point: at a rate of 0.0005 per time unit it appears near I = −0.458 (the reference program of the harness finds −0.459). While the rest point is only weakly unstable, the state lingers near it for a long time. A rule of thumb of "below −0.4" is about right; the exact value depends on the ramp speed.

## Back to Hodgkin-Huxley {#type2}
The Hodgkin-Huxley patch did the same: silent at 620 pA, then about 52 Hz at 630 pA. Its rest state also disappears in a Hopf bifurcation, and the cycle that takes over has a finite size and frequency. That is **type II excitability**, as for a [[type II neuron]] in Unit 4.

## A trap for trajectories {#trap}
The [[Poincaré-Bendixson theorem]] (planar systems only) says: if a closed region contains no equilibrium and every trajectory crossing its boundary enters it, then a limit cycle lives inside. For I = −0.4, take a large box around the cycle and cut out a small disc around the unstable spiral. The flow enters everywhere along the edges, so a cycle must exist.
Why? A trajectory trapped in the region has no equilibrium to rest at, and in the plane it cannot cross itself (Lesson 7.1). Going round a loop is all that is left.

{{widget w_trap}}

:::erratum page=276
The paragraph on the Poincaré-Bendixson theorem says "the case I = 0.4". It means I = −0.4, the case with the unstable equilibrium (Fig 7.7b uses I = −0.4).
:::

:::book pages=273-277
Read along: Maida, *Brain Simulation*, §7.4.2, pp. 273–277, Figures 7.6 and 7.7.
:::
