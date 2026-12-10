# Branching cables and Hines numbering

## A tree of cylinders {#tree}

[[Dendrite]]s branch.
Treat each piece as a [[compartment]].
At a branch point, the currents from all neighbours must add up to zero: [[Kirchhoff's laws]]. In words: charge is not created or lost, so what flows in must flow out.

## Number the tree {#numbering}

Each step of an implicit method solves one linear equation per compartment.
Row i of the matrix is compartment i's equation. It has a non-zero entry in column j only if j is i itself or a neighbour.
So how you number the compartments decides how the matrix looks.
A good pattern keeps the solve as cheap as for a chain, the [[tridiagonal system]] of Unit 5.
[[Hines numbering]]:

1. Pick one end compartment as the root.
2. Walk the tree depth-first from the root.
3. Number each compartment after all its children: post-order, as when a program frees a tree's children before the node itself.

Then every compartment has exactly one parent, and the parent has the higher number.
The root gets the highest number.

{{figure 6.11}}

{{widget w_hines_numbering}}

With this numbering each row of the matrix has at most one entry right of the diagonal: the parent.
The explicit 4 by 4 example of Fig. 6.12 shows the pattern.
Forward Euler, backward Euler and Crank-Nicolson all keep it.

{{figure 6.12}}

:::erratum page=226
The caption of Fig 6.11 calls compartment 1 the root. The text and the matrix use compartment 6.
Either choice is valid after renumbering.
:::

When a long segment is split into many compartments, the same rule applies to every piece (Fig. 6.13).

{{figure 6.13}}

## Current splits at a branch point {#branch-point}

The lab's Y-shaped dendrite has a steady input in one child.
The voltage is continuous across the branch point.
The current splits: some flows down the parent, some out into the other child.

{{try kirchhoff_branch}}

:::book pages=225-231
:::
