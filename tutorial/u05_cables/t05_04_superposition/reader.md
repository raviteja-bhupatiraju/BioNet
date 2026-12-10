# Adding inputs: superposition on a passive cable

## Two inputs {#two-inputs}

A passive cable is linear.
Double the input and every voltage doubles.
Add two inputs and their responses add.
This is [[superposition]].
"Linear" means exactly this: scaling and adding inputs scales and adds outputs.
In code terms, `response(a + b) == response(a) + response(b)`.

Fig. 5.3 puts 0.1 nA at $x$ = -1 mm and another at $x$ = +1 mm.
Each alone makes 7.96 mV under itself and $7.96 \, e^{-2}$ = 1.08 mV under the other.
Together they make 9.03 mV under each input and 5.86 mV halfway between.

$$ V(x) = V_{peak} \left( e^{-|x+1|/\lambda} + e^{-|x-1|/\lambda} \right) $$ {eq=5.37}

{{figure 5.3}}

{{try superposition}}

## Building blocks {#green}

Because the responses add, any steady input pattern is a sum of point inputs.
The response to one point input is the building block, called a Green's function.
Adding up many building blocks is a convolution.
In code: for every input point, add a scaled copy of the building block centred there.
It is the same operation as blurring an image with a kernel.

## A spread-out input {#uniform}

Fig. 5.4 spreads the current evenly over the middle 2 mm.
Inside that stretch the voltage is an upside-down hyperbolic cosine.
The hyperbolic cosine is $\cosh x = (e^x + e^{-x})/2$: a U-shaped curve, flat at the bottom.
Flipped over it is a rounded hill.
Outside, it decays exponentially as usual.
The middle reaches

$$ V(0) = \frac{i \, r_m}{2 \pi a} \left( 1 - e^{-1} \right) = 10.06 \text{ mV} $$ {eq=5.43}

for a current of $10^{-10}$ A per mm.

{{figure 5.4}}

:::erratum page=157
The units of the input current for Fig 5.4 are muddled in the book.
The figure's values come from $10^{-10}$ A per mm of cable, which is 0.1 pA per um.
:::

{{try uniform}}

## When superposition breaks {#limits}

Real synapses open a [[conductance]], not a fixed current.
Their current, $G (E - V)$, shrinks as the voltage rises.
Active channels are even less linear.
So in a real neuron inputs do not simply add.
Current inputs on a passive cable are still useful: they have exact answers to test solvers against.

## Measure in lambda and tau {#dimensionless}

:::optional title=Skip_the_maths
Write distance as $\hat{x} = x / \lambda$ and time as $\hat{t} = t / \tau$.
The cable equation becomes the same for every passive cable:

$$ \frac{\partial V}{\partial \hat{t}} = \frac{\partial^2 V}{\partial \hat{x}^2} - V + r_m i $$ {eq=5.48}

That is all the rescaling needs.
Nothing in it needs checking; the idea is the point.
:::

:::book pages=155-158
:::
