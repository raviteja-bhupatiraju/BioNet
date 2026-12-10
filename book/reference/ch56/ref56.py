"""Independent dense reference for book chapters 5-6 (lane L-ch56).

Written from the book's equations (Maida ch. 5-6: eq. 5.60/5.67/5.115, 6.11, 6.47, Figs 5.7, 5.9, 5.11, 5.20-5.24,
6.19-6.24), not from the engine. Dense matrices, numpy.linalg.solve.
Units: um, ms, mV, uF/cm2, mS/cm2, pA. Compartments are 0-based.
"""
import numpy as np

# ------------------------------------------------------------------ geometry

def g_axial(aq, Lq, ap, Lp, rL):
    """Book eq. 6.11, conductance density from q to p, a and L in um, rL ohm cm -> mS/cm2."""
    aq, Lq, ap, Lp = aq * 1e-4, Lq * 1e-4, ap * 1e-4, Lp * 1e-4
    return 1e3 * aq * ap * ap / (rL * Lq * (ap * ap * Lq + aq * aq * Lp))


class Model:
    """Compartments with lengths L (um), radii a (um), per-compartment cm, gna, gk, gl, neighbour lists,
    boundary conditions [(comp, kind, vb)] with kind 1 Dirichlet, 2 ghost-sealed, 3 AP drive; kind 0 = nothing."""

    def __init__(self, L, a, nbrs, rL, cm=None, gna=None, gk=None, gl=None, bcs=(), heat=False, V0=None,
                 E=(50.0, -77.0, -54.387), vr=-65.0, phi_t=1.0, active=False):
        n = len(L)
        self.n = n
        z = np.zeros(n)
        self.L = np.asarray(L, float)
        self.a = np.asarray(a, float)
        self.cm = np.ones(n) if cm is None else np.asarray(cm, float)
        self.gna = z.copy() if gna is None else np.asarray(gna, float)
        self.gk = z.copy() if gk is None else np.asarray(gk, float)
        self.gl = z.copy() if gl is None else np.asarray(gl, float)
        self.E = E
        self.vr = vr
        self.phit = phi_t
        self.active = active
        self.heat = heat
        G = np.zeros((n, n))
        for i in range(n):
            for j in nbrs[i]:
                if heat:
                    G[i, j] = 2.0 / (self.L[i] * (self.L[i] + self.L[j]))
                else:
                    G[i, j] = g_axial(self.a[i], self.L[i], self.a[j], self.L[j], rL)
        self.vb = np.zeros(n)        # constant drive (density mS/cm2 * mV)
        self.clamp = {}
        for (j, kind, vb) in bcs:
            if kind == 1:
                self.clamp[j] = vb
            elif kind in (2, 3):
                (k,) = nbrs[j]
                if kind == 2:
                    G[j, k] *= 2.0          # ghost point: neighbour counted twice (eq. 5.75)
                else:
                    self.vb[j] += G[j, k] * vb   # AP drive: link replaced by a node held at vb
                    G[j, k] = 0.0
                    # the self term keeps the original conductance (book Fig 5.22 rows 1 and N keep delta)
                    self.vb_g = getattr(self, "vb_g", np.zeros(n))
        self.G = G
        # diagonal coupling sums: for kind 3 the row keeps its original conductance on the diagonal
        self.gd = G.sum(axis=1)
        for (j, kind, vb) in bcs:
            if kind == 3:
                (k,) = nbrs[j]
                self.gd[j] += g_axial(self.a[j], self.L[j], self.a[k], self.L[k], rL) if not heat else 2.0 / (self.L[j] * (self.L[j] + self.L[k]))
            if kind == 2:
                pass
        # ghost: diagonal = 2 g (the doubled entry), which G.sum already gives
        self.area = 2 * np.pi * self.a * 1e-4 * self.L * 1e-4   # cm2
        self.V = np.zeros(n) if V0 is None else np.array(V0, float)
        for j, v in self.clamp.items():
            self.V[j] = v
        self.m, self.h, self.nn = self.gates_inf(self.V)
        self.s1p, self.s2p = self.sigma()
        self.s1c, self.s2c = self.s1p.copy(), self.s2p.copy()

    # Book Fig 5.23 (rates in V' = V - v_rest), times the temperature factor
    def rates(self, V):
        v = V - self.vr
        with np.errstate(invalid="ignore", divide="ignore"):
            am = np.where(np.abs(25 - v) < 1e-12, 1.0, (25 - v) / (10 * (np.exp((25 - v) / 10) - 1)))
            an = np.where(np.abs(10 - v) < 1e-12, 0.1, (10 - v) / (100 * (np.exp((10 - v) / 10) - 1)))
        ah = 0.07 * np.exp(-v / 20)
        bm = 4 * np.exp(-v / 18)
        bh = 1 / (np.exp((30 - v) / 10) + 1)
        bn = 0.125 * np.exp(-v / 80)
        p = self.phit
        return p * am, p * bm, p * ah, p * bh, p * an, p * bn

    def gates_inf(self, V):
        am, bm, ah, bh, an, bn = self.rates(V)
        return am / (am + bm), ah / (ah + bh), an / (an + bn)

    def gates_step(self, dt):
        am, bm, ah, bh, an, bn = self.rates(self.V)
        for nm, a_, b_ in (("m", am, bm), ("h", ah, bh), ("nn", an, bn)):
            x = getattr(self, nm)
            s = a_ + b_
            xi = a_ / s
            setattr(self, nm, xi + (x - xi) * np.exp(-dt * s))

    def sigma(self):
        if self.heat:
            z = np.zeros(self.n)
            return z, z
        if not self.active:
            return self.gl.copy(), self.gl * self.E[2]
        gn = self.gna * self.m ** 3 * self.h
        gK = self.gk * self.nn ** 4
        return gn + gK + self.gl, gn * self.E[0] + gK * self.E[1] + self.gl * self.E[2]

    def step(self, theta, dt, I0, I1, scheme=0):
        """One theta step; I0, I1 = injected currents in pA per compartment at t_n, t_n+1 (vectorised, sparse)."""
        import scipy.sparse as sp
        import scipy.sparse.linalg as spl
        n = self.n
        phi = dt * np.ones(n) if self.heat else dt / self.cm
        if self.heat:
            i0 = i1 = np.zeros(n)
        else:
            i0 = np.asarray(I0, float) * 1e-6 / self.area
            i1 = np.asarray(I1, float) * 1e-6 / self.area
        if scheme == 0:
            if self.active:
                self.gates_step(dt)
            s1, s2 = self.sigma()
            s1p = s1c = s1
            s2p = s2c = s2
        else:
            s1p, s2p, s1c, s2c = self.s1p, self.s2p, self.s1c, self.s2c
        if not hasattr(self, "_M") or self._dt != dt:
            Gs = sp.csr_matrix(self.G)
            self._M = sp.diags(phi) @ (sp.diags(self.gd) - Gs)
            self._dt = dt
        M = self._M
        I = sp.identity(n, format="csr")
        D = I - (1 - theta) * (M + sp.diags(phi * s1p))
        b = D @ self.V + phi * ((1 - theta) * (s2p + i0) + theta * (s2c + i1)) + phi * self.vb
        cl = np.array(sorted(self.clamp), dtype=int)
        if theta == 0.0:
            x = b
        else:
            A = (I + theta * (M + sp.diags(phi * s1c))).tolil()
            for j in cl:
                A.rows[j] = [j]
                A.data[j] = [1.0]
            rhs = b.copy()
            for j in cl:
                rhs[j] = self.clamp[j]
            x = spl.spsolve(A.tocsc(), rhs)
            b = None
        for j in cl:
            x[j] = self.clamp[j]
        self.V = np.asarray(x, float)
        if scheme == 1:
            if self.active:
                self.gates_step(dt)
            self.s1p, self.s2p = self.s1c, self.s2c
            self.s1c, self.s2c = self.sigma()
        return self.V


def chain(n):
    return [[j for j in (i - 1, i + 1) if 0 <= j < n] for i in range(n)]


def alpha(t, tau):
    return (t / tau) * np.exp(1 - t / tau) if t >= 0 else 0.0


def crossing(t, v, lev):
    """First upward crossing time (linear interpolation), y[k-1] < lev <= y[k]."""
    for k in range(1, len(v)):
        if v[k - 1] < lev <= v[k]:
            return t[k - 1] + (lev - v[k - 1]) / (v[k] - v[k - 1]) * (t[k] - t[k - 1])
    return float("nan")


def ncross(v, lev):
    return sum(1 for k in range(1, len(v)) if v[k - 1] < lev <= v[k])
