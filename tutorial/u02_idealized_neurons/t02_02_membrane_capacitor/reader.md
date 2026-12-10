# The membrane is a capacitor

## Two plates and an insulator {#plates}

A capacitor stores charge.
It is two conductors separated by a thin insulator.
A cell has exactly this shape.
The salty fluids inside and outside conduct electricity.
The membrane between them, made of fatty lipids, insulates.
It is only about 7 nanometres thick.

{{figure 2.3}}

## Charge and voltage {#q-cv}

Move a charge Q from one side of a capacitor to the other and a voltage appears.
The [[capacitance]] C says how much charge it takes per volt.

$$ C = \frac{Q}{V} $$ {eq=2.7}

Capacitance is measured in farads (F).
Cells are small, so we use picofarads (pF), trillionths of a farad.

Now let a current I flow onto the capacitor.
The charge grows, so the voltage grows at a steady rate.

$$ I = C \frac{dV}{dt} $$ {eq=2.11}

Read it as "current sets how fast the voltage climbs".
dV/dt is the slope of the voltage, its rate of change (see the refresher in the last lesson).
Rearranged, dV/dt = I / C: more current means a steeper climb, more capacitance a gentler one.
Think of filling a bucket: the current is the tap, and C is how wide the bucket is.
In code, one small time step is `v += (I / C) * dt`.

Here is a handy fact about neuron units.
One picoampere into one picofarad changes the voltage by one millivolt per millisecond.
The pico parts cancel: 1 pA / 1 pF is 1 volt per second, which is the same as 1 mV per ms.

{{widget w_capacitor}}

## The slope of the voltage {#slope}

The lesson's model cell has C = 250 pF.
A current of 250 pA should raise its voltage at 1 mV per ms.
After 2 ms it has risen by 2.0 mV.
After 10 ms it has risen by 9.75 mV instead of 10.
The small shortfall is the leak, which starts to matter as the voltage rises.

{{try slope_check}}

Double the capacitance and the slope halves.
A current cannot change a voltage instantly; it only sets how fast the voltage moves.
That is one reason neurons respond with a delay.

Real membranes have about 1 microfarad per square centimetre.
So a bigger cell has a bigger capacitance and charges more slowly.

## A resting battery {#rest}

A living cell does not rest at 0 mV.
It rests near -65 mV.
This [[resting potential]] comes from differences in ion concentrations across the membrane.
A concentration is how crowded an ion is; for example, there is far more potassium inside a cell than outside.
They act like small batteries.
Unit 4 shows where they come from.

:::book pages=46-48
:::
