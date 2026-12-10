# Columns, minicolumns and maps

## Columns {#columns}

Push a thin electrode straight down through the visual cortex.
Most cells you meet respond best to an edge at the same angle.
Move the electrode sideways and the preferred angle turns slowly.
It shifts by about 10 degrees for every 50 micrometres.
A full half-turn takes 0.5 to 1 mm.

{{figure 1.11}}

{{widget w_cortex_layers}}

Such vertical groups of cells with shared preferences are called columns.
A group of columns that covers every angle for one spot of the visual field is a hypercolumn.

Columns may be general-purpose circuits.
In ferrets, input from the eyes was rewired to the hearing cortex.
That cortex then learned to process vision.

## Minicolumns {#minicolumns}

Columns are built from smaller units called [[minicolumn]]s.
A minicolumn is a thin cylinder 40 to 50 micrometres wide.
It holds 80 to 100 neurons, spanning layers II to VI.
Vernon Mountcastle proposed that it is the basic repeating unit of the cortex.

{{figure 1.12}}

{{figure 1.13}}

Inside a minicolumn, pyramidal cells excite each other and their neighbours.
Inhibitory cells, such as basket and chandelier cells, hold them in check.
About 15 to 20 percent of cortical neurons are inhibitory.

Roger Traub built a model of a whole thalamocortical column with about 3,560 neurons in layers.
The lesson runs a column of the same size.
The thalamus is a relay station deep in the brain that passes sensory input up to the cortex.
Input from the thalamus enters layer IV, and the activity climbs to layers II/III and then V.
Build a network of 10,000 cells in the sandbox to earn the Big Network badge.

{{try big_column}}

## Why inhibition matters {#inhibition}

Excitatory cells that excite each other form a loop.
Without brakes, activity in such a loop can grow until every cell fires flat out.
In a brain that would be a seizure.
Cells firing at their maximum also carry little information.

The lesson uses a network of 400 excitatory and 100 inhibitory cells.
With inhibition, the cells fire about 10 times per second at irregular moments.
Silence the inhibitory cells and the excitatory ones jump to about 140 Hz (spikes per second).
They fire like clocks.

{{try no_brakes}}

## Maps of the world {#maps}

The retina is the sheet of light-sensitive cells at the back of the eye.
Neighbouring cells in the retina look at neighbouring points in the world.
This order is kept in the thalamus and in V1.
Such an arrangement is called a topographic map.
The centre of gaze gets much more cortex than the edges.

{{figure 1.14}}

## Centre and surround {#receptive-fields}

Each visual neuron responds to light in a small patch of the visual field.
That patch is its [[receptive field]].
Many cells in the retina have a centre and a ring-shaped surround that work against each other.
An on-centre cell fires most for a bright spot with a dark ring around it.
An off-centre cell prefers the opposite.

{{figure 1.15}}

{{widget w_receptive_field}}

The lesson builds a row of five inputs and three cells.
Each cell is excited by the input straight above it and inhibited by the two inputs beside it.
A spot on the centre makes the middle cell fire fast, a ring silences it, and light everywhere hardly moves it.

{{try rf_spot}}

:::book pages=29-37
:::
