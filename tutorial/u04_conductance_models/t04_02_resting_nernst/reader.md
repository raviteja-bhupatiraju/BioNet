# Why there is a resting potential: the Nernst equation

## Two forces {#two-forces}
Take a bath of salt water split by a membrane. Put more salt on the left. Now make the membrane pass sodium ions only.

{{widget w_diffusion}}

At first more sodium crosses left to right, simply because there is more of it on the left. This is **diffusion**: movement down a concentration gradient. But each sodium ion carries a positive charge. The right side becomes positive, the left negative, and the charges gather along the membrane. That voltage pulls sodium back to the left. This is **drift**: movement driven by an electric field.

Eventually the two flows match. Ions still cross, but equally in both directions. The voltage that remains is the **equilibrium potential** of sodium, also called its reversal potential. In a circuit it is drawn as a battery.

{{figure 4.2}}

## The Nernst equation {#nernst}
Walther Nernst wrote the balance as a formula:

$$ E_{ion} = \frac{RT}{zF} \ln\frac{[ion]_{out}}{[ion]_{in}} $$ {eq=4.2}

*R* is the gas constant (8.31 J/(mol K)), *T* the absolute temperature, *z* the ion's charge (+1 for sodium and potassium) and *F* Faraday's constant (about 96 000 C/mol). At 20 °C (293 K), *RT/F* is about 25.4 mV. Concentrations are in mM (millimolar, thousandths of a mole per litre). Only the **ratio** of concentrations matters, and only through its logarithm. Equal concentrations give ln 1 = 0, so no battery at all.

**Math refresher: the natural log.** $\ln x$ answers "e to what power gives x?" (e ≈ 2.718). So $\ln 1 = 0$, $\ln$ of a number above 1 is positive, and $\ln$ of a number below 1 is negative. Multiplying the ratio by 10 adds about 2.3 to the log, whatever the starting ratio. That is why a tenfold gradient is worth about 25.4 × 2.3 ≈ 58 mV. Worked example: $\ln(20/400) = \ln 0.05 \approx -3.0$, so $E_K \approx 25.4 \times (-3.0) = -76$ mV.

{{widget w_nernst}}

## The squid's two batteries {#batteries}
The squid axon's concentrations are:

- Sodium (Na⁺): 50 mM inside, 440 mM outside, E = +55.2 mV at 20 °C.
- Potassium (K⁺): 400 mM inside, 20 mM outside, E = −75.9 mV at 20 °C.

:::erratum page=124
The sentence before eq 4.4 says the potassium potential is "−80 millivolts", but the book's own calculation in eq 4.4 gives −75.9 mV. BioNet's **Ion battery (Nernst potential)** component (with the textbook's constants) gives −76.0 mV. Trust the calculation.
:::

:::erratum page=123
Footnote 7 says a valence of ±1 corresponds to 6.2 × 10⁻¹⁹ coulombs. The charge of one ion with valence ±1 is 1.6 × 10⁻¹⁹ C (6.2 × 10¹⁸ such charges make one coulomb).
:::

## Rest follows E_K, partly {#rest-follows}
At rest the membrane passes mostly potassium. So the resting potential (−65 mV) sits much closer to E_K than to E_Na. But not on it: a few sodium and leak channels pull the other way. It is a tug-of-war, and potassium is winning.

Change E_K in the model and watch. From −77 to −90 mV, rest moves by only about 3 mV. From −77 up to −60 mV, the patch even starts to fire by itself. Doctors know this effect: too much potassium in the blood depolarises heart and nerve cells. To **depolarise** is to make the inside less negative, closer to 0 mV.

## The pump's job {#pump}
Why do the concentration differences not run down? The **sodium-potassium pump** spends energy to push sodium out and potassium in. Roughly half of a neuron's energy goes to this job. The pump keeps the batteries charged; the channels decide the voltage.

The appendix of the chapter recalls the background: moles, Avogadro's number, Faraday's constant and the gas constant.

:::further
- Sterratt D, Graham B, Gillies A, Willshaw D (2011) Principles of Computational Modelling in Neuroscience.
- Hille B (2001) Ion Channels of Excitable Membranes.
- Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology.
:::

:::book pages=120-124
Read along: Maida, *Brain Simulation*, §4.3–4.3.2, pp. 120–124, and appendix §4.7.2, p. 143.
:::
