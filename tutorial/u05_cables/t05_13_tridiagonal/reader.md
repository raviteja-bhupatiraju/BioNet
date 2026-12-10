# Under the hood: tridiagonal solvers

## Only three diagonals {#three}

Every implicit cable step solves $A x = r$, where $A$ has entries only on its main diagonal and the two beside it.
This is a [[tridiagonal system]].
Most entries are zero, and that makes it cheap.

## The Thomas algorithm {#thomas}

The Thomas algorithm solves it in two sweeps.

1. Down: use each row to remove the entry below the diagonal in the next row. The matrix becomes upper triangular.
2. Up: the last row has one unknown. Solve it, then work back to the top, one row at a time.

**A tiny worked example.** Solve three equations:
$2x_1 - x_2 = 1$, $\;-x_1 + 2x_2 - x_3 = 0$, $\;-x_2 + 2x_3 = 1$.
Down: add half of row 1 to row 2, which leaves $1.5\,x_2 - x_3 = 0.5$.
Add two thirds of that to row 3, which leaves $\tfrac{4}{3} x_3 = \tfrac{4}{3}$, so $x_3 = 1$.
Up: $x_2 = (0.5 + 1)/1.5 = 1$, then $x_1 = (1 + 1)/2 = 1$.
Each row was touched once on the way down and once on the way up.

{{widget w_thomas}}

:::code lang=python
# Thomas algorithm: a = below-diagonal, b = diagonal, c = above-diagonal, r = right side.
def thomas(a, b, c, r):
    n = len(b)
    cp, rp = [0.0] * n, [0.0] * n
    cp[0], rp[0] = c[0] / b[0], r[0] / b[0]
    for i in range(1, n):                      # down sweep
        m = b[i] - a[i] * cp[i - 1]
        cp[i] = c[i] / m if i < n - 1 else 0.0
        rp[i] = (r[i] - a[i] * rp[i - 1]) / m
    x = [0.0] * n
    x[-1] = rp[-1]
    for i in range(n - 2, -1, -1):             # up sweep
        x[i] = rp[i] - cp[i] * x[i + 1]
    return x
:::

:::optional title=Skip_the_maths
After the downward sweep each row reads $x_i + c'_i x_{i+1} = r'_i$, with

$$ c'_i = \frac{c_i}{b_i - a_i c'_{i-1}}, \qquad r'_i = \frac{r_i - a_i r'_{i-1}}{b_i - a_i c'_{i-1}} $$ {eq=5.124}

Then $x_n = r'_n$ and $x_i = r'_i - c'_i x_{i+1}$ going up.
:::

## How the cost grows {#big-o}

Big-O notation describes how cost grows with size $n$, ignoring constant factors.
O(n) means doubling $n$ doubles the work; $O(n^3)$ means doubling $n$ multiplies it by 8.
The Thomas algorithm does a fixed amount of work per row: it costs O(n) time and memory.
Gaussian elimination on a full matrix costs about $n^3$.
Compare counts such as $100 n + 20 n^2$ with $n^3$; for large $n$ the cube always wins.

{{widget w_big_o}}

## Why it is safe {#dominance}

Elimination divides by diagonal entries, and rounding errors could build up.
They do not here, because the matrix is diagonally dominant: each diagonal entry is at least as big as the rest of its row.
For backward Euler the diagonal is $1 + 2\eta$ against two off-diagonals of $\eta$.
So the diagonal beats the rest of its row, $2\eta$, by 1, whatever the step: the solve is safe at any $\eta$.

{{try huge_step}}

## Reading published code {#code}

The appendices give the Crank-Nicolson solver in Python (Fig. 5.18) and MATLAB, and pseudocode for the later examples.

{{figure 5.18}}

:::erratum page=188
In the Python listing of Fig 5.18, `A[20, 20]` is set to `-2*eta*theta`.
It should be 1, as in the MATLAB version, so that the right end stays clamped.
:::

Looking ahead: an object-oriented design, and graphics cards that update all gates at once.
On such hardware the sequential solve becomes the bottleneck.

:::further
- Gerstner W, Kistler WM (2002) Spiking Neuron Models.
- Morton KW, Mayers DF (2005) Numerical Solution of Partial Differential Equations.
- Mascagni MV, Sherman AS (1998) Numerical methods for neuronal modeling.
:::

:::book pages=186-202
:::
