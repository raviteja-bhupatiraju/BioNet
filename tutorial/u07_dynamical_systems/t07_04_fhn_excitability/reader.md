# FitzHugh-Nagumo: rest or fire

## Excitable {#excitable}
A van der Pol oscillator never stops. A neuron does: it rests until input arrives. Richard FitzHugh (1961) changed van der Pol's equations so that one parameter decides between rest and rhythm. The result, the [[FitzHugh-Nagumo model]], also called the Bonhoeffer-van der Pol model, was the first reduced model of the Hodgkin-Huxley neuron.

$$ \dot x_1 = c\left(x_1 - \frac{x_1^3}{3} + x_2 + I\right), \qquad \dot x_2 = -\frac{1}{c}(x_1 + b x_2 - a) $$ {eq=7.12}

The classic values are a = 0.7, b = 0.8 and c = 3. x₁ plays the voltage, x₂ a slow recovery variable, and I the input.

Read it in words.
The first rule is van der Pol's fast rule with the input I added.
The second rule makes x₂ slowly follow x₁, as a recovery current would.
Once x₂ has built up, it pulls x₁ back down.
The parameters a and b set where the two rules balance.

:::erratum page=261
The book calls I an inward current, but with these signs it is a **negative** I that drives the model to fire (I = −0.4 oscillates, I = 0 rests). Read I as the input with its sign flipped, or as −(inward current).
:::

## Two inputs {#two-inputs}
With I = 0, trajectories from (1, 0) and (0, 1) both stop at a single point near (1.2, −0.62): a **stable equilibrium**. An [[equilibrium]] is a state where both rates are zero. Stable means small pushes die away and the state returns. That is a resting neuron.

{{figure 7.4}}

With I = −0.4 the same starts join a **limit cycle** with period 11.23: a neuron firing regularly.

{{figure 7.3}}

## A bifurcation {#bifurcation}
:::quote page=261 words=18
This represents a qualitative change in the stability of the equilibrium cause by a quantitative change in I.
:::
Between I = 0 and I = −0.4 the equilibrium becomes unstable and a cycle takes over. A qualitative change caused by a small change in a parameter is a [[bifurcation]], and I is the **bifurcation parameter**: the knob we turn. FitzHugh used exactly this to model [[excitability]]: how a resting neuron switches to firing.

## Find the edge {#edge}
Lower I from 0 in small steps. From (1, 0), regular firing first appears at I = −0.34; at I = −0.33 the model fires once and settles. Lesson 7.8 computes the edge from the Jacobian: the equilibrium loses stability at I ≈ −0.3465.

:::book pages=260-262
Read along: Maida, *Brain Simulation*, §7.2.2 "Neuronal excitability and bifurcations", pp. 260–262, Figures 7.3 and 7.4.
:::
