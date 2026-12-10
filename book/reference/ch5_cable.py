"""Chapter 5 references: the heat equation with forward Euler (Fig 5.7), the theta method
(Figs 5.11/5.18/5.19: CN theta = 0.5, BE theta = 1), solver accuracy against exact solutions
(Table 5.1), the full linear cable with two constant sources (Fig 5.20) and with an alpha-function
input (Fig 5.21), and AP propagation on a 4 mm HH axon with CN (Figs 5.22-5.24).

Notes on the listings:
- Fig 5.18 (Python) sets A[20,20] = -2*eta*theta; Figs 5.11 and 5.19 set it to 1 (Dirichlet). We use 1.
- Fig 5.21 calls alphaFun(t, 0.5) without defining it; we use the unit-peak alpha function
  (t/tau) exp(1 - t/tau) with tau = 0.5 ms (eq 3.1 normalised to peak 1), times 30.
- Fig 5.22 has no injection: the end rows of D and A have no off-diagonal term, so each end
  compartment decays towards 0 mV (absolute) and fires; this starts the two APs (book p. 195).
"""
import math

import numpy as np

from common import upward_crossings, write_csv

# ------------------------------------------------------------------ heat equation


def triangle(x):
    return np.where(x <= 0.5, x, 1.0 - x)


def heat_fe(dt, steps, dx=0.05):
    """Fig 5.7: Dirichlet 0 at both ends. Returns x and the list of V after each step (V[0] = IC)."""
    x = np.linspace(0.0, 1.0, round(1 / dx) + 1)
    eta = dt / dx ** 2
    n = len(x)
    d = np.zeros((n, n))
    d[0, 0] = d[-1, -1] = 1.0
    for j in range(1, n - 1):
        d[j, j] = 1 - 2 * eta
        d[j, j - 1] = d[j, j + 1] = eta
    vs = [triangle(x)]
    for _ in range(steps):
        vs.append(d @ vs[-1])
    return x, vs


def theta_matrices(n, eta, theta):
    """Fig 5.11: sealed end at x = 0 (row 1), Dirichlet at x = 1 (row 21)."""
    d = np.zeros((n, n))
    a = np.zeros((n, n))
    d[0, 0], d[0, 1] = 1 - 2 * eta * (1 - theta), 2 * eta * (1 - theta)
    a[0, 0], a[0, 1] = 1 + 2 * eta * theta, -2 * eta * theta
    d[-1, -1] = a[-1, -1] = 1.0
    for j in range(1, n - 1):
        d[j, j] = 1 - 2 * eta * (1 - theta)
        d[j, j - 1] = d[j, j + 1] = eta * (1 - theta)
        a[j, j] = 1 + 2 * eta * theta
        a[j, j - 1] = a[j, j + 1] = -eta * theta
    return d, a


def heat_theta(dt, steps, theta, dx=0.05):
    x = np.linspace(0.0, 1.0, round(1 / dx) + 1)
    d, a = theta_matrices(len(x), dt / dx ** 2, theta)
    step = np.linalg.solve(a, d)
    vs = [triangle(x)]
    for _ in range(steps):
        vs.append(step @ vs[-1])
    return x, vs


def semi_discrete_exact(x, v0, t, dx):
    """exp(t L) v0 for the sealed/Dirichlet second-difference operator L of Fig 5.11 (exact in time)."""
    n = len(x)
    lap = np.zeros((n, n))
    lap[0, 0], lap[0, 1] = -2.0, 2.0
    for j in range(1, n - 1):
        lap[j, j - 1], lap[j, j], lap[j, j + 1] = 1.0, -2.0, 1.0
    lap /= dx ** 2
    w, vec = np.linalg.eig(lap)
    return np.real(vec @ (np.exp(w * t) * np.linalg.solve(vec, v0)))


def fourier_exact(x, t, terms=400):
    """Sealed end at 0, V = 0 at 1, triangle IC: sum b_k cos(mu_k x) exp(-mu_k^2 t), mu_k = (k + 1/2) pi."""
    v = np.zeros_like(x)
    for k in range(terms):
        mu = (k + 0.5) * math.pi
        b = 2 * (2 * math.cos(mu / 2) - 1) / mu ** 2  # 2 * int_0^1 tri(x) cos(mu x) dx (cos mu = 0)
        v += b * np.cos(mu * x) * math.exp(-mu * mu * t)
    return v


def roughness(v):
    """Max |second difference| over interior points: large for the FE zig-zag."""
    return float(np.max(np.abs(v[2:] - 2 * v[1:-1] + v[:-2])))


def heat_outputs():
    res = {}
    for dt, tag in ((0.0012, "0p0012"), (0.0013, "0p0013")):
        x, vs = heat_fe(dt, 500)
        rows = [(n, xi, vs[n][j]) for n in (0, 15, 40) for j, xi in enumerate(x)]
        write_csv(f"fig5_5_dt{tag}.csv", ["step", "x", "v"], rows)
        res[dt] = dict(max40=float(np.max(np.abs(vs[40]))), rough40=roughness(vs[40]), max500=float(np.max(np.abs(vs[500]))),
                       monotone=all(np.max(np.abs(vs[k + 1])) <= np.max(np.abs(vs[k])) + 1e-15 for k in range(500)))
    for theta, name in ((0.5, "cn"), (1.0, "be")):
        for dt, tag in ((0.0012, "0p0012"), (0.0025, "0p0025")):
            x, vs = heat_theta(dt, 500, theta)
            rows = [(n, xi, vs[n][j]) for n in (0, 15, 40, 100, 500) for j, xi in enumerate(x)]
            write_csv(f"fig5_10_{name}_dt{tag}.csv", ["step", "x", "v"], rows)
            res[(name, dt)] = dict(max500=float(np.max(np.abs(vs[500]))), rough40=roughness(vs[40]))
    # Table 5.1: errors at t = 0.03 against the time-exact semi-discrete solution and the Fourier series
    t_end, dx = 0.03, 0.05
    table = []
    for name, theta in (("fe", 0.0), ("be", 1.0), ("cn", 0.5)):
        for dt in (0.0012, 0.0006, 0.0003, 0.00015):
            steps = round(t_end / dt)
            x, vs = heat_theta(dt, steps, theta, dx)
            e_time = float(np.max(np.abs(vs[-1] - semi_discrete_exact(x, vs[0], t_end, dx))))
            e_four = float(np.max(np.abs(vs[-1] - fourier_exact(x, t_end))))
            table.append((name, dt, steps, e_time, e_four))
    write_csv("table5_1.csv", ["solver", "dt", "steps", "err_vs_semidiscrete", "err_vs_fourier"], table, text_cols=1)
    res["table5_1"] = table
    return res


# ------------------------------------------------------------------ linear cable with input


def cable_matrices(n, delta, phi_gm, theta):
    """Figs 5.20/5.21: Dirichlet V = 0 at both ends."""
    d = np.zeros((n, n))
    a = np.zeros((n, n))
    d[0, 0] = d[-1, -1] = a[0, 0] = a[-1, -1] = 1.0
    for j in range(1, n - 1):
        d[j, j] = 1 - 2 * delta * (1 - theta) - phi_gm * (1 - theta)
        d[j, j - 1] = d[j, j + 1] = delta * (1 - theta)
        a[j, j] = 1 + 2 * delta * theta + phi_gm * theta
        a[j, j - 1] = a[j, j + 1] = -delta * theta
    return d, a


def fig5_20(dt=0.31, steps=484, theta=0.5):
    x = np.linspace(-5, 5, 401)
    dx, a_r, r_l, c_m, g_m, i_inj = 0.025, 2.0, 20.0, 1.0, 0.05, 1.0
    eta = dt / dx ** 2
    delta, phi, area = eta * a_r / (2 * r_l * c_m), dt / c_m, 2 * math.pi * a_r * dx
    i1, i2 = np.zeros(401), np.zeros(401)
    i1[160] = i2[240] = i_inj / area
    d, a = cable_matrices(401, delta, phi * g_m, theta)
    lu = np.linalg.inv(a)
    v1, v2, vb = np.zeros(401), np.zeros(401), np.zeros(401)
    for _ in range(steps):
        v1 = lu @ (d @ v1 + phi * i1)
        v2 = lu @ (d @ v2 + phi * i2)
        vb = lu @ (d @ vb + phi * (i1 + i2))
    m = a - d  # discrete steady state (A - D) V = phi i, with the Dirichlet rows V = 0
    m[0, 0] = m[-1, -1] = 1.0
    steady = np.linalg.solve(m, phi * (i1 + i2))
    return x, v1, v2, vb, steady


def fe_cable_stable(dt, t_end=300.0):
    """Fig 5.12 claim: FE (theta = 0) at dx = 0.025 is stable at dt = 0.0062 and unstable at 0.00625.
    Tridiagonal update in vector form; returns max |V| at t_end (finite and small = stable)."""
    dx, a_r, r_l, c_m, g_m, i_inj = 0.025, 2.0, 20.0, 1.0, 0.05, 1.0
    delta, phi, area = dt / dx ** 2 * a_r / (2 * r_l * c_m), dt / c_m, 2 * math.pi * a_r * dx
    inj = np.zeros(401)
    inj[160] = inj[240] = i_inj / area
    v = np.zeros(401)
    with np.errstate(over="ignore", invalid="ignore"):
        for _ in range(round(t_end / dt)):
            nv = v.copy()
            nv[1:-1] = (1 - 2 * delta - phi * g_m) * v[1:-1] + delta * (v[:-2] + v[2:]) + phi * inj[1:-1]
            v = nv
            if not np.all(np.isfinite(v)) or np.max(np.abs(v)) > 1e6:
                return float("inf")
    return float(np.max(np.abs(v)))


def alpha_unit(t, tau):
    return (t / tau) * math.exp(1 - t / tau) if t >= 0 else 0.0


def fig5_21(dt=0.05, steps=200, theta=0.5):
    n, dx, a_r, r_l, c_m, g_m = 241, 0.025, 2.0, 20.0, 1.0, 0.05
    x = np.linspace(-3, 3, n)
    delta, phi, area = dt / dx ** 2 * a_r / (2 * r_l * c_m), dt / c_m, 2 * math.pi * a_r * dx
    d, a = cable_matrices(n, delta, phi * g_m, theta)
    lu = np.linalg.inv(a)
    v = np.zeros(n)
    i_prev = np.zeros(n)
    i_prev[120] = 30 * alpha_unit(0.0, 0.5) / area
    vs = [v]
    for k in range(1, steps + 1):
        i_next = np.zeros(n)
        i_next[120] = 30 * alpha_unit(k * dt, 0.5) / area
        v = lu @ (d @ v + phi * ((1 - theta) * i_prev + theta * i_next))
        i_prev = i_next
        vs.append(v)
    return x, vs


# ------------------------------------------------------------------ AP propagation (Figs 5.22-5.24)

E_NA, E_K, E_LEAK, G_NA, G_K, G_LEAK, V_R = 50.0, -77.0, -54.387, 120.0, 36.0, 0.3, -65.0


def rates_vec(v):
    a_m = (25 - v) / (10 * (np.exp((25 - v) / 10) - 1))
    a_h = 0.07 * np.exp(-v / 20)
    a_n = (10 - v) / (100 * (np.exp((10 - v) / 10) - 1))
    b_m = 4 * np.exp(-v / 18)
    b_h = 1 / (np.exp((30 - v) / 10) + 1)
    b_n = 0.125 * np.exp(-v / 80)
    return 1 / (a_m + b_m), 1 / (a_h + b_h), 1 / (a_n + b_n), a_m / (a_m + b_m), a_h / (a_h + b_h), a_n / (a_n + b_n)


def ap_propagation(n=101, dt=0.02, length=4.0, steps=400, delta=None, phi_vec=None, theta=0.5, offdiag=None):
    """Fig 5.22 (delta scalar) or Fig 6.20 (offdiag: per-row coupling to left/right, phi per compartment).
    Returns x and V after every step (V[0] = rest)."""
    x = np.linspace(0, length, n)
    phi = np.full(n, dt) if phi_vec is None else phi_vec
    if offdiag is None:
        dx = length / (n - 1)
        delta = 10 * (dt / dx ** 2) * (1.0 / (2 * 100.0 * 1.0)) if delta is None else delta
        left, right = np.full(n, delta), np.full(n, delta)
    else:
        left, right = offdiag
    v = np.full(n, V_R)
    tm, th, tn, mi, hi, ni = rates_vec(v - V_R)  # lines 9-17, literal names
    m, h, k = mi, hi, ni
    gna, gk = G_NA * m ** 3 * h, G_K * k ** 4
    s1_n = gna + gk + G_LEAK
    s2_n = gna * E_NA + gk * E_K + G_LEAK * E_LEAK
    gam_n = phi * s1_n
    s1_np1, s2_np1, gam_np1 = s1_n.copy(), s2_n.copy(), gam_n.copy()

    def diag(gam, j, w):
        return w * (left[j] + right[j] + gam[j]) if 0 < j < n - 1 else w * ((right[0] if j == 0 else left[-1]) + gam[j])

    d = np.zeros((n, n))
    a = np.zeros((n, n))
    for j in range(n):  # lines 18-27; the end rows have no off-diagonal terms
        d[j, j] = 1 - diag(gam_n, j, 1 - theta)
        a[j, j] = 1 + diag(gam_n, j, theta)
        if 0 < j < n - 1:
            d[j, j - 1], d[j, j + 1] = (1 - theta) * left[j], (1 - theta) * right[j]
            a[j, j - 1], a[j, j + 1] = -theta * left[j], -theta * right[j]
    vs = [v.copy()]
    for _ in range(steps):  # lines 28-40
        v = np.linalg.solve(a, d @ v + phi * ((1 - theta) * s2_n + theta * s2_np1))
        tm, th, tn, mi, hi, ni = rates_vec(v - V_R)
        m = mi + (m - mi) * np.exp(-dt / tm)
        h = hi + (h - hi) * np.exp(-dt / th)
        k = ni + (k - ni) * np.exp(-dt / tn)
        gna, gk = G_NA * m ** 3 * h, G_K * k ** 4
        s1_n, s2_n, gam_n = s1_np1, s2_np1, gam_np1  # line 33
        s1_np1 = gna + gk + G_LEAK  # line 34
        s2_np1 = gna * E_NA + gk * E_K + G_LEAK * E_LEAK  # line 35
        gam_np1 = phi * s1_n  # line 36 (as printed: sigma1^n, i.e. one step behind)
        for j in range(1, n - 1):  # lines 37-39: interior diagonals from gamma^n
            d[j, j] = 1 - diag(gam_n, j, 1 - theta)
            a[j, j] = 1 + diag(gam_n, j, theta)
        vs.append(v.copy())
    return x, vs


def ap_outputs(x, vs, dt, name):
    t = [k * dt for k in range(len(vs))]
    rows = [(t[s], x[j], vs[s][j]) for s in range(0, len(vs), 5) for j in range(len(x))]
    write_csv(name, ["t_ms", "x_mm", "v"], rows)
    col = lambda j: [vs[s][j] for s in range(len(vs))]
    c1, c2 = upward_crossings(t, col(25), 0.0), upward_crossings(t, col(50), 0.0)
    vel = 1.0 / (c2[0] - c1[0]) if c1 and c2 else float("nan")
    peaks = [max(col(j)) for j in range(25, 41)]  # 1.0 .. 1.6 mm, before the collision zone
    return dict(t_1mm=c1[0] if c1 else None, t_2mm=c2[0] if c2 else None, velocity=vel, peak_spread_1_1p6mm=max(peaks) - min(peaks))


def main():
    heat = heat_outputs()
    for dt in (0.0012, 0.0013):
        print("FE heat dt=%g:" % dt, heat[dt])
    for key in (("cn", 0.0012), ("cn", 0.0025), ("be", 0.0012), ("be", 0.0025)):
        print("theta heat", key, heat[key])
    for row in heat["table5_1"]:
        print("table5_1 %s dt=%g steps=%d err_time=%.3e err_fourier=%.3e" % row)

    x, v1, v2, vb, steady = fig5_20()
    write_csv("fig5_12.csv", ["x_mm", "v1", "v2", "v_both", "v_steady"], zip(x, v1, v2, vb, steady))
    fe_ok, fe_bad = fe_cable_stable(0.0062, 300.0), fe_cable_stable(0.00625, 300.0)
    print("fig5_20: superposition err %.2e, CN vs steady %.2e (max %.4f); FE dt 0.0062 -> %g, 0.00625 -> %g"
          % (np.max(np.abs(vb - v1 - v2)), np.max(np.abs(vb - steady)), np.max(steady), fe_ok, fe_bad))

    x, vs = fig5_21()
    t = [k * 0.05 for k in range(len(vs))]
    write_csv("fig5_14.csv", ["t_ms", "v_0mm", "v_1mm", "v_2mm"], [(t[k], vs[k][120], vs[k][160], vs[k][200]) for k in range(len(vs))])
    write_csv("fig5_14_snapshots.csv", ["x_mm", "v_2p5ms", "v_10ms"], [(x[j], vs[50][j], vs[200][j]) for j in range(len(x))])
    print("fig5_21: peaks at 0/1/2 mm %.4f %.4f %.4f" % tuple(max(vs[k][j] for k in range(len(vs))) for j in (120, 160, 200)))

    x, vs = ap_propagation()
    ap = ap_outputs(x, vs, 0.02, "fig5_16.csv")
    print("fig5_22 AP:", ap)
    return dict(heat=heat, fe_cable=(fe_ok, fe_bad), ap=ap)


if __name__ == "__main__":
    main()
