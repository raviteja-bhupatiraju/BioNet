# From circuits to a patch of membrane

## Two styles of model {#two-styles}
In Unit 2 you met the integrate-and-fire neuron. It charges like a capacitor. When its voltage hits a threshold, the program draws a spike and resets it. The spike is a rule, written by hand.

Unit 4 starts a different family: **conductance models**. Here every variable and every parameter stands for something physical. There are currents carried by ions (charged atoms such as sodium, Na⁺, and potassium, K⁺). There are **ion channels**, protein pores that let those ions through the membrane. And there are batteries made by concentration differences.

One word will come up constantly: **conductance**. It says how easily current flows through a channel. It is the inverse of resistance ($g = 1/R$), measured in siemens (S). A channel that is wide open has a high conductance; a closed one has zero. The spike is not written by hand. It comes out of the equations.

The classic member of the family is the Hodgkin-Huxley model of the squid giant axon. It earned its authors the 1963 Nobel Prize, and almost every later biophysical neuron model is built on it.

## A small patch of membrane {#compartment}
Real neurons branch like trees. Modellers cut them into small pieces called **compartments**. Each compartment is a patch of membrane, small enough that its voltage is the same everywhere inside it.

:::quote page=120 words=7
such models are sometimes called isopotential neurons.
:::

In this unit we study one such patch. BioNet's **Ion-channel neuron (Hodgkin-Huxley)** component is a patch of 0.01 mm². Membrane stores about 1 µF of charge-holding capacitance per cm², so this patch has a capacitance of 100 pF (picofarads, $10^{-12}$ F). Units 5 and 6 connect many patches with resistors to make cables and whole cells.

## Left alone, it rests {#rest}
Start the patch at −65 mV with no input. Nothing happens: the voltage stays put. At this voltage the currents through the different channels cancel exactly. That balance is the **resting potential**. In Lesson 4.2 you will see where it comes from.

## Where is the threshold? {#no-threshold}
Look at the Docs page of **Ion-channel neuron (Hodgkin-Huxley)**. You will not find a threshold that triggers a spike. The parameter `v_detect` only tells BioNet when to put a dot in the raster: when the voltage rises through 0 mV. `v_rearm` waits for the voltage to fall below −30 mV, so that one action potential gives one dot.

## Why not always use Hodgkin-Huxley? {#tradeoff}
Detail has a price. A Hodgkin-Huxley patch needs four coupled equations (each one's rate depends on the others) and small time steps. An integrate-and-fire neuron needs one equation and a rule. Conductance models sit between the two extremes: the idealized models of Unit 2 and, later, reduced dynamical models (Unit 7).

:::book pages=119-120
Read along: Maida, *Brain Simulation*, §4.1–4.2, pp. 119–120.
:::
