import os
R = "/mnt/c/code/BioNet-tut-u56/tutorial/u06_isolated_neuron"
READERS = {}

READERS["t06_01_myelin"] = r"""# Myelin and the need for compartments

## Trees of cylinders {#compartments}

Chapter 6 models a whole neuron as a one-dimensional tree of short cylinders, called [[compartment]]s.
The book lists three advantages over the uniform grid of Chapter 5.
Each piece can have its own length, its own radius and its own channels.
And pieces can branch.

{{figure 6.3}}

A node of Ranvier is 3 um long; the internode next to it is 2000 um.
A uniform grid fine enough for the node would waste thousands of points on the internode.

## Wrapped in fat {#myelin}

Glial cells wrap many axons in [[myelin]], layer upon layer.
The gaps between wraps, the nodes of Ranvier, are packed with sodium channels.
Myelin lowers the membrane's capacitance and its leak.

{{figure 6.1}}

{{widget w_myelin}}

## Hop from node to node {#saltatory}

Under the myelin the voltage spreads passively and fast, like on a well-insulated cable.
At the next node it is still above threshold, so a new [[spike]] fires there.
The node behind is refractory, so the spike can only go forward.
The spike seems to jump: [[saltatory conduction]].

{{figure 6.2}}

{{widget w_saltatory}}

## The race {#race}

The book quotes about 2 m/s for unmyelinated cortical axons and up to 100 m/s for myelinated ones.
Bare axons speed up with the square root of their diameter, myelinated ones in proportion to it.

In the lab both axons are 2 um in radius.
The bare one conducts at 0.73 mm per ms.
Across the nodes, the myelinated one averages 8.7 mm per ms: twelve times faster.

{{try compare}}

Multiple sclerosis strips myelin from axons.
The bonus step shows what one bare internode does to conduction.

{{try demyelinate}}

:::book pages=203-207
:::
"""

READERS["t06_02_compartment_length"] = r"""# How long should a compartment be?

## The d-lambda rule {#d-lambda}

A compartment has one voltage.
So it should be short enough that the voltage hardly varies along it.

A static rule asks for compartments under 0.1 [[length constant]].
But fast signals decay over shorter distances than steady ones.
The book uses a frequency-dependent length constant, the d-lambda rule:

$$ \lambda_f \approx \frac{1}{2} \sqrt{\frac{2a}{\pi f r_L c_m}} $$ {eq=6.1}

For $a$ = 1 um, $r_L$ = 100 ohm cm, $c_m$ = 1 uF per cm2 and $f$ = 100 Hz, $\lambda_{100}$ = 0.40 mm (eqs 6.3-6.4).
A tenth of that is 0.04 mm: exactly the 40 um compartments of Chapter 5's axon.

{{widget w_dlambda}}

:::note
The book leaves an open question: which $r_m$ to use for the static $\lambda_{DC}$ (eq 6.2).
With the squid's $r_m$ = 3.34 kilo-ohm cm2 it comes out at 0.41 mm, close to $\lambda_{100}$.
:::

## Shrink until it stops changing {#convergence}

The lab cuts the same 4 mm axon into 10, 25, 50, 100 and 200 compartments.
With 10 pieces of 400 um the spike stumbles and arrives 1.5 ms late at 3 mm.
With 25 it is 0.3 ms late.
From 50 compartments on the speed changes by about 1% or less: the answer has converged.

{{try convergence}}

The same reasoning splits each 2 mm internode of the next lessons into ten 0.2 mm compartments.
One compartment per internode would pretend that the whole internode has one voltage.

:::book pages=207-208
:::
"""

READERS["t06_03_compartment_equation"] = r"""# The compartment equation

## Values at centres {#centres}

Shift Chapter 5's grid by half a step.
Now each grid point is the centre of a short cylinder, and the cylinders tile the cable end to end.
Each cylinder is a [[compartment]] with one voltage.

{{figure 6.4}}

{{widget w_compartment_grid}}

## The coupling conductance {#coupling}

Neighbouring compartments are joined by the core.
For compartment $\mu$ with neighbour $\mu'$, the coupling per unit area of $\mu$ is

$$ g_{\mu,\mu'} = \frac{a_\mu a_{\mu'}^2}{r_L L_\mu \left( a_{\mu'}^2 L_\mu + a_\mu^2 L_{\mu'} \right)} $$ {eq=6.11}

For equal compartments this is $a / (2 r_L L^2)$.
With $a$ = 1 um, $L$ = 40 um and $r_L$ = 100 ohm cm it is 31.25 mS per cm2 (eq 6.30).

{{figure 6.5}}

{{widget w_coupling}}

The book notes that $g_{\mu,\mu'}$ differs from $g_{\mu',\mu}$ when the compartments differ in size.
That looks like a mistake but is not.
The conductance $G$ between the two is symmetric.
Per square centimetre, though, the smaller compartment feels the same current more strongly.

:::erratum page=214
The book calls this quantity a "resistance density". It is a conductance density, in mS per cm2.
:::

:::optional title=Skip_the_maths
Each compartment then obeys an RC equation plus one coupling term per neighbour (eqs 6.5-6.13).
The Crank-Nicolson version gives a three-diagonal system again (eqs 6.14-6.27), with $\varphi_\mu g_{\mu,\mu'}$ in place of $\delta$.
:::

:::erratum page=213
Equation 6.24 writes $g_{\mu,\mu+1}$ where the membrane conductance $g_m$ is meant.
:::

## Same as the grid {#same}

Equal compartments are the grid of Chapter 5.
The lab builds the 6 mm cable once as one segment and once from three segments.
The two agree to the last digit and reproduce Fig 5.14: 8.93 mV at the input.
The book's pseudocode of Fig 6.19 regenerates the same figure.

{{figure 6.19}}

{{try equals_grid}}

:::erratum page=239
The cable of the Fig 6.19 listing has 241 compartments of 25 um: 6.025 mm, not the 5 mm the text suggests.
:::

## Thick meets thin {#junction}

Section 6.12.1 works out the coupling between unequal compartments (eqs 6.66-6.69).
It quotes $r_L$ = 34.5 ohm cm for squid and about 200 ohm cm for mammals.

The lab joins a 2 um cable to a 1 um cable and injects 100 pA at the join.
The voltage is continuous across the join.
It falls to 37% after 1 mm on the thick side, but after only 0.71 mm on the thin side.

{{try thick_thin}}

:::book pages=238-240
:::

:::book pages=208-214
:::
"""

READERS["t06_04_active_compartments"] = r"""# Active compartments

## The backbone {#backbone}

Give every compartment the [[Hodgkin-Huxley model]] channels.
Each compartment now has a voltage and three gates.
The voltages are coupled to their neighbours.
Each gate depends only on its own compartment's voltage.

{{figure 6.6}}

{{figure 6.7}}

{{widget w_coupling_graph}}

:::optional title=Skip_the_maths
The membrane current of compartment $\mu$ splits as $\sigma_{1,\mu} V_\mu - \sigma_{2,\mu}$, exactly as in Chapter 5 (eqs 6.31-6.34).
Crank-Nicolson again gives one three-diagonal system per step, rebuilt every step (eqs 6.35-6.47).
:::

:::erratum page=218
Equation 6.42 uses $\gamma^n$ where the new time level $\gamma^{n+1}$ belongs.
:::

## Same speed {#same-speed}

The lab rebuilds Chapter 5's axon from four segments of 40 um compartments.
Both ends are driven the way the book's listing does it, by changing the end rows (Fig 6.20).
The spike travels at 0.473 mm per ms and peaks at 37.9 mV, as before.

{{figure 6.20}}

{{try same_speed}}

:::note
The book's pseudocode for this part (Fig 6.20) has a few slips, inherited from Fig 5.22.
BioNet's engine follows the equations and is checked against an independent implementation.
:::

## Parallel gates {#gates}

Because gates are local, all of them can be updated at once, for example on a graphics card.
Only the voltage solve links compartments.

Locality also means that a stretch without sodium channels cannot carry a spike.
Tetrodotoxin (TTX), a puffer-fish poison, blocks them.
The lab poisons one segment and both spikes die at its edges.

{{try ttx}}

:::book pages=214-218
:::

:::book pages=240-242
:::
"""

READERS["t06_05_compartment_accuracy"] = r"""# One big compartment spoils the spike

## One odd piece {#odd-piece}

The book's Fig 6.8 takes the 4 mm axon and makes one compartment, at 1.06 mm, 200 um long instead of 40.
The axon is now 4.16 mm long.
Spikes start at both ends.

A [[compartment]] is assumed isopotential: one voltage throughout.
For a 200 um piece that assumption is poor.
The spike must charge the whole piece before it fires, so it stalls there.

{{figure 6.8}}

{{try distorted}}

In the lab, the long compartment fires 0.06 ms later than its mirror twin and peaks 0.9 mV higher.
In the uniform axon mirror twins match exactly.
The error stays local: the rest of the spike is unharmed.

## Values between centres {#interpolate}

We only know voltages at compartment centres.
A plot joins them with straight lines.
The book's Fig 6.8b shows the same data with values interpolated to the compartment boundaries, and the left peak looks clipped.
Near a big compartment, straight lines hide the true shape.

{{try shrink_it}}

:::book pages=219-220
:::
"""

READERS["t06_06_myelinated_axon"] = r"""# A myelinated axon

## Build it from tables {#tables}

The book's myelinated axon has three kinds of segment (Tables 6.1 and 6.2).

- Bare axon, 1.6 mm, at each end: 40 compartments of 40 um, channels at double density.
- Ten myelinated internodes of 2 mm: 10 compartments each, capacitance and leak times 0.005, no sodium or potassium channels.
- Nine nodes of 3 um between them: one compartment each, channels at ten times the density.

That is 189 compartments, about 23.2 mm, all 2 um in radius.

{{figure 6.9}}

{{widget w_myelin_table}}

:::erratum page=221
The text counts "80 nodes compartments". It means the 80 bare compartments, 40 at each end.
:::

:::erratum page=223
The text points to Table 4.2 for these values. Table 6.2 is meant; Table 4.2 holds the base Hodgkin-Huxley values that Table 6.2 scales.
:::

## Three snapshots {#snapshots}

At 2 ms the spike is still in the left bare segment.
At 4 ms most of the myelinated stretch is raised at once, rising toward the right.
At 6 ms the spike has reached the right bare segment.
Each node fires about 0.23 ms after the one before.

{{figure 6.10}}

{{try fig610}}

{{try node_times}}

## Making it fail {#failure}

The book had to double the channel densities in the bare segments (footnote 5).
Leaving the myelin, the voltage sags from about +40 toward -50 mV within about 1.5 ms.
The bare membrane must regenerate the spike inside that window.
With normal densities it cannot, and the spike fizzles.

{{try failure}}

## Vectors, not type tests {#implementation}

Section 6.5.1 compares two designs.
Objects that ask "am I a node?" at every step are simple but slow.
Vectors of properties, one entry per compartment, are fast and run in parallel.
BioNet's cable stores per-segment scale factors and expands them into vectors once.

:::optional title=Skip_the_maths
Section 6.5.2 starts to derive the myelin's capacitance.
About 200 wraps of membrane act like 200 capacitors in series, giving $c_m / 200$.
The book leaves the section unfinished; Table 6.2's factor 0.005 is that estimate (eqs 6.52-6.54).
:::

:::book pages=220-225
:::
"""

READERS["t06_07_branching"] = r"""# Branching cables and Hines numbering

## A tree of cylinders {#tree}

[[Dendrite]]s branch.
Treat each piece as a [[compartment]].
At a branch point, the currents from all neighbours must add up to zero: [[Kirchhoff's laws]] (eq 6.55).

## Number the tree {#numbering}

How you number the compartments decides how the matrix looks.
Hines numbering (book p. 226):

1. Pick one end compartment as the root.
2. Walk the tree depth-first from the root.
3. Number each compartment after all its children: post-order.

Then every compartment has exactly one parent, and the parent has the higher number.
The root gets the highest number.

{{figure 6.11}}

{{widget w_hines_numbering}}

With this numbering each row of the matrix has at most one entry right of the diagonal: the parent.
The book's explicit 4 by 4 example (Fig 6.12, eq 6.59) shows the pattern.
Forward Euler, backward Euler and Crank-Nicolson all keep it (eqs 6.56-6.63).

{{figure 6.12}}

:::erratum page=226
The caption of Fig 6.11 calls compartment 1 the root. The text and the matrix use compartment 6.
Either choice is valid after renumbering.
:::

When a long segment is split into many compartments, the same rule applies to every piece (Figs 6.13 and 6.14).

{{figure 6.13}}

## Current splits at a branch point {#branch-point}

The lab's Y-shaped dendrite has a steady input in one child.
The voltage is continuous across the branch point.
The current splits: some flows down the parent, some out into the other child.

{{try kirchhoff_branch}}

:::book pages=225-231
:::
"""

READERS["t06_08_branched_example"] = r"""# A branched dendrite responds

## The book's branched dendrite {#tree}

The book's example tree has four 1 mm segments of 40 compartments, 160 in all, numbered as in Fig 6.13.
It uses the passive cable of Fig 6.19 and puts the brief alpha input at compartment 61, in segment 2.
BioNet counts from 0, so that is index 60.

Two versions run side by side.
One clamps the three tips at 0, a Dirichlet [[boundary condition]].
The other seals them.

{{figure 6.15}}

{{try fig615}}

At 2.5 ms the clamped tree peaks at 5.7 mV at the input, the sealed one at 6.2 mV.
By 10 ms the sealed tree still holds 2.1 mV there.

## Reading a tree on a line {#plot}

Fig 6.15 lines up segments 1, 2, 3 and 4 from left to right on one axis.
At $x$ = 1 mm the end of segment 1 sits next to the tip of segment 2.
They are not connected, so the plot jumps there.
Along real connections the voltage is continuous.

{{try continuity}}

## The pseudocode {#code}

Section 6.15 gives the listings: the tree set-up (Fig 6.21), the D matrix with Dirichlet ends (Fig 6.22) and the A matrix (Fig 6.23).

:::erratum page=242
In Fig 6.22 one diagonal entry of D lacks its leading "1 -".
:::

:::erratum page=244
The caption of Fig 6.23 says sealed-end, but the listing sets up the Dirichlet A matrix. One of its lines also lacks a minus sign.
:::

:::book pages=231-233
:::

:::book pages=243-244
:::
"""

READERS["t06_09_hines_algorithm"] = r"""# Hines's algorithm

## A Hines matrix {#hines-matrix}

The book defines a Hines matrix by three properties (p. 233).
Its diagonal has no zeros.
Its pattern of zeros is symmetric.
Each row has at most one entry right of the diagonal, in the column of the compartment's parent.

The [[Hines algorithm]] stores it in a few vectors: the diagonal, the off-diagonal entries and a parent array $p$ (Fig 6.16).
For the six-compartment tree of Fig 6.11, $p$ = [3, 3, 6, 6, 6, 0].

{{figure 6.16}}

## Eliminate along parents {#eliminate}

Forward elimination walks from compartment 1 up to the root.
Each row is folded into its parent's row.
Only the parent's diagonal and right-hand side change (Table 6.3).

Back substitution starts at the root and walks back down.
Each compartment uses its parent's value (Fig 6.17).

{{widget w_hines}}

{{figure 6.17}}

:::erratum page=235
The back substitution in Fig 6.17 uses $x_{i+1}$. For a tree it must use $x_{p[i]}$, the parent's value. $x_{i+1}$ is only right for a chain.
:::

## Cost {#cost}

Both sweeps do a fixed amount of work per compartment: O(n) time, as for a chain (Fig 6.18).
A parent array and three vectors of length n are all the memory needed.
Diagonal dominance (eq 6.65) keeps the elimination stable, as in lesson t05_13.

The lab solves the same tree numbered from two different roots.
The voltages agree to 0.00001 mV: numbering changes the bookkeeping, never the answer.

{{try dense_equal}}

:::book pages=233-237
:::
"""

READERS["t06_10_whole_neuron"] = r"""# Assembling a neuron

## Put the pieces together {#assemble}

The book ends Chapter 6 by sketching a whole neuron (section 6.10).
Take the branched dendrite of lesson t06_08.
Enlarge one compartment into a [[soma]].
Replace a segment with an active [[axon]].

A sphere is awkward in a cable model, so section 6.10.1 uses a cylinder with the same surface area.
A sphere 20 um across has area $4 \pi r^2$; a cylinder of radius 10 um needs length 20 um to match.

The lab neuron: a soma, two passive dendrites of 1 mm and a 2 mm active axon, 131 compartments.

:::note
Our passive dendrites keep only the Hodgkin-Huxley leak, which pulls them toward -54 mV.
So they rest about 10 mV above a lone Hodgkin-Huxley soma. The lesson's conclusions do not depend on it.
:::

## Near or far? {#location}

A brief synaptic current of 400 pA next to the soma fires the cell.
The spike reaches the end of the axon at about 7.8 ms.
The same current at the far tip of a dendrite does almost nothing at the soma.

{{try near_fires}}

{{try far_input}}

The boss level asks you to fire the cell from the tip anyway.
It takes ten times the current, and the tip is driven far above any real synapse's reversal potential.
Real neurons solve this with many synapses at once, or with active channels in the dendrites.

{{try boss_tip}}

## Another way to write it {#delta-v}

Section 6.16 derives the same method a second way, solving for the change in voltage each step, as in Dayan and Abbott's textbook (eqs 6.70-6.104).
It covers a staggered algorithm (6.16.1) and the branched case (6.16.2).
The results are the same by construction.

:::erratum page=249
Equations 6.74 (page 243) and 6.89 give the injected current opposite signs. In this course a positive injected current always depolarises.
:::

## Where to go next {#next}

Real neuron shapes can be loaded from standard files such as NeuroML.
Synapses on dendrites and active dendritic channels make neurons rich computers.
Chapter 7 looks at spiking as a dynamical system.

:::further
- Mascagni MV, Sherman AS (1998) Numerical methods for neuronal modeling.
- Dayan P, Abbott LF (2001) Theoretical Neuroscience.
- Hines M (1984) Efficient computation of branched nerve equations.
:::

:::book pages=237-237
:::

:::book pages=243-251
:::
"""


def write():
    for k, v in READERS.items():
        with open(os.path.join(R, k, "reader.md"), "w") as f:
            f.write(v.lstrip("\n"))


if __name__ == "__main__":
    write()
