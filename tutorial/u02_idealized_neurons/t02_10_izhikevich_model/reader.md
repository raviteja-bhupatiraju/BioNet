# Izhikevich's simple model: three cortical cells

## Two coupled variables {#model}

Eugene Izhikevich designed a model that is almost as cheap as integrate-and-fire.
Yet it can fire in many cortical patterns.
It has two variables.
V is the membrane voltage.
U is a slow [[recovery variable]], a current that builds up with activity and pushes back.
Think of the cell's state as a struct with two fields, v and u.
Each time step updates both, and each update reads the other field.
That is what "coupled" means.

$$ C \dot V = k (V - V_{rest})(V - V_{thresh}) - U + I_{inj} $$ {eq=2.46a}

$$ \dot U = a\,[\,b (V - V_{rest}) - U\,] $$ {eq=2.46b}

As before, a dot means a rate of change: $\dot V$ is dV/dt.
k scales how strongly V runs away, in pA per mV squared.
a sets how fast U follows (a small a means a slow U), and b sets how strongly U tracks V.

The first equation has a quadratic term: two brackets multiplied together.
The product is negative when V lies between $V_{rest}$ and $V_{thresh}$, and positive outside that range.
Below $V_{thresh}$ it pulls V back toward rest.
Above $V_{thresh}$ it makes V run away upward, like the rising edge of a spike.
The second equation says U slowly chases the value b (V - V_rest).
So while the cell is active, U grows and holds V down.

## The reset {#reset}

When V reaches a cut-off, $V_{peak}$, the model resets.

$$ \text{if } V \ge V_{peak}: \quad V \leftarrow c, \quad U \leftarrow U + d $$ {eq=2.47}

The arrow means assignment, as in code: set V to c, and add d to U.

So $V_{peak}$ is not a threshold.
The run-away has already begun; $V_{peak}$ just marks where to stop drawing the spike.

There is no refractory timer.
Right after a spike, U is high and V is low, so the cell cannot fire again at once.
The pause comes from the dynamics themselves.

## Three cortical cells {#types}

Three published parameter sets give three common cell types.
The lesson switches a current on at 30 ms, as in published Fig. 2.12.

- The [[regular spiking]] cell gets 85 pA and fires a slow, even train. The lesson asks you to guess how many spikes fit in 300 ms.
- The [[intrinsic bursting]] cell gets 550 pA. Watch how its first spikes differ from its later ones.
- The [[chattering]] cell gets 600 pA. It fires fast groups of spikes, about every 33 ms.

{{figure 2.12}}

{{try rs}}

{{try ib}}

## What c and d do {#c-and-d}

The reset parameters shape the firing pattern.
c sets where V restarts after a spike.
A high c restarts V near the run-away point, so the next spike follows quickly.
d sets how much U jumps at each spike.
A large d makes each spike tire the cell more.

In the challenge, a cell with the burster's parameters resets deep, at -75 mV.
It fires an ordinary slowing train.
Your task is to find a reset that turns it into a burster.
Think about where V should restart so that a second spike follows at once.

{{try make_burster}}

:::book pages=65-67
:::
