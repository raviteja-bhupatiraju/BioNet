# The integrate-and-fire neuron

## Add a threshold {#circuit}

Take an RC circuit with a battery, the resting potential.
Add a current source, the input.
Add one more part: a switch that closes when the voltage reaches a threshold.
When it closes, the capacitor discharges at once, the cell 'fires', and the voltage resets.
This is the [[integrate-and-fire neuron]].

{{figure 2.6}}

## The equation {#equation}

Below threshold, the cell is an RC circuit driven by an injected current.

$$ C \frac{dV}{dt} = -\frac{V - E_{rest}}{R} + I_{inj} $$ {eq=2.23}

In words: two currents set the slope.
The leak, the first term, pulls the voltage back toward rest $E_{rest}$.
The injected current $I_{inj}$ pushes it up.
The voltage climbs until the two balance.

From rest, its voltage climbs toward a steady value.

$$ V(t) = E_{rest} + R I_{inj}\,(1 - e^{-t/\tau}) $$ {eq=2.25}

The cell adds up, or integrates, its input current as charge on the membrane.
The leak lets old charge drain away, so only recent input counts.
If you know a running average that slowly forgets old values, it is the same idea.

As code, the whole neuron is a short loop:

:::code lang=python
for step in range(n_steps):
    v += dt * (-(v - e_rest) / r + i_inj) / c
    if v >= v_th:
        spikes.append(step * dt)
        v = v_reset
:::

The next lessons fill in the reset, and later how to pick dt.

## A ceiling below threshold {#saturation}

After a long time, the voltage settles at a value called $V_\infty$ (read "V infinity": the voltage after a very long wait).

$$ V_\infty = E_{rest} + R I_{inj} $$ {eq=2.26}

If $V_\infty$ is below the [[threshold]], the cell never fires.
In the lesson, 150 pA lifts the cell only to -53 mV, below the -50 mV threshold.
You could wait forever.

{{try saturation}}

## The rheobase {#rheobase}

The smallest steady current that makes the cell fire is the [[rheobase]].
It is the current that makes $V_\infty$ equal the threshold.

$$ I_{th} = \frac{V_{th} - E_{rest}}{R} $$ {eq=2.30}

For the model cell this is 15 mV / 0.08 mV per pA = 187.5 pA.
At 175 pA the cell stays at -51 mV.
At 200 pA it fires, but its first spike waits until 55.5 ms.
Near the rheobase the last millivolt of the climb is very slow.

{{try around_rheobase}}

## A sign trap {#sign}

Physiologists call current that flows into a cell negative, even though it raises the voltage.
Many textbooks follow this habit, so their Kirchhoff sum contains $-I_{inj}$.
BioNet does not.
Its parameter i_e is positive when it pushes the voltage up.

:::book pages=53-56
:::
