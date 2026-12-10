# NMDA receptors: the coincidence detector

## Two keys for one lock {#nmda}

The [[NMDA receptor]] is a glutamate channel, like the AMPA channel.
When open it passes sodium and potassium.
But at rest a magnesium ion plugs its pore.
Glutamate alone cannot open it.
The membrane must also be depolarised, raised well above rest ([[depolarisation]]), which pushes the magnesium out.
Two conditions must hold at once.

{{widget w_mg_block}}

The magnesium block needs a formula of its own.
The widget uses a common one from Jahr and Stevens (1990).

{{try one_vs_many}}

The simulator also has a real NMDA synapse: **Coincidence-detecting synapse (NMDA)** in the palette.
It uses the same block formula.
Glutamate binds for a long time, about 100 ms.
The block is decided again at every moment by the voltage.

{{try coincidence}}

Experimenters remove magnesium from the bath to reveal NMDA currents.
You can do the same.

{{try mg_free}}

## Calcium and the Hebbian reading {#calcium}

An open NMDA channel also lets calcium in.
Calcium starts the chemical chain that changes the synapse.
Glutamate at the synapse means the presynaptic cell fired.
A depolarised membrane means the postsynaptic cell is active.
So the channel opens only when both cells are active together.
That is exactly Hebb's condition, built into a molecule.

## The spike travels back {#bpap}

When a cell fires, the spike also spreads back from the cell body into the dendrites.
This back-propagating action potential tells each synapse that the cell fired.
It depolarises the dendrite and helps unblock NMDA channels at synapses that were just active.
The next runs use ready-made neurons with real [[dendrite]]s, built from connected compartments; unit 6 shows how.
A passive dendrite, one with no voltage-gated channels, cannot carry it far: the voltage just leaks away along it.
The dendrite needs its own sodium channels to rebuild the spike as it goes.

{{try bpap_dendrite}}

## Where inhibition sits {#veto}

Excitatory synapses are spread over the whole dendritic tree.
Many inhibitory synapses sit on the cell body or at the base of the dendrites.
There they have a kind of veto.
All excitation from the tree must pass the cell body, where the spike starts.
So a small inhibitory input there can cancel a large excitatory input.
The same inhibition far out on another dendrite does little.

{{try veto}}

## Induction and expression {#early-late}

Induction is the trigger: calcium starts the process.
Expression is the lasting change that follows.
Early LTP appears at once but fades within an hour.
Late LTP needs new proteins, made on orders from the genes and shipped to the synapse.
That can take days.
Often the lasting change is extra AMPA receptors at the synapse.
A typical synapse holds about 20 NMDA and 10 to 50 AMPA receptors.

There is no standard equation for this.
The simulator's synapse **Short and long memory (early and late LTP)** follows the idea of synaptic tagging.
A strong enough early change marks the synapse and calls for proteins.
Tag and proteins together build the late change.
Its clock is compressed: one second stands for about an hour.

{{try early_late_lab}}

:::further
Jahr CE, Stevens CF (1990) Voltage dependence of NMDA-activated macroscopic conductances predicted by single-channel kinetics.
Stuart GJ, Sakmann B (1994) Active propagation of somatic action potentials into neocortical pyramidal cell dendrites.
Koch C, Poggio T, Torre V (1983) Nonlinear interactions in a dendritic tree.
Frey U, Morris RGM (1997) Synaptic tagging and long-term potentiation.
Clopath C, Ziegler L, Vasilaki E, Busing L, Gerstner W (2008) Tag-trigger-consolidation.
:::

:::book pages=108-111
:::
