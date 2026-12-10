# Hines's algorithm

## A Hines matrix {#hines-matrix}

A Hines matrix has three properties.
Its diagonal has no zeros.
Its pattern of zeros is symmetric.
Each row has at most one entry right of the diagonal, in the column of the compartment's parent.

The [[Hines algorithm]] stores it in a few vectors: the diagonal, the off-diagonal entries and a parent array $p$ (Fig. 6.16).
For the six-compartment tree of lesson 6.7, $p$ = [3, 3, 6, 6, 6, 0].

{{figure 6.16}}

## Eliminate along parents {#eliminate}

**Math refresher: elimination.** To solve a linear system by hand, you use one equation to remove an unknown from another.
Repeat until one equation has one unknown, solve it, then substitute back.
The first pass is forward elimination, the second back substitution.
Unit 5's [[Thomas algorithm]] did exactly this along a chain; Hines does it along a tree.


Forward elimination walks from compartment 1 up to the root.
Each row is folded into its parent's row.
Only the parent's diagonal and right-hand side change.

Back substitution starts at the root and walks back down.
Each compartment uses its parent's value (Fig. 6.17).

{{widget w_hines}}

{{figure 6.17}}

:::erratum page=235
The back substitution in Fig 6.17 uses $x_{i+1}$. For a tree it must use $x_{p[i]}$, the parent's value. $x_{i+1}$ is only right for a chain.
:::

## Cost {#cost}

Both sweeps do a fixed amount of work per compartment: O(n) time, as for a chain. O(n) means the work grows in proportion to the number n of compartments. A general matrix solve would cost about n³.
A parent array and three vectors of length n are all the memory needed.
[[Diagonal dominance]] keeps the elimination stable, as in lesson 5.13.

The lab solves the same tree numbered from two different roots.
The voltages agree to 0.00001 mV: numbering changes the bookkeeping, never the answer.

{{try dense_equal}}

:::book pages=233-237
:::
