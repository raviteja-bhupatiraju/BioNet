# Rheobase, repetitive firing and type II neurons

## Rheobase {#rheobase}
The smallest steady current that fires a neuron at all is its **rheobase**. For the classic squid patch it is about 2.3 µA/cm², 230 pA in BioNet. The patch fires one spike right after the current switches on and then stays quiet (Fig. 4.10).

## How slowly can it fire? {#onset}
Raise the current further. Up to about 620 pA the patch still fires only a few spikes at the start, then stops. At 630 pA it suddenly fires forever, at about 52 Hz (hertz, spikes per second). Ten picoamps separate silence from 52 spikes per second. To turn an interval into a rate, divide it into 1000 ms: a 19-ms interval gives 1000/19 ≈ 52 Hz.

{{figure 4.10}}

:::erratum page=141
The book counts "about 6 spikes over 100 milliseconds" and concludes a lowest rate of 60 Hz. Six spikes in 100 ms include the first spike at 2.6 ms; the intervals are 19 ms, so the steady rate is about 52 Hz. The book's own reference program gives the same six spikes.
:::

## A narrow range {#range}
Triple the current to 1890 pA and the rate rises only to about 85 Hz. Big changes in input, small changes in rate. A plot of rate against current is called an **f-I curve**. A neuron with this behaviour is called **type II**.

:::quote page=141 words=19
This neuron is known as a type II neuron because its biologically observed range of firing frequencies is low
:::

## The LIF is different {#lif}
The leaky integrate-and-fire neuron of Unit 2 behaves the other way. Just above its rheobase (187.5 pA) it charges slowly toward threshold, and the interval

$$ T = t_{ref} + \tau \ln\frac{RI - (V_{reset} - V_{rest})}{RI - (V_{th} - V_{rest})} $$

grows without bound as RI approaches the threshold distance. Why? The bottom of the fraction shrinks toward zero, so the fraction, and its log, grow huge. A huge interval means a rate near zero. At 190 pA it fires about 10 times per second; closer to rheobase it fires even slower. Neurons whose rate starts from zero are called **type I**.

## Why does it matter? {#why}
A type II neuron near threshold is a switch: silent, or fast. Weak inputs are not coded by its rate. Unit 7 explains the jump: the resting state loses stability in a Hopf bifurcation, and a large oscillation with a finite frequency takes over. A bifurcation is a sudden change in behaviour as a parameter, here the current, crosses a critical value.

:::book pages=140-141
Read along: Maida, *Brain Simulation*, §4.5, pp. 140–141, Figure 4.10.
:::
