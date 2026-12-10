import os
from lib import TUT

U = "u02_idealized_neurons"
R = {}

R["t02_01_charge_ohm"] = r"""# Charge, current, voltage and Ohm's law

## Charge and current {#charge}

A neuron is an electrical device, so we need a few words from electricity.
[[Charge]] comes in tiny packets.
One proton carries one unit, about 1.6 x 10^-19 coulombs.
An electron carries the same amount with the opposite sign.

[[Current]] is the amount of charge that flows past a point each second.
One ampere is one coulomb per second.

$$ I = \frac{dQ}{dt} $$ {eq=2.1}

In neurons, the moving charges are ions: sodium, potassium, calcium and chloride.
Neuron currents are tiny, so we measure them in picoamperes (pA), trillionths of an ampere.

## Ohm's law {#ohm}

[[Voltage]] is the push that drives charge from one place to another.
A [[resistance]] opposes the flow.
Ohm's law links the three:

$$ V = I R $$ {eq=2.2}

The [[conductance]] G is one over the resistance.
It says how easily current flows.

$$ I = G V $$ {eq=2.4}

{{figure 2.1}}

In the lesson's model cell, R = 80 megaohms.
That is 0.08 mV per pA.
So 100 pA raises the steady voltage by 8 mV, from -65 to -57 mV.

{{try ohm_check}}

{{widget w_ohm}}

## Series and parallel {#parallel}

Put two resistors one after the other, in series, and their resistances add.

$$ R_{total} = R_1 + R_2 $$ {eq=2.5}

Put them side by side, in parallel, and their conductances add.

$$ G_{total} = G_1 + G_2 = \frac{1}{R_1} + \frac{1}{R_2} $$ {eq=2.6}

{{figure 2.2}}

A cell membrane has many leak channels working side by side.
So a bigger membrane, with more channels, has a bigger conductance and a smaller resistance (pp. 45-46).
That is why the same current moves a big cell's voltage less than a small cell's.

In the lesson, doubling the area halves the voltage change from 8 mV to 4 mV.
Halving the area doubles it to 16 mV.

{{try half_area}}

:::book pages=41-46
:::
"""

R["t02_02_membrane_capacitor"] = r"""# The membrane is a capacitor

## Two plates and an insulator {#plates}

A capacitor stores charge.
It is two conductors separated by a thin insulator.
A cell has exactly this shape.
The salty fluids inside and outside conduct electricity.
The membrane between them, made of fatty lipids, insulates.
It is only about 7 nanometres thick (p. 47).

{{figure 2.3}}

## Charge and voltage {#q-cv}

Move a charge Q from one side of a capacitor to the other and a voltage appears.
The [[capacitance]] C says how much charge it takes per volt.

$$ C = \frac{Q}{V} $$ {eq=2.7}

Now let a current I flow onto the capacitor.
The charge grows, so the voltage grows at a steady rate.

$$ I = C \frac{dV}{dt} $$ {eq=2.11}

Here is a handy fact about neuron units.
One picoampere into one picofarad changes the voltage by one millivolt per millisecond.

{{widget w_capacitor}}

## The slope of the voltage {#slope}

The lesson's model cell has C = 250 pF.
A current of 250 pA should raise its voltage at 1 mV per ms.
After 2 ms it has risen by 2.0 mV.
After 10 ms it has risen by 9.75 mV instead of 10.
The small shortfall is the leak, which starts to matter as the voltage rises.

{{try slope_check}}

Double the capacitance and the slope halves.
A current cannot change a voltage instantly; it only sets how fast the voltage moves.
That is one reason neurons respond with a delay.

Real membranes have about 1 microfarad per square centimetre.
So a bigger cell has a bigger capacitance and charges more slowly.

## A resting battery {#rest}

A living cell does not rest at 0 mV.
It rests near -65 mV (p. 48).
This [[resting potential]] comes from differences in ion concentrations across the membrane.
They act like small batteries.
Chapter 4 shows where they come from.

:::book pages=46-48
:::
"""

R["t02_03_rc_discharge"] = r"""# Letting go: the RC discharge

## Currents must balance {#kirchhoff}

Charge cannot pile up in a wire junction.
So the currents flowing into a point must add up to zero.
This is Kirchhoff's junction rule, one of [[Kirchhoff's laws]].

Picture a charged capacitor connected to a resistor.
This is an [[RC circuit]].
Whatever current leaves the capacitor must flow through the resistor.

$$ I_C + I_R = 0 $$ {eq=2.12}

Using $I_C = C\,dV/dt$ and $I_R = V/R$ gives the equation of the discharge.

$$ C \frac{dV}{dt} = -\frac{V}{R} $$ {eq=2.14}

{{widget w_rc_decay}}

## The exponential decay {#decay}

The solution is an [[exponential decay]].

$$ V(t) = V(0)\, e^{-t/\tau}, \qquad \tau = R C $$ {eq=2.16}

The [[time constant]] $\tau$ sets the speed.
After one time constant, $e^{-1}$, or 36.8 percent, of the start voltage is left.
After five, less than 1 percent remains.

The book's example is a cat motor neuron with R = 1.2 megaohms and C = 3 nF.
That gives $\tau$ = 3.6 ms.
In the lesson, the voltage starts at 10 mV and falls to 3.68 mV at 3.6 ms.

{{figure 2.4}}

{{try decay}}

Double R and $\tau$ doubles too.
Start below zero and the curve rises toward zero instead.
Either way, the voltage loses the same fraction of what is left in each time constant.

## Fit a real cell {#fit}

A neuron whose voltage falls to 37 percent in 20 ms has $\tau$ = 20 ms.
With R = 80 megaohms, that needs C = 250 pF.
These are exactly the values of BioNet's standard model cell.

{{try match_tau}}

## A slip in the book {#erratum}

:::erratum page=51
The book gives the cat motor neuron's capacitance as 3 x 10^-19 F.
The exponent should be -9: C = 3 x 10^-9 F, which is 3 nF.
Only that value gives $\tau$ = R C = 1.2 megaohms x 3 nF = 3.6 ms, as the book states.
:::

:::book pages=49-51
:::
"""

R["t02_04_rc_battery"] = r"""# Charging toward a battery

## An ideal battery {#battery}

An ideal battery holds a fixed voltage E, whatever you connect to it.
Put one in series with the resistor of an RC circuit.
Now the capacitor no longer drains to zero.
It charges toward E.

$$ C \frac{dV}{dt} = -\frac{V - E}{R} $$ {eq=2.17}

## The charging curve {#charging}

From an empty capacitor, the voltage climbs toward E.

$$ V(t) = E\,(1 - e^{-t/\tau}) $$ {eq=2.20}

After one time constant it has covered 63 percent of the way.
After five it has covered more than 99 percent.

{{figure 2.5}}

In the lesson, cell A plays the circuit.
Its input acts as a 10 mV battery above its resting voltage of -65 mV.
With $\tau$ = 3.6 ms it reaches -58.68 mV after 3.6 ms.

{{try charge_curve}}

## Two jobs {#two-jobs}

The battery and the time constant do different jobs.
The battery decides where the voltage ends up.
The time constant $\tau$ = R C decides how fast it gets there.

Cell B has $\tau$ = 20 ms.
Given 125 pA, it heads for the same -55 mV as cell A.
It just gets there more slowly.

{{try same_end_slower}}

Compare this with the discharge of the last lesson.
The curve has the same shape.
It is only centred on E instead of zero.

## Starting above the battery {#start-above}

Start the capacitor at 2E, twice the battery voltage.
Now the voltage falls toward E.

$$ V(t) = E\,(1 + e^{-t/\tau}) $$ {eq=2.21}

With E = 10 mV, the voltage is 13.68 mV after one time constant.
From any start, each time constant removes 63 percent of the remaining gap.

{{try start_above}}

:::book pages=52-53
:::
"""

R["t02_05_if_neuron"] = r"""# The integrate-and-fire neuron

## Add a threshold {#circuit}

Take an RC circuit with a battery, the resting potential.
Add a current source, the input.
Add one more part: a switch that closes when the voltage reaches a threshold.
When it closes, the capacitor discharges at once, the cell 'fires', and the voltage resets.
This is the [[integrate-and-fire neuron]].

{{figure 2.6}}

## The equation {#equation}

Below threshold, the cell is an RC circuit driven by an injected current.

$$ C \frac{dV}{dt} = -\frac{V - E_{rest}}{R} + I_{inj} $$ {eq=2.23}

From rest, its voltage climbs toward a steady value.

$$ V(t) = E_{rest} + R I_{inj}\,(1 - e^{-t/\tau}) $$ {eq=2.25}

The cell adds up, or integrates, its input current as charge on the membrane.
The leak lets old charge drain away, so only recent input counts.

## A ceiling below threshold {#saturation}

After a long time, the voltage settles at

$$ V_\infty = E_{rest} + R I_{inj} $$ {eq=2.26}

If $V_\infty$ is below the [[threshold]], the cell never fires (p. 56).
In the lesson, 150 pA lifts the cell only to -53 mV, below the -50 mV threshold.
You could wait forever.

{{try saturation}}

## The rheobase {#rheobase}

The smallest steady current that makes the cell fire is the [[rheobase]].
It is the current that makes $V_\infty$ equal the threshold.

$$ I_{th} = \frac{V_{th} - E_{rest}}{R} $$ {eq=2.30}

For the model cell this is 15 mV / 0.08 mV per pA = 187.5 pA.
At 175 pA the cell stays at -51 mV.
At 200 pA it fires, but its first spike waits until 55.5 ms.
Near the rheobase the last millivolt of the climb is very slow.

{{try around_rheobase}}

## A sign trap {#sign}

Physiologists call current that flows into a cell negative, even though it raises the voltage.
The book follows this habit, so its Kirchhoff sum contains $-I_{inj}$ (eq. 2.22).
BioNet does not.
Its parameter i_e is positive when it pushes the voltage up.

:::book pages=53-56
:::
"""

R["t02_06_reset_refractory"] = r"""# Reset and the refractory period

## Fire, reset, repeat {#reset}

After each spike the voltage resets and starts climbing again.
The book writes this by measuring time from the last spike, $t_f$.

$$ V(t) = E_{rest} + R I_{inj}\,(1 - e^{-(t - t_f)/\tau}) $$ {eq=2.27}

With a steady input, every climb is the same.
So the cell fires like a clock.

In the lesson, 1000 pA drives the cell toward +15 mV.
It reaches the -50 mV threshold after about 4.15 ms.
BioNet checks the threshold at the end of each 0.1 ms step, so the spike is logged at 4.2 ms.

## Watch the clamp {#clamp}

After a spike, a real neuron cannot fire again for a moment.
The book's 'standard approach' models this [[refractory period]] by setting the membrane resistance to zero for a while (p. 56).
That holds the voltage at its reset value.

BioNet's model cell works the same way.
For 2 ms after each spike, the voltage sits flat at -70 mV, even under 1000 pA.

{{try clamp}}

## The rest adds up {#rate}

Every interval is the climb time plus the refractory period.
At 1000 pA the climb takes 5.4 ms.
With a 2 ms rest the interval is 7.4 ms, so the cell fires at 135 Hz.
With no rest it would fire at 185 Hz.
With a 5 ms rest it fires at about 96 Hz.

{{try tref_sweep}}

## Two ways to be refractory {#two-ways}

The book mentions a second method.
Instead of clamping the voltage, keep integrating the input but ignore the threshold for a while.
That is closer to biology.
In a real cell, input still charges the membrane during the refractory period.
What is blocked is the sodium channels that make the spike.

The two methods give different voltage traces.
Their rates differ most when the input is strong, because the blocked-threshold cell keeps climbing during its rest.

{{widget w_refractory}}

:::book pages=56-56
:::
"""

R["t02_07_isi_fi"] = r"""# Interspike interval, rheobase and the f-I curve

## Solve for the interval {#isi-formula}

The time between two spikes is the [[interspike interval]], T.
For the integrate-and-fire neuron we can compute it.

Measure the voltage from rest and let the cell reset to rest.
A spike comes when the climbing voltage reaches the threshold.

$$ V_{th} = R I_{inj}\,(1 - e^{-T/\tau}) $$ {eq=2.28}

Solve for T:

$$ T = \tau \ln\frac{R I_{inj}}{R I_{inj} - V_{th}} $$ {eq=2.29}

{{widget w_isi}}

## The book's trick: T equals tau {#isi-tau}

Pick the threshold at $(1 - 1/e)$ of $R I_{inj}$, which is 63.2 percent of the way.
Then the fraction inside the logarithm is e, and T is exactly one time constant.

$$ T = \tau \ln(e) = \tau $$ {eq=2.33}

In the lesson, $R I_{inj}$ = 20 mV, so the threshold sits 12.64 mV above rest.
The cell fires every 20.1 ms.
That is $\tau$ = 20 ms plus up to one 0.1 ms step to notice the crossing.
A threshold at $(1 - 1/e^2)$ gives T = 2$\tau$ = 40 ms instead.

{{figure 2.8}}

{{try isi_2tau}}

## The f-I curve {#f-i}

Add a refractory period and the interval grows by $t_{ref}$.
The firing rate is one over the interval.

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
The book suggests the irregularity comes mainly from irregular input, not from noise inside the cell (pp. 57-58).
Lesson t02_12 makes such irregular input.

:::book pages=57-59
:::
"""

R["t02_08_euler_methods"] = r"""# Teaching a computer to integrate: two Euler methods

## When there is no formula {#why-numeric}

With a constant input we could solve the integrate-and-fire equation by hand.
With a changing input we usually cannot.
So we let the computer creep forward in small time steps, $\Delta t$.
The rule for one step is called a numerical method.

## Forward Euler {#forward-euler}

The simplest method is [[forward Euler]].
Stand at the present point, compute the slope, and follow it for one step.

$$ V(t + \Delta t) \approx V(t) + \dot V(t)\,\Delta t $$ {eq=2.36}

{{figure 2.9}}

On a curve that bends, the straight step lands a little off the curve.
The error is roughly proportional to the step size.
Halve the step and the error halves; such a method is called first-order.

{{widget w_euler_geometry}}

## Exponential Euler {#exp-euler}

For the integrate-and-fire equation we know more than the slope.
Over a short step with constant input, the voltage moves exponentially toward $V_\infty$.
[[Exponential Euler]] uses that shape directly.

$$ \hat V(t + \Delta t) = V_\infty + (V(t) - V_\infty)\, e^{-\Delta t/\tau} $$ {eq=2.42}

When the input is constant during the step, this is exact.
BioNet's standard model cell uses this update.
So its voltage below threshold has no integration error.

{{figure 2.10}}

## How accurate? {#accuracy}

The lesson runs the book's normalised cell three ways.
Here $\tau$ = 1 s, $R I_{inj}$ = 1 V, the threshold is 0.9 V and the step is 20 ms.
The true first crossing is at $\tau \ln 10$ = 2.303 s.

- The exact cell and exponential Euler both log the spike at the end of that step, 2.32 s.
- Forward Euler logs it at 2.28 s, two steps early.
- At t = 1 s, forward Euler's voltage is 3.7 mV too high; exponential Euler is off only by rounding.

{{figure 2.11}}

{{try spike_times}}

With a 2 ms step, forward Euler's error at 1 s drops about tenfold, to 0.37 mV.

:::note
The book's Fig. 2.11 lists the spike at 2.26 s for forward Euler and 2.30 s for exponential Euler.
BioNet logs a spike at the end of the step that crosses the threshold, so its times are one step later: 2.28 s and 2.32 s.
:::

:::book pages=59-64
:::
"""

R["t02_09_units_limits"] = r"""# Real units, and what the IF neuron cannot do

## Units that fit together {#units}

The book's first examples use volts, amperes and seconds, which keeps the maths clean.
Real neurons need smaller units.
Neuroscientists use millivolts, picoamperes, picofarads, nanofarads, megaohms and milliseconds.

These units fit together nicely:

- megaohms times nanofarads give milliseconds;
- picoamperes divided by picofarads give millivolts per millisecond;
- nanoamperes times megaohms give millivolts.

The book's example cell has C = 8 nF and R = 7 megaohms.
Its time constant is 56 ms.

{{widget w_units}}

In the lesson, 5 nA lifts the cell 35 mV above rest.
After one time constant it has covered 63 percent of that rise.

{{try real_units}}

:::erratum page=64
The book's example injects 7 nA into 7 megaohms and gives a steady voltage of 47 mV.
Ohm's law gives 7 x 7 = 49 mV.
:::

## What the IF neuron cannot do {#limits}

Real cortical neurons fire in many patterns.
Some fire a burst of spikes and then pause.
Some slow down as a steady input goes on; this is called adaptation.
Some 'chatter' in fast groups of spikes.

The integrate-and-fire neuron has one variable and a fixed threshold.
Under a steady input it can only fire regularly.
To burst or adapt, a model needs a second, slower variable.

The lesson previews such a model, which the next lesson builds.
Three cells differ only in how they reset.
Under the same input they fire 8, 11 and 26 spikes in 300 ms, in three different patterns.

{{figure 2.12}}

{{try teaser_patterns}}

## Cheap or realistic? {#cost}

More detail costs more computing.
Izhikevich estimated the cost of simulating 1 ms of one neuron (p. 69).
Integrate-and-fire needs about 5 operations.
His simple model needs 13.
The Hodgkin-Huxley model of Chapter 4 needs about 1200.
A good modeller picks the simplest model that still shows the behaviour that matters.

:::book pages=64-65
:::
"""

R["t02_10_izhikevich_model"] = r"""# Izhikevich's simple model: three cortical cells

## Two coupled variables {#model}

Eugene Izhikevich designed a model that is almost as cheap as integrate-and-fire.
Yet it can fire in many cortical patterns (p. 65).
It has two variables.
V is the membrane voltage.
U is a slow recovery current that builds up with activity and pushes back.

$$ C \dot V = k (V - V_{rest})(V - V_{thresh}) - U + I_{inj} $$ {eq=2.46a}

$$ \dot U = a\,[\,b (V - V_{rest}) - U\,] $$ {eq=2.46b}

The first equation has a quadratic term.
Below $V_{thresh}$ it pulls V back toward rest.
Above $V_{thresh}$ it makes V run away upward, like the rising edge of a spike.

## The reset {#reset}

When V reaches a cut-off, $V_{peak}$, the model resets.

$$ \text{if } V \ge V_{peak}: \quad V \leftarrow c, \quad U \leftarrow U + d $$ {eq=2.47}

So $V_{peak}$ is not a threshold.
The run-away has already begun; $V_{peak}$ just marks where to stop drawing the spike.

There is no refractory timer.
Right after a spike, U is high and V is low, so the cell cannot fire again at once.
The pause comes from the dynamics themselves (p. 67).

## Three cortical cells {#types}

Table 2.1 of the book gives parameters for three common cell types.
The lesson switches a current on at 30 ms, as in the book's Fig. 2.12.

- The [[regular spiking]] cell gets 85 pA and fires a slow train at 94, 194 and 295 ms.
- The [[intrinsic bursting]] cell gets 550 pA. It starts with a quick pair of spikes, then slows down.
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
Raise c to -56 mV and it starts with a burst.

{{try make_burster}}

:::book pages=65-67
:::
"""

R["t02_11_izh_program_stepsize"] = r"""# Running the chattering program; big steps

## The program in one loop {#program}

The book's Fig. 2.13 is a short program that simulates the chattering cell.
It uses forward Euler with a step of 0.1 ms.
Each step does four things.

1. Update V with forward Euler.
2. Update U, using the new V.
3. If V has passed $V_{peak}$, record a spike.
4. On a spike, reset V to c and add d to U.

The book shortens the formulas with $\phi = \Delta t / C$.

$$ V(t + \Delta t) = V(t) + \phi\,[\,k (V - V_{rest})(V - V_{thresh}) - U + I_{inj}\,] $$ {eq=2.48a}

$$ U(t + \Delta t) = U(t) + \Delta t\, a\,[\,b (V - V_{rest}) - U\,] $$ {eq=2.48b}

{{figure 2.13}}

{{widget w_step_through}}

Here is the same loop in BioNet's own words, as a sketch.

:::code lang=python
for step in range(n_steps):
    v_new = v + dt * (k*(v - v_rest)*(v - v_thresh) - u + i_inj) / c_m
    u = u + dt * a * (b*(v_new - v_rest) - u)   # uses the new V
    v = v_new
    if v >= v_peak:
        v, u = c, u + d
:::

## Spike padding {#padding}

V overshoots $V_{peak}$ by a different amount at each spike.
Plotted as is, the spikes would have ragged tops.
So the program plots $V_{peak}$ at every spike step instead.
This is only for the picture.
BioNet's state v_pad is this padded voltage.

## Two update orders {#update-order}

There are two reasonable ways to do step 2.
U can use the new V, as the program does, or the old V, so that both update together.
The lesson runs one cell each way: rs70_gs uses the new V, rs70 the old.

:::note
The spike times printed in Table 2.2 match the simultaneous update, cell rs70, to the hundredth of a millisecond.
The program as printed, cell rs70_gs, gives almost the same times at a small step but drifts at a large one.
:::

## How big a step? {#step-size}

The book runs a regular-spiking cell with 70 pA from 100 ms.
It compares a step of 0.01 ms with one of 1 ms, a hundred times bigger (Fig. 2.14, Table 2.2).

With the small step the spikes come at 200.05, 347.85, 495.70, 643.55, 791.40 and 939.26 ms.
With the big step they come at 203, 350, 499, 649, 796 and 943 ms.
After a whole second the sixth spike has moved by less than 4 ms.

{{figure 2.14}}

{{try coarse_step}}

The reason is the reset.
Each spike puts V back at c, so the error from one interval does not carry into the next.

## Hybrid models {#hybrid}

Models like this are called hybrid models.
Smooth equations run between spikes, and a jump happens at each spike.
Because the reset wipes the slate clean, small step errors only shift spike times a little.
That rarely harms the network effects, such as learning, that we care about.

## The real danger {#instability}

Big steps have a real danger: instability.
With a strong input, one forward Euler step can overshoot wildly.
Then V and U grow without bound, and the numbers become infinite (p. 70).
Unit 3 introduces a more stable way to step.

:::book pages=67-70
:::
"""

R["t02_12_poisson_trains"] = r"""# Irregular spikes from a Poisson process

## Spikes as points in time {#point-process}

All spikes of a neuron look alike.
So a spike train can be written as a plain list of spike times.
Or cut time into small bins of width $\Delta t$ and write 1 for a bin with a spike and 0 otherwise.
Mathematicians call such a list of event times a point process.

## One coin per bin {#coin}

The [[Poisson process]] is the simplest random point process.
Each bin is independent of the others.
The chance of a spike in a bin is the rate times the bin width, $r \Delta t$, if the bin is short.
The book's recipe draws one random number per bin and emits a spike if it is below $r \Delta t$ (p. 72).
At 25 Hz with 1 ms bins, that is a 2.5 percent chance per bin.

:::note
BioNet uses the chance $1 - e^{-r \Delta t}$.
It is almost the same as $r \Delta t$ for short bins and never exceeds 1 for long ones.
:::

{{widget w_coin}}

## How irregular? {#cv}

Poisson intervals are not spread evenly around their mean.
Short intervals are common and long ones are rare.
The coefficient of variation, CV, measures this: the spread of the intervals divided by their mean.
A clock has CV = 0.
A Poisson train has CV = 1.

The lesson makes 20 trains at 25 Hz, one per 'trial', for 10 s each.
They fire at 25 Hz on average with a CV near 1.
Every trial looks different, yet all share the same statistics.

{{figure 2.15}}

{{try poisson_stats}}

## Noisier in life {#in-vivo}

Neurons kept alive in a dish often fire fairly regularly.
In an awake animal they fire much more irregularly.
Poisson trains are a simple stand-in for this background input.
They need no model of the neurons that produce it.

## Add a dead time {#dead-time}

A real neuron cannot fire twice within about a millisecond or two.
The book adds this to the recipe: after each spike, skip the coin for a dead time (Fig. 2.15: 30 Hz, 2 ms).
The shortest intervals disappear, so the trains become slightly more regular.
With a 2 ms dead time at 30 Hz the CV drops to about 0.94.

## A changing rate {#changing-rate}

The rate can also change with time, $r(t)$.
Then the chance in each bin is $r(t) \Delta t$.
This works well as long as the rate changes slowly compared with the bin width (p. 73).
Such a train is called an inhomogeneous Poisson process.

:::book pages=70-73
:::
"""

R["t02_13_linear_ode"] = r"""# The one equation behind it all

## One form, many circuits {#one-form}

Look back over this unit.
The RC discharge, the battery circuit and the integrate-and-fire neuron below threshold all follow one equation.

$$ \dot v = a v + b $$ {eq=2.50}

Only the numbers a and b change.
For the model cell, $a = -1/\tau$ and $b = E_{rest}/\tau + I/C$.
Gating variables in Chapter 4 follow the same form.

## The solution {#solution}

Solve it once and you have solved them all.
With a start value $v_0$ at time 0, the book's appendix finds

$$ v(t) = -\frac{b}{a} + \left(v_0 + \frac{b}{a}\right) e^{a t} $$ {eq=2.53}

If a is negative, the exponential shrinks.
Then v settles at the fixed point $-b/a$.
Its time constant is

$$ \tau = -\frac{1}{a} $$ {eq=2.55}

If a were positive, the exponential would grow.
Then v would run away from $-b/a$ instead of settling.
Unit 7 calls such a fixed point unstable.

{{widget w_linear_ode}}

## Check the formula {#fixed-point}

For the model cell with 250 pA, $-b/a = E_{rest} + I \tau / C$ = -65 + 20 = -45 mV.
The formula predicts -57.13 mV at 10 ms and -52.36 mV at 20 ms.
The simulation agrees to the last digit shown.

{{try formula_check}}

## Further reading {#further}

The book's annotated bibliography (p. 73) points to these sources.
Koch's book is the origin of the integrate-and-fire circuit used here.
Dayan and Abbott, and Protopapas and colleagues, describe exponential Euler.
Gabbiani and Cox cover the maths of this and later chapters.

:::further
Koch C (1999) Biophysics of Computation.
Dayan P, Abbott LF (2001) Theoretical Neuroscience.
Protopapas AD, Vanier M, Bower JM (1998) Simulating large networks of neurons.
Gabbiani F, Cox SJ (2010) Mathematics for Neuroscientists.
:::

:::book pages=73-74
:::
"""


if __name__ == "__main__":
    for lid, text in R.items():
        with open(os.path.join(TUT, U, lid, "reader.md"), "w", newline="\n") as f:
            f.write(text.lstrip("\n"))
    print("ok", len(R))
