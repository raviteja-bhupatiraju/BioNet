# Review: IF, Izhikevich and HH side by side

## Three ways to make a spike {#side-by-side}
You now know three point-neuron models. "Point" means the whole cell is one compartment with one voltage: no dendrites, no axon.

- **Integrate-and-fire:** one equation plus a threshold rule and reset. It starts firing at rheobase at any low rate.
- **Izhikevich:** two equations; a quadratic upswing is cut off and reset. Its onset depends on the parameters (type I for the regular-spiking, RS, cell).
- **Hodgkin-Huxley:** four equations; sodium and potassium channels make the spike. It starts abruptly at about 52 Hz (type II), and its parameters can be measured in a lab.

Run them together with steady inputs. The LIF trace never goes above −50 mV; its spikes are only events in the raster. The Izhikevich cell climbs to its cut-off at 30 mV and is reset in the same step, so the recorded trace peaks lower. Only Hodgkin-Huxley draws the whole waveform. Its first spike from rest peaks near +40 mV; later spikes start from the after-hyperpolarisation, with some sodium channels still inactivated, and peak near +31 mV.

## What each costs {#costs}
Izhikevich (2004) counted operations per neuron and millisecond: about 5 for a LIF cell, 13 for his model, about 1200 for Hodgkin-Huxley. BioNet's performance panel shows the real cost on your computer, in nanoseconds per neuron-step.

## Further reading {#reading}
For further reading, try these works. Sterratt et al. explain the physics of diffusion and drift. Hille is the classic text on channels. Hobbie and Koch stress the physics, and Schiff retraces how Hodgkin and Huxley reasoned.

:::further
- Sterratt D, Graham B, Gillies A, Willshaw D (2011) Principles of Computational Modelling in Neuroscience.
- Hille B (2001) Ion Channels of Excitable Membranes.
- Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology.
- Hobbie RK (1997) Intermediate Physics for Medicine and Biology.
- Koch C (1999) Biophysics of Computation.
- Schiff SJ (2012) Neural Control Engineering.
- Gerstner W, Kistler WM (2002) Spiking Neuron Models.
- Wilson HR (1999) Spikes, Decisions, and Actions.
- Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve.
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
:::

## Choose a model {#choose}
There is no best model, only a best model for a question. A million cells in a network: the cheapest that keeps timing. A drug that blocks sodium channels: a model with a sodium conductance. Bursting cells in a rhythm: a cheap model with rich patterns.

For more practice, open the lab lesson *The squid axon: why firing starts at 52 Hz, never lower* (`lessons/12_book_ch4_hh`).

:::book pages=141
Read along: Maida, *Brain Simulation*, §4.6, p. 141, and §2.4.3, p. 69.
:::
