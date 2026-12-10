# Simulating HH step by step

## The recipe {#recipe}
A complete program does four things in each time step:
1. **Rates.** From the voltage, compute α and β for m, h and n.
2. **Gates.** Move each gate toward its target with the exponential update x ← x∞ + (x − x∞) e^(−Δt/τ_x), the method of Unit 2.
3. **Conductances.** G_Na = Ḡ_Na m³h and G_K = Ḡ_K n⁴, then σ₁ and σ₂.
4. **Voltage.** Move V toward V∞ = (σ₂ + I)/σ₁ with τ_v = C_m/σ₁.

:::code lang=python
# The book's scheme, rewritten for BioNet (per cm^2: uF, mS, uA, mV; rates in 1/ms).
from math import exp

def rates(vp):                       # vp = V - V_rest
    am = 1.0 if abs(vp - 25) < 1e-5 else (25 - vp) / (10 * (exp((25 - vp) / 10) - 1))
    an = 0.1 if abs(vp - 10) < 1e-5 else (10 - vp) / (100 * (exp((10 - vp) / 10) - 1))
    ah, bm = 0.07 * exp(-vp / 20), 4 * exp(-vp / 18)
    bh, bn = 1 / (exp((30 - vp) / 10) + 1), 0.125 * exp(-vp / 80)
    return (am, bm), (ah, bh), (an, bn)

def relax(x, a, b, dt):              # exponential Euler toward x_inf
    x_inf, tau = a / (a + b), 1 / (a + b)
    return x_inf + (x - x_inf) * exp(-dt / tau)

def step(V, m, h, n, i_inj, dt=0.02):
    gna, gk = 120 * m**3 * h, 36 * n**4
    s1 = gna + gk + 0.3
    s2 = gna * 50 + gk * (-77) + 0.3 * (-54.387)
    v_inf, tau_v = (s2 + i_inj) / s1, 1 / s1
    V = v_inf + (V - v_inf) * exp(-dt / tau_v)        # voltage first ...
    (am, bm), (ah, bh), (an, bn) = rates(V + 65)      # ... then the gates
    return V, relax(m, am, bm, dt), relax(h, ah, bh, dt), relax(n, an, bn, dt)
:::

Think of `step` as the body of a loop: `for k in range(steps): V, m, h, n = step(V, m, h, n, i_inj)`. The four state variables are the whole state of the patch; the rates are recomputed from V every time.

The exponential update is exact if the target stays put during the step. It does not, but with Δt = 0.02 ms it barely moves.

## Dividing zero by zero {#limits}
Look at α_m at V′ = 25 mV: the formula becomes 0/0. The function is perfectly smooth there, so its value is the limit, which L'Hôpital's rule gives as 1.0. That rule says: when top and bottom both hit zero, divide their slopes instead. A program must catch this point. Otherwise it computes `0/0` and gets NaN, "not a number". The NaN then spreads through every later step. The same happens to α_n at V′ = 10 mV, where the limit is 0.1.

{{widget w_limit}}

:::erratum page=138
In Figure 4.8, line 9 sets α_n to 1.0 at V′ = 10 mV. The limit of eq 4.14c there is 0.1 (line 7 is right for α_m). The MATLAB listing of Figure 4.11 has no special case at all, and BioNet's **Ion-channel neuron, exact published steps** uses 0.1.
:::

## Leapfrog {#stagger}
The program updates the gates half a step ahead of the voltage: gates at Δt/2, 3Δt/2, …, voltage at Δt, 2Δt, … Each quantity is updated using the other at the midpoint of its step. This leapfrog keeps the method accurate to second order in Δt at no extra cost (after Dayan and Abbott).

**Math refresher: order of accuracy.** A method's error shrinks as the step Δt shrinks. First order, written O(Δt), means the error is roughly proportional to Δt: halve the step, halve the error. Second order, O(Δt²), means proportional to Δt squared: halve the step, quarter the error. Higher order buys accuracy without needing tiny steps. RK4 below is fourth order: halving the step cuts its error about 16 times.

{{widget w_leapfrog}}

## Two methods, one spike {#compare}
BioNet's **Ion-channel neuron (Hodgkin-Huxley)** uses a different integrator: the classical Runge-Kutta method (RK4). An integrator is the loop that advances an ODE one step at a time. RK4 samples the slope four times inside each step and averages them. Give both the same pulse, 10 nA for 0.1 ms. Their peaks differ by about a hundredth of a millivolt.

## The reference numbers {#numbers}
With **Ion-channel neuron, exact published steps** you are running the reference scheme. A steady 230 pA (2.3 µA/cm²) fires one spike at 7.24 ms; 630 pA (6.3 µA/cm²) fires six spikes in 100 ms, the first at 2.56 ms. These are the numbers of Fig. 4.10 and of the published MATLAB reference program.

{{figure 4.10}}

## Hodgkin and Huxley's zero {#zero}
In 1952 voltages were measured from rest, so rest was 0 mV. Adding 65 mV to E_Na, E_K, E_leak and V_r converts the program to their convention.

## Why a reference implementation? {#reference}
:::quote page=141 words=13
it can alternatively be used to confirm the correctness of some other implementation.
:::
Run both programs on the same input and compare the traces point by point. Any difference beyond rounding means a bug in one of them. BioNet's harness does exactly this for **Ion-channel neuron, exact published steps** against the published MATLAB reference.

:::further
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
:::

:::book pages=133-143
Read along: Maida, *Brain Simulation*, §4.3.5, §4.4 (Figs 4.8–4.9) and §4.7.1 (Figs 4.11–4.12), pp. 133–143.
:::
