# The action potential, qualitatively

## Words for directions {#terms}
Neuroscientists measure from rest. **Depolarisation** moves the voltage up, toward zero. **Hyperpolarisation** moves it down. A current that depolarises is called **inward** (positive charge flowing into the cell), one that hyperpolarises is **outward**.

## Below and above threshold {#threshold}
Inject a steady current and watch. A small current charges the membrane like the RC circuit of Unit 2: the voltage rises and levels off. Push a little harder and something new happens: a full action potential, about 100 mV tall. Push much harder and the patch fires again and again.

{{figure 4.3}}

Fig. 4.3 shows the same story with growing current pulses. In BioNet, 200 pA only charges the patch, 230 pA fires one spike, and 700 pA fires a train. Here pA is a picoamp; 1000 pA make one nanoamp, nA.

## Positive feedback {#feedback}
Why so sudden? Sodium channels open when the voltage rises. Open sodium channels let sodium in, which raises the voltage further, which opens more channels. This **positive feedback** is the upstroke. It drives the voltage toward the sodium battery, about +50 mV.

## Shut-off and recovery {#gates}
First, a word for the channel's doors. Each channel has **gates** that open or shut with voltage. The model tracks one number per gate type, from 0 to 1: the fraction of those gates that are open. Sodium channels have an opening gate **m** and a closing gate **h**. Potassium channels have one opening gate, **n**. Lesson 4.4 gives the equations.

Two things end the spike.
1. Sodium channels do not stay open. Shortly after opening they **inactivate** (the h gate closes). While inactivated they cannot open again.
2. **Potassium channels** open too, but slowly (the n gate). They let potassium out, an outward current that pulls the voltage back down.

Probe m, h and n during a spike. m jumps first. Then h falls and n rises.

:::erratum page=126
The book calls the inactivated state of the sodium channel "deactivated". The usual word is **inactivated**: deactivation means the activation gate (m) closing again.
:::

## One brief kick {#pulse}
A classic way to start a spike is a strong, short pulse: 100 µA/cm² for 0.1 ms. On BioNet's 100 pF patch that is 10 nA. One kick, one spike. Look at the end of the trace: the voltage dips below rest before it recovers. This **after-hyperpolarisation** happens because potassium channels close slowly.

{{figure 4.4}}

## Refractory periods {#refractory}
Right after a spike, sodium channels are still inactivated: no stimulus can fire the cell. This is the **absolute refractory period**. Next, sodium channels recover but potassium channels are still open: a stronger stimulus can fire the cell. This is the **relative refractory period**.

{{widget w_paired_pulse}}

:::quote page=126 words=25
Sodium channels that have opened cannot remain open and this is the reason why the duration of the AP is only one or two milliseconds.
:::

The lesson sweeps the gap between two brief kicks.
Close kicks give one spike; from a gap of about 13 to 15 ms on, the second kick fires again.
A little later the cell can fire, but only for a stronger kick.

{{try paired_pulse}}

{{try relative_refractory}}

## Temperature {#temperature}
Hodgkin and Huxley worked at 6.3 °C. Gating is a chemical process, and chemistry speeds up with heat: roughly three times faster per 10 °C (a Q10 of 3). Over 20 °C that is 3 × 3 = 9 times; over 12.2 °C it is $3^{1.22} \approx 3.8$ times. A spike is about 2 ms wide at 6.3 °C and about 1 ms wide at 18.5 °C.

{{try q10_width}}

:::book pages=124-127
Read along: Maida, *Brain Simulation*, §4.3.3, pp. 124–127, and Table 4.2, p. 130.
:::
