# Unreliable synapses and quantal release

## Noisy responses {#noise}

The spike itself is reliable.
The synapse often is not.
Recordings from one synapse give a different response to every identical spike.

{{figure 3.10}}

Small wiggles come from channels opening at random.
Large differences come from the amount of transmitter released.
The textbook stresses how common this is:

:::quote page=114 words=10
most synapses in the central nervous system are very unreliable.
:::

{{try psp_spread}}

## Coins and vesicles {#binomial}

An [[active zone]] is a release site, a patch of the terminal where vesicles dock.
Each active zone releases one vesicle or none when a spike arrives.
The release probability $s$ lies between 0.1 and 0.9.
Zones act independently, like coins.
With $N$ zones the number of quanta $k$ follows the [[binomial distribution]]:

$$ P(K = k) = \binom{N}{k} s^k (1 - s)^{N - k} $$ {eq=3.42}

Math refresher: $s^k (1 - s)^{N - k}$ is the chance of one particular pattern, with $k$ chosen zones releasing and the rest failing.
Independent chances multiply, like two coin tosses both landing heads: $0.5 \times 0.5 = 0.25$.
$\binom{N}{k}$, read N choose k, counts how many such patterns exist.
Example: there are 45 ways to pick 2 zones out of 10.
In code, one spike is: count the zones $i$ for which random() < $s$.

The mean is $Ns$ and the variance $Ns(1 - s)$.
The variance measures the spread around the mean; its square root is the standard deviation.
Example: $N = 20$ and $s = 0.1$ give a mean of 2 quanta.
For large $N$ the distribution approaches a Gaussian, the bell curve.
For small $s$ it approaches a Poisson distribution, the count of rare independent events.

{{figure 3.11}}

{{widget w_binomial}}

{{try simulated_release}}

:::erratum page=114
With $N = 10$ and $s = 0.2$ the chance of no release is $0.8^{10} = 0.107$; the book rounds it to 0.1.
Pages 113 and 116 also call the distribution "binary" and "Bernoulli"; it is the binomial distribution.
:::

## Reliability and redundancy {#why-noise}

The neuromuscular junction has 100 to 1000 active zones and the calyx of Held nearly 1000.
They practically never fail.
A typical central synapse has a single active zone.
The brain copes through redundancy: many synapses carry the same signal.
Noise may even help, as a free source of randomness for search and sampling.

:::further
Mason A, Nicoll A, Stratford K (1991) Synaptic transmission between individual pyramidal neurons of the rat visual cortex in vitro.
Allen C, Stevens CF (1994) An evaluation of causes for unreliability of synaptic transmission.
:::

:::book pages=111-117
:::
