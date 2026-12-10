# Charging toward a battery

## An ideal battery {#battery}

An ideal battery holds a fixed voltage E, whatever you connect to it.
Put one in series with the resistor of an RC circuit.
Now the capacitor no longer drains to zero.
It charges toward E.

$$ C \frac{dV}{dt} = -\frac{V - E}{R} $$ {eq=2.17}

In words: the voltage moves toward E, and it moves faster the farther away it is.
V - E is the gap between where the voltage is and where it is headed.
If V is below E the slope is positive, so V climbs; if V is above E, it falls.
When V equals E the slope is zero and nothing changes.

## The charging curve {#charging}

From an empty capacitor, the voltage climbs toward E.

$$ V(t) = E\,(1 - e^{-t/\tau}) $$ {eq=2.20}

After one time constant it has covered 63 percent of the way.
That 63 percent is 1 - e^-1 = 1 - 0.368, the part of the gap that is gone.
After five it has covered more than 99 percent.

{{figure 2.5}}

In the lesson, cell A plays the circuit.
Its input acts as a 10 mV battery above its resting voltage of -65 mV.
Why a current acts like a battery: by Ohm's law, a steady current I through R adds I R to the end point.
So the cell heads for -65 + 10 = -55 mV.
With $\tau$ = 3.6 ms it reaches -58.68 mV after 3.6 ms.

{{try charge_curve}}

## Two jobs {#two-jobs}

The battery and the time constant do different jobs.
The battery decides where the voltage ends up.
The time constant $\tau$ = R C decides how fast it gets there.

Cell B has $\tau$ = 20 ms.
Given 125 pA, it heads for the same -55 mV as cell A.
It just gets there more slowly.

{{try same_end_slower}}

Compare this with the discharge of the last lesson.
The curve has the same shape.
It is only centred on E instead of zero.

## Starting above the battery {#start-above}

Start the capacitor at 2E, twice the battery voltage.
Now the voltage falls toward E.

$$ V(t) = E\,(1 + e^{-t/\tau}) $$ {eq=2.21}

With E = 10 mV, the voltage is 13.68 mV after one time constant.
From any start, each time constant removes 63 percent of the remaining gap.
One formula covers every case: V(t) = E + (V0 - E) e^(-t/tau), where V0 is the start.
It reads "the end point, plus a gap that shrinks exponentially".

{{try start_above}}

:::book pages=52-53
:::
