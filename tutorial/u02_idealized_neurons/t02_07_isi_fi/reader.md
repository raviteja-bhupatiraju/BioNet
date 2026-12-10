# Interspike interval, rheobase and the f-I curve

## Solve for the interval {#isi-formula}

The time between two spikes is the [[interspike interval]], T.
For the integrate-and-fire neuron we can compute it.

Textbook formulas often measure the voltage from rest and let the cell reset to rest.
So in its formulas, $V_{th}$ is the threshold's height above rest.
The lesson's controls show absolute voltages instead, such as -50 mV.
To use such formulas, always subtract rest first: height = $V_{th}$(control) - $E_{rest}$.
For a -50 mV threshold on a cell resting at -65 mV, the height is -50 - (-65) = 15 mV.
A spike comes when the climbing voltage reaches the threshold.

$$ V_{th} = R I_{inj}\,(1 - e^{-T/\tau}) $$ {eq=2.28}

This is the charging curve, set equal to the threshold at the moment T.
Solve for T:

$$ T = \tau \ln\frac{R I_{inj}}{R I_{inj} - V_{th}} $$ {eq=2.29}

With the absolute threshold from the controls, the same formula reads

$$ T = \tau \ln\frac{R I_{inj}}{R I_{inj} - (V_{th} - E_{rest})} $$

In words: the interval is tau times the log of "the whole climb over the part left after threshold".
A bigger current makes that ratio closer to 1, so the log and the interval shrink.

Worked example: tau = 20 ms, R I = 20 mV, rest -65 mV, threshold -50 mV.
The height is 15 mV, so the part left after threshold is 20 - 15 = 5 mV.
T = 20 ln(20 / 5) = 20 ln 4 = 20 x 1.386 = 27.7 ms.

:::note
Math refresher: ln is the natural logarithm, the inverse of e.
If e^x = y, then ln(y) = x.
So ln(e) = 1, ln(1) = 0, and ln(e^2) = 2.
We need it whenever we ask "how long until an exponential curve reaches a value?"
:::

{{widget w_isi}}

## A handy choice: T equals tau {#isi-tau}

Pick the threshold at $(1 - 1/e)$ of $R I_{inj}$, which is 63.2 percent of the way.
Then the fraction inside the logarithm is e, and T is exactly one time constant.

$$ T = \tau \ln(e) = \tau $$ {eq=2.33}

In the lesson, $R I_{inj}$ = 20 mV, so the threshold sits 12.64 mV above rest.
On the controls that is -65 + 12.64 = -52.36 mV.
The cell fires every 20.1 ms.
That is $\tau$ = 20 ms plus up to one 0.1 ms step to notice the crossing.
A threshold at $(1 - 1/e^2)$ gives T = 2$\tau$ = 40 ms instead.

{{figure 2.8}}

{{try isi_2tau}}

## The f-I curve {#f-i}

Add a refractory period and the interval grows by $t_{ref}$.
The firing rate is one over the interval.
For example, an interval of 25 ms gives 1 / 0.025 s = 40 Hz.

$$ f(I_{inj}) = \frac{1}{t_{ref} + \tau \ln\frac{R I_{inj}}{R I_{inj} - V_{th}}} $$ {eq=2.32}

The rate is zero below the [[rheobase]].
Just above it, the rate shoots up.
Without a refractory period, the rate keeps climbing almost in a straight line.
With one, the curve bends and can never pass $1/t_{ref}$, which is 500 Hz for 2 ms.
A plot of rate against current is called an [[f-I curve]].

{{figure 2.7}}

The lesson measures six points on two curves.
At 5000 pA the cell without rest fires 909 times per second; the cell with a 2 ms rest fires 323 times.

{{try fi_two_curves}}

## Reading Fig. 2.7 {#fig-2-7}

:::erratum page=57
The caption of Fig. 2.7 gives $t_{ref}$ = 0.2 s for both dashed curves.
For the 'realistic' curve (b), with $\tau$ = 10 ms, rates of hundreds of spikes per second need a refractory period near 0.2 ms.
A 0.2 s rest would cap the rate at 5 Hz.
:::

## Real neurons are not clocks {#irregular}

Under a constant input, the integrate-and-fire cell fires with perfect regularity.
Real neurons in the living brain fire irregularly.
The irregularity seems to come mainly from irregular input, not from noise inside the cell.
Lesson 2.12 makes such irregular input.

:::book pages=57-59
:::
