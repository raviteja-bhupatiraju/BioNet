# Implementing STDP: direct and trace methods

## Updates happen at spikes {#direct}

STDP changes a synapse only at spikes.
A postsynaptic spike triggers potentiation (strengthening): look back at recent presynaptic spikes.
A presynaptic spike triggers depression (weakening): look back at recent postsynaptic spikes.

The direct method sums the window over those pairs.
It needs a list of recent spike times, 50 to 100 ms long.

{{figure 3.9}}

In the example the strength starts at $K = 2$ nS/ms with $\tau_\alpha = 2$ ms.
The first conductance peak is $K\tau_\alpha/e = 1.47$ nS.
$K$ steps up at postsynaptic spikes and down at presynaptic ones.

## The trace method {#trace-method}

Each synapse keeps two traces instead of lists.
Each trace decays exponentially and jumps at spikes.
The jump is written with a Dirac delta, an infinitely thin pulse of area one:

$$ \int_{-\infty}^{\infty} \delta(t)\, dt = 1 $$ {eq=3.32}

The integral sign $\int$ means the area under the curve, here over all time.
So the equation says the pulse has area 1, however thin it is.
In code you never build the pulse: at the spike you simply write trace += 1.

{{widget w_delta}}

Between spikes the traces decay exactly, as in lesson 3.6.
At each event the strength changes by the value of the right trace.
In code, per synapse: a post spike does K += K x (A_ltp/100) x ltp_trace, a pre spike does K -= K x (A_ltd/100) x ltd_trace.
The LTP trace counts recent pre spikes; the LTD trace counts recent post spikes.

:::erratum page=104
In eq. 3.30 the LTP trace is driven by postsynaptic spike times $t_j^f$, but the text says presynaptic.
The LTP trace must jump at presynaptic spikes and be read at postsynaptic spikes; the LTD trace the other way round.
Eq. 3.37 also adds the trace to $K$ directly.
To match the multiplicative rule, the change must be $K$ times the trace, with a minus sign for LTD.
:::

:::book pages=102-106
:::
