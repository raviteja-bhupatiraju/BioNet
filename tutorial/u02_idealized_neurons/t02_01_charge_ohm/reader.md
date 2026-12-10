# Charge, current, voltage and Ohm's law

## Charge and current {#charge}

A neuron is an electrical device, so we need a few words from electricity.
[[Charge]] comes in tiny packets.
One proton carries one unit, about 1.6 x 10^-19 coulombs.
An electron carries the same amount with the opposite sign.

[[Current]] is the amount of charge that flows past a point each second.
One ampere is one coulomb per second.

$$ I = \frac{dQ}{dt} $$ {eq=2.1}

Read it as "current is the rate at which charge flows".
Q is charge in coulombs and t is time in seconds.

:::note
Math refresher: dQ/dt is a derivative, a rate of change.
It answers one question: how fast is Q changing right now?
If 3 coulombs flow past in 2 seconds at a steady pace, dQ/dt is 1.5 coulombs per second.
Speed is the everyday example: distance changed per unit of time.
In code, it is roughly (Q_now - Q_before) / dt for a tiny dt.
You will see many derivatives in this unit, and every one reads this way.
:::

In neurons, the moving charges are ions: sodium, potassium, calcium and chloride.
Neuron currents are tiny, so we measure them in picoamperes (pA), trillionths of an ampere.

## Ohm's law {#ohm}

[[Voltage]] is the push that drives charge from one place to another.
A [[resistance]] opposes the flow.
Ohm's law links the three:

$$ V = I R $$ {eq=2.2}

In words: the same current through a bigger resistance gives a bigger voltage.
V is in volts, I in amperes and R in ohms.
For example, 2 A through 3 ohms gives 6 V.

The [[conductance]] G is one over the resistance.
It says how easily current flows.
Its unit is the siemens (S); neurons use nanosiemens (nS), billionths of a siemens.

$$ I = G V $$ {eq=2.4}

{{figure 2.1}}

In the lesson's model cell, R = 80 megaohms (80 million ohms).
That is 0.08 mV per pA.
The units work out like this: 80 x 10^6 ohms times 10^-12 A is 8 x 10^-5 V, or 0.08 mV.
So 100 pA raises the steady voltage by 8 mV, from -65 to -57 mV.

{{try ohm_check}}

{{widget w_ohm}}

## Series and parallel {#parallel}

Put two resistors one after the other, in series, and their resistances add.

$$ R_{total} = R_1 + R_2 $$ {eq=2.5}

Put them side by side, in parallel, and their conductances add.

$$ G_{total} = G_1 + G_2 = \frac{1}{R_1} + \frac{1}{R_2} $$ {eq=2.6}

{{figure 2.2}}

A cell membrane has many leak channels working side by side.
So a bigger membrane, with more channels, has a bigger conductance and a smaller resistance.
That is why the same current moves a big cell's voltage less than a small cell's.

The lesson sets the cell's size with its capacitance c_m, in picofarads (pF).
You meet capacitance properly in the next lesson.
For now, treat c_m as a size knob: twice the area, twice the c_m.
In this model R = tau_m / c_m, with tau_m fixed at 20 ms.
So a bigger c_m means a smaller R.

In the lesson, doubling the area halves the voltage change from 8 mV to 4 mV.
Halving the area doubles it to 16 mV.

{{try half_area}}

:::book pages=41-46
:::
