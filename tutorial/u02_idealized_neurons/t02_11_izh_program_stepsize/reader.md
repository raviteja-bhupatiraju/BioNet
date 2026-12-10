# Running the chattering program; big steps

## The program in one loop {#program}

Published Fig. 2.13 is a short program that simulates the chattering cell.
It uses forward Euler with a step of 0.1 ms.
Each step does four things.

1. Update V with forward Euler.
2. Update U, using the new V.
3. If V has passed $V_{peak}$, record a spike.
4. On a spike, reset V to c and add d to U.

The program shortens the formulas with $\phi = \Delta t / C$ (phi, a Greek letter).
Each line is forward Euler from lesson 2.8: new value = old value + step x slope.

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
In code terms, the simultaneous update reads both fields from a copy of the old state, like double buffering.
The in-place version overwrites v first, and then u reads the fresh value.
The "gs" stands for Gauss-Seidel, the textbook name for that in-place style.

:::note
The published spike times match the simultaneous update, cell rs70, to the hundredth of a millisecond.
The program as printed, cell rs70_gs, gives almost the same times at a small step but drifts at a large one.
:::

## How big a step? {#step-size}

The published test runs a regular-spiking cell with 70 pA from 100 ms.
It compares a step of 0.01 ms with one of 1 ms, a hundred times bigger (Fig. 2.14).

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
A method is unstable when its errors grow from step to step instead of dying out.
With a strong input, one forward Euler step can overshoot wildly.
Then V and U grow without bound, and the numbers become infinite.
Unit 3 introduces a more stable way to step.

:::book pages=67-70
:::
