# Steady states and time constants of the gates

## Every gate is an RC circuit {#steady-form}
To prepare the Hodgkin-Huxley equations for simulation, put each one into the same shape as the RC circuit of Unit 2:

$$ \tau_m \dot m = m_\infty - m $$ {eq=4.23a}

Read it in words: m moves toward a target value m∞, and τ_m says how fast. Where do they come from? Rearrange the gate equation of lesson 4.4 as $\dot m = \alpha_m - (\alpha_m + \beta_m)\,m$. The derivative is zero when $m = \alpha_m/(\alpha_m + \beta_m)$: that is the target. The factor $(\alpha_m + \beta_m)$ is how fast the gap closes, and its inverse is the time constant:

$$ m_\infty = \frac{\alpha_m}{\alpha_m + \beta_m}, \qquad \tau_m = \frac{1}{\alpha_m + \beta_m} $$ {eq=4.24a}

Worked number: at rest $\alpha_m \approx 0.22$ and $\beta_m = 4$ per ms. So $m_\infty = 0.22/4.22 \approx 0.05$ and $\tau_m = 1/4.22 \approx 0.24$ ms.

**Math refresher: exponential relaxation.** An equation of the form $\tau \dot x = x_\infty - x$ always has the same answer while $x_\infty$ and $\tau$ stay fixed: $x(t) = x_\infty + (x_0 - x_\infty)\,e^{-t/\tau}$. The gap to the target shrinks by the same fraction each moment. After one τ about 37% of the gap is left, after three τ about 5%. So a small τ means a fast gate. The RC circuit of Unit 2 behaved exactly like this.

The same holds for h and n (eq. 4.24). Even the voltage fits the mould. Let σ₁ = G_Na + G_K + G_leak and σ₂ = G_Na E_Na + G_K E_K + G_leak E_leak. Then the voltage relaxes toward V∞ = (σ₂ + I)/σ₁ with τ_v = C_m/σ₁. Here σ₁ is the total conductance. Without input, V∞ is an average of the three batteries, each weighted by its conductance: the most open channel type wins the tug-of-war. These are only approximate, because the conductances keep changing.

## Read the curves {#fig46}
Figure 4.6 plots the targets and the time constants against V′, the voltage above rest.

{{widget w_rates}}

{{figure 4.6}}

- m∞ climbs steeply with depolarisation: sodium channels activate.
- h∞ falls: sodium channels inactivate.
- n∞ climbs more gently: potassium channels activate.
- τ_m is tiny, a few tenths of a millisecond. τ_h and τ_n are several milliseconds.

## The feedback loop {#flow}
Draw the whole model as a flow of dependencies. The voltage sets six rates. The rates set the targets and time constants of three gates. The gates set two conductances. The conductances set σ₁ and σ₂, which set where the voltage goes. Then the loop closes. Four coupled differential equations, one nonlinear feedback system.

{{widget w_flow}}

## Measuring x∞ with a clamp {#clamp}
How did Hodgkin and Huxley get these curves? With a **voltage clamp**: an amplifier holds the membrane at a chosen voltage, and the gates relax to their targets there. BioNet's **Ion channels with voltage held fixed (clamp)** does the same. Clamp it at five voltages and read m∞, h∞ and n∞ straight off the probes.

## Why a pulse? {#pulse}
Put the time constants together. At a depolarised voltage m opens within a fraction of a millisecond, while h closes over a few milliseconds. The product m³h rises first and falls later. So the sodium current is a short pulse, even if the voltage stays up.

:::quote page=135 words=17
the m particles which control the opening of the sodium channels reach their steady states very fast
:::

:::book pages=133-137
Read along: Maida, *Brain Simulation*, §4.3.5 (first part) and §4.3.6, pp. 133–137, Figures 4.6 and 4.7.
:::
