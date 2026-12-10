"""Chapter 6 references: compartmental CN for a passive cable (Fig 6.19), compartmental AP
propagation (Fig 6.20), the Hines solver for branched cables (Fig 6.17) and the branched passive
example of Fig 6.15 (Figs 6.21-6.22).

Notes on the listings:
- Fig 6.17 line 11 back-substitutes with x_{i+1}; for a branched tree it must be x_{p[i]}
  (identical for an unbranched cable). We implement x_{p[i]}.
- Fig 6.22 lines 13 and 18 omit the leading "1 -" of the diagonal; we use the form of lines 3 and 7.
- Topology of Fig 6.15 as implied by Figs 6.21-6.22 (N = 160): chains 1-40, 41-80 and 81-160;
  compartment 40 attaches to 81 (g_40,81) and 80 attaches to 81, so 81 is the branch point.
  Dirichlet V = 0 at compartments 1, 41 and 160 (rows set to identity), or sealed ends (the end
  compartment couples only to its neighbour). Injection at compartment 61 (alpha input of Fig 6.19).
  Parent of compartment i is i+1, except p(40) = 81: a Hines numbering with root 160.
"""
import math

import numpy as np

from ch5_cable import alpha_unit, ap_outputs, ap_propagation, fig5_21
from common import write_csv


def g_between(a, lens, r_l, mu, nu):
    """Eq 6.11 (Figs 6.19 lines 13-16): conductance density from compartment mu to nu."""
    return (a[mu] * a[nu] ** 2) / (r_l * lens[mu] * (a[nu] ** 2 * lens[mu] + a[mu] ** 2 * lens[nu]))


def fig6_19(dt=0.05, steps=200, theta=0.5):
    n, inj = 241, 120
    lens, a, cm, gm = np.full(n, 0.025), np.full(n, 2.0), np.ones(n), np.full(n, 0.05)
    r_l = 20.0
    phi, area = dt / cm, 2 * math.pi * a * lens
    d, aa = np.zeros((n, n)), np.zeros((n, n))
    d[0, 0] = d[-1, -1] = aa[0, 0] = aa[-1, -1] = 1.0
    for mu in range(1, n - 1):
        gl, gr = g_between(a, lens, r_l, mu, mu - 1), g_between(a, lens, r_l, mu, mu + 1)
        d[mu, mu - 1], d[mu, mu + 1] = (1 - theta) * phi[mu] * gl, (1 - theta) * phi[mu] * gr
        d[mu, mu] = 1 - (1 - theta) * phi[mu] * (gl + gr + gm[mu])
        aa[mu, mu - 1], aa[mu, mu + 1] = -theta * phi[mu] * gl, -theta * phi[mu] * gr
        aa[mu, mu] = 1 + theta * phi[mu] * (gl + gr + gm[mu])
    inv = np.linalg.inv(aa)
    v, i_prev = np.zeros(n), np.zeros(n)
    i_prev[inj] = 30 * alpha_unit(0.0, 0.5) / area[inj]
    vs = [v]
    for k in range(1, steps + 1):
        i_next = np.zeros(n)
        i_next[inj] = 30 * alpha_unit(k * dt, 0.5) / area[inj]
        v = inv @ (d @ v + phi * ((1 - theta) * i_prev + theta * i_next))
        i_prev = i_next
        vs.append(v)
    return vs


def fig6_20():
    n, dt = 101, 0.02
    a, lens, phi = np.ones(n), np.full(n, 0.04), np.full(n, dt)
    left = np.array([10 * phi[m] * g_between(a, lens, 100.0, m, m - 1) if m > 0 else 0.0 for m in range(n)])
    right = np.array([10 * phi[m] * g_between(a, lens, 100.0, m, m + 1) if m < n - 1 else 0.0 for m in range(n)])
    return ap_propagation(n=n, dt=dt, phi_vec=phi, offdiag=(left, right))


# ------------------------------------------------------------------ Hines (Fig 6.17)


def hines_solve(a, r, p):
    """Fig 6.17 with 0-based indices; p[i] > i is the parent row of row i (root = last row)."""
    a, r = a.copy(), r.copy()
    n = len(r)
    for i in range(n - 1):  # forwardElim
        f = a[p[i], i] / a[i, i]
        a[p[i], p[i]] -= a[i, p[i]] * f
        r[p[i]] -= r[i] * f
        a[p[i], i] = 0.0
    x = np.zeros(n)
    x[-1] = r[-1] / a[-1, -1]  # backSubst
    for i in range(n - 2, -1, -1):
        x[i] = (r[i] - a[i, p[i]] * x[p[i]]) / a[i, i]
    return x


def branched_parents(n=160):
    p = [i + 1 for i in range(n - 1)]
    p[39] = 80  # compartment 40 -> 81 (0-based 39 -> 80)
    return p


def branched_matrices(boundary, dt=0.05, theta=0.5, n=160):
    """Figs 6.21-6.22 (0-based). Returns D, A (and the neighbour lists)."""
    lens, a, cm, gm, r_l = np.full(n, 0.025), np.full(n, 2.0), np.ones(n), np.full(n, 0.05), 20.0
    phi = dt / cm
    nb = {i: [] for i in range(n)}
    for i, pi in enumerate(branched_parents(n)):
        nb[i].append(pi)
        nb[pi].append(i)
    ends = [0, 40, n - 1]  # compartments 1, 41, 160
    d, aa = np.zeros((n, n)), np.zeros((n, n))
    for mu in range(n):
        if boundary == "dirichlet" and mu in ends:
            d[mu, mu] = aa[mu, mu] = 1.0
            continue
        gs = {nu: g_between(a, lens, r_l, mu, nu) for nu in nb[mu]}
        tot = sum(gs.values()) + gm[mu]
        d[mu, mu] = 1 - (1 - theta) * phi[mu] * tot
        aa[mu, mu] = 1 + theta * phi[mu] * tot
        for nu, g in gs.items():
            d[mu, nu] = (1 - theta) * phi[mu] * g
            aa[mu, nu] = -theta * phi[mu] * g
    return d, aa, phi, lens, a


def fig6_15(boundary, dt=0.05, steps=200, theta=0.5, inj=60):
    d, aa, phi, lens, a = branched_matrices(boundary, dt, theta)
    n = len(phi)
    p = branched_parents(n)
    area = 2 * math.pi * a * lens
    v, i_prev = np.zeros(n), np.zeros(n)
    i_prev[inj] = 30 * alpha_unit(0.0, 0.5) / area[inj]
    vs, worst = [v], 0.0
    for k in range(1, steps + 1):
        i_next = np.zeros(n)
        i_next[inj] = 30 * alpha_unit(k * dt, 0.5) / area[inj]
        rhs = d @ v + phi * ((1 - theta) * i_prev + theta * i_next)
        v = hines_solve(aa, rhs, p)
        worst = max(worst, float(np.max(np.abs(v - np.linalg.solve(aa, rhs)))))
        i_prev = i_next
        vs.append(v)
    return vs, worst


def main():
    v19 = fig6_19()
    _, v21 = fig5_21()
    diff = max(float(np.max(np.abs(a - b))) for a, b in zip(v19, v21))
    write_csv("fig6_19.csv", ["t_ms", "v_0mm", "v_1mm", "v_2mm"], [(k * 0.05, v[120], v[160], v[200]) for k, v in enumerate(v19)])

    x, v20 = fig6_20()
    ap = ap_outputs(x, v20, 0.02, "fig6_20.csv")
    _, v22 = ap_propagation()
    diff_ap = max(float(np.max(np.abs(a - b))) for a, b in zip(v20, v22))

    res = {}
    for boundary in ("dirichlet", "sealed"):
        vs, worst = fig6_15(boundary)
        res[boundary] = worst
        write_csv(f"fig6_15_{boundary}.csv", ["compartment", "v_2p5ms", "v_10ms"], [(j + 1, vs[50][j], vs[200][j]) for j in range(160)])
    write_csv("hines_check.csv", ["boundary", "max_abs_hines_minus_dense"], [(b, w) for b, w in res.items()], text_cols=1)

    print("fig6_19 vs fig5_21 max diff %.3e" % diff)
    print("fig6_20 AP:", ap, "vs fig5_22 max diff %.3e" % diff_ap)
    print("fig6_15 Hines vs dense:", res)
    return dict(diff_6_19=diff, diff_6_20=diff_ap, hines=res, ap=ap)


if __name__ == "__main__":
    main()
