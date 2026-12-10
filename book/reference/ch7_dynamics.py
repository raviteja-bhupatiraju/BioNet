"""Chapter 7 references: classical RK4 solutions of the book's 2-D systems (eqs 7.6, 7.11, 7.13,
7.14) and Lorenz, plus the numbers used by the analysis tests (fixed points, Jacobians, periods,
Hopf point). Book time units are taken as ms in BioNet.

The book gives no parameter values for Lotka-Volterra (eq 7.14); we use a = c = 1, alpha = gamma = 0.5.
FitzHugh-Nagumo follows eq 7.13: x1' = 3(x1 - x1^3/3 + x2 + I), x2' = -(x1 + 0.8 x2 - 0.7)/3.
"""
import math

import numpy as np

from common import upward_crossings, write_csv


def rk4(f, x0, dt, steps, t0=0.0):
    x = np.array(x0, dtype=float)
    ts, xs = [t0], [x.copy()]
    for k in range(steps):
        t = t0 + k * dt
        k1 = f(t, x)
        k2 = f(t + dt / 2, x + dt / 2 * k1)
        k3 = f(t + dt / 2, x + dt / 2 * k2)
        k4 = f(t + dt, x + dt * k3)
        x = x + dt / 6 * (k1 + 2 * k2 + 2 * k3 + k4)
        ts.append(t0 + (k + 1) * dt)
        xs.append(x.copy())
    return np.array(ts), np.array(xs)


def linear_osc(t, x):
    return np.array([x[1], -2 * x[0]])


def vdp(c=3.0):
    return lambda t, x: np.array([c * (x[0] - x[0] ** 3 / 3 + x[1]), -x[0] / c])


def fhn(i_of_t, a=0.7, b=0.8, c=3.0):
    return lambda t, x: np.array([c * (x[0] - x[0] ** 3 / 3 + x[1] + i_of_t(t)), -(x[0] + b * x[1] - a) / c])


def lotka(a=1.0, alpha=0.5, c=1.0, gamma=0.5):
    return lambda t, x: np.array([a * x[0] - alpha * x[0] * x[1], -c * x[1] + gamma * x[0] * x[1]])


def lorenz(s=10.0, r=28.0, b=8.0 / 3.0):
    return lambda t, x: np.array([s * (x[1] - x[0]), x[0] * (r - x[2]) - x[1], x[0] * x[1] - b * x[2]])


def period(t, y):
    half = len(y) // 2
    level = float(np.mean(y[half:]))
    ups = [c for c in upward_crossings(list(t), list(y), level) if c >= t[half]]
    return ups[-1] - ups[-2]


def fhn_fixed_point(i):
    """Newton on the cubic x1 - x1^3/3 + (0.7 - x1)/0.8 + I = 0 (x2 from the x2-nullcline)."""
    x = 1.0
    for _ in range(100):
        g = x - x ** 3 / 3 + (0.7 - x) / 0.8 + i
        dg = 1 - x * x - 1 / 0.8
        x -= g / dg
    y = (0.7 - x) / 0.8
    j = np.array([[3 * (1 - x * x), 3.0], [-1 / 3, -0.8 / 3]])
    return x, y, float(np.trace(j)), float(np.linalg.det(j))


def two_traj(name, f, ics, dt, steps):
    rows = []
    out = []
    for ic in ics:
        t, x = rk4(f, ic, dt, steps)
        out.append((t, x))
    for k in range(0, steps + 1, 5):
        rows.append([out[0][0][k]] + [v for (_, x) in out for v in x[k]])
    header = ["t"] + [f"{s}_ic{n}" for n in range(len(ics)) for s in ("x1", "x2")]
    write_csv(name, header, rows)
    return out


def main():
    nums = []
    (t, x), _ = two_traj("fig7_1.csv", linear_osc, [(1, 0), (1, 1)], 0.01, 2000)
    nums.append(("linear_osc_max_err", float(np.max(np.abs(x[:, 0] - np.cos(math.sqrt(2) * t))))))

    (t, x), (t2, x2) = two_traj("fig7_2.csv", vdp(), [(1, 0), (-1, 0)], 0.01, 2000)
    tl, xl = rk4(vdp(), (1, 0), 0.01, 20000)
    nums.append(("vdp_period", period(tl, xl[:, 0])))

    two_traj("fig7_3.csv", fhn(lambda t: -0.4), [(1, 0), (0, 1)], 0.01, 3000)
    two_traj("fig7_4.csv", fhn(lambda t: 0.0), [(1, 0), (0, 1)], 0.01, 3000)
    tl, xl = rk4(fhn(lambda t: -0.4), (1, 0), 0.01, 20000)
    nums.append(("fhn_period_I-0.4", period(tl, xl[:, 0])))
    tl, xl = rk4(fhn(lambda t: 0.0), (1, 0), 0.01, 20000)
    nums += [("fhn_I0_final_x1", float(xl[-1, 0])), ("fhn_I0_final_x2", float(xl[-1, 1]))]
    for i in (0.0, -0.4):
        fx, fy, tr, de = fhn_fixed_point(i)
        nums += [(f"fhn_fp_x1_I{i}", fx), (f"fhn_fp_x2_I{i}", fy), (f"fhn_trace_I{i}", tr), (f"fhn_det_I{i}", de)]
    # linear Hopf point: trace 3(1 - x1^2) - 0.8/3 = 0, so x1^2 = 1 - 0.8/9; I from the fixed-point equation
    xh = math.sqrt(1 - 0.8 / 9)
    nums.append(("fhn_hopf_I", -(xh - xh ** 3 / 3 + (0.7 - xh) / 0.8)))

    # Fig 7.7a: I ramps down from 0 at 0.0005 per time unit for 1200 units (to -0.6)
    rate = 0.0005
    tr_, xr = rk4(fhn(lambda t: -rate * t), fhn_fixed_point(0.0)[:2], 0.01, 120000)
    write_csv("fig7_7a.csv", ["t", "I", "x1", "x2"], [(tr_[k], -rate * tr_[k], xr[k, 0], xr[k, 1]) for k in range(0, len(tr_), 50)])
    # onset: first time a peak-to-trough swing (over a 15-unit window) exceeds 1.0
    win = 1500
    onset = next((-(rate * tr_[k]) for k in range(win, len(tr_), 100) if np.ptp(xr[k - win:k, 0]) > 1.0), float("nan"))
    nums.append(("fhn_ramp_onset_I", onset))

    lv = lotka()
    tl, xl = rk4(lv, (2.0, 1.0), 0.01, 3000)
    inv = 0.5 * xl[:, 0] - np.log(xl[:, 0]) + 0.5 * xl[:, 1] - np.log(xl[:, 1])
    write_csv("ch7_lotka.csv", ["t", "x1", "x2"], [(tl[k], xl[k, 0], xl[k, 1]) for k in range(0, len(tl), 5)])
    nums.append(("lotka_invariant_drift", float(np.max(np.abs(inv - inv[0])))))

    ta, xa = rk4(lorenz(), (1.0, 1.0, 1.0), 0.01, 4000)
    tb, xb = rk4(lorenz(), (1.0 + 1e-8, 1.0, 1.0), 0.01, 4000)
    write_csv("ch7_lorenz.csv", ["t", "x", "y", "z"], [(ta[k], *xa[k]) for k in range(0, len(ta), 5)])
    nums += [("lorenz_max_abs_x", float(np.max(np.abs(xa[:, 0])))), ("lorenz_sep_t40", float(np.linalg.norm(xa[-1] - xb[-1])))]

    write_csv("ch7_numbers.csv", ["quantity", "value"], nums, text_cols=1)
    for k, v in nums:
        print("%-24s %.6g" % (k, v))
    return dict(nums)


if __name__ == "__main__":
    main()
