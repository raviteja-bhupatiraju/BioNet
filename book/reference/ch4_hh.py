"""Chapter 4 references: Nernst (eq 4.2-4.3, Table 4.1) and the Hodgkin-Huxley staggered
exponential-Euler scheme of the MATLAB reference implementation (Figs 4.11, 4.12), which is the
pseudocode of Figs 4.8-4.9 (V at k*dt, gates at k*dt + dt/2).

Units: mV, ms, uA/cm2, mS/cm2, uF/cm2. On BioNet's 100 pF patch, 1 uA/cm2 = 100 pA.
"""
import math

from common import upward_crossings, write_csv

E_NA, E_K, E_LEAK = 50.0, -77.0, -54.387
G_NA, G_K, G_LEAK = 120.0, 36.0, 0.3
C_M, V_R, DT = 1.0, -65.0, 0.02


def nernst(c_in, c_out, z=1, t_kelvin=293.0, r=8.31, f=9.6e4):
    """Eq 4.2 with the book's constants; mV."""
    return 1000.0 * r * t_kelvin / (z * f) * math.log(c_out / c_in)


def rates(v):
    """Fig 4.12 updateRates(v), v = V - v_r. Returns (tau_m, tau_h, tau_n, m_inf, h_inf, n_inf)."""
    a_m = (25 - v) / (10 * (math.exp((25 - v) / 10) - 1))
    a_h = 0.07 * math.exp(-v / 20)
    a_n = (10 - v) / (100 * (math.exp((10 - v) / 10) - 1))
    b_m = 4 * math.exp(-v / 18)
    b_h = 1 / (math.exp((30 - v) / 10) + 1)
    b_n = 0.125 * math.exp(-v / 80)
    return (1 / (a_m + b_m), 1 / (a_h + b_h), 1 / (a_n + b_n), a_m / (a_m + b_m), a_h / (a_h + b_h), a_n / (a_n + b_n))


def hh_run(i_inj, steps=5000, dt=DT, phi=1.0):
    """Fig 4.11 main loop. `i_inj(t_start)` gives the current for the step starting at t_start.
    `phi` multiplies every rate (temperature factor, 1 = the book's 6.3 C). Returns rows
    (t, V, i, gNa, gK, m, h, n)."""
    v = V_R
    tm, th, tn, mi, hi, ni = rates(v - V_R)
    m, h, n = mi, hi, ni
    tm, th, tn = tm / phi, th / phi, tn / phi
    m = mi + (m - mi) * math.exp((-dt / 2) / tm)  # lines 10-12: gates at dt/2
    h = hi + (h - hi) * math.exp((-dt / 2) / th)
    n = ni + (n - ni) * math.exp((-dt / 2) / tn)
    g_na, g_k = G_NA * m ** 3 * h, G_K * n ** 4
    s1, s2 = g_na + g_k + G_LEAK, g_na * E_NA + g_k * E_K + G_LEAK * E_LEAK
    rows = [(0.0, v, 0.0, g_na, g_k, m, h, n)]
    for t in range(1, steps + 1):
        i = i_inj((t - 1) * dt)
        tau_v, v_inf = C_M / s1, (s2 + i) / s1  # line 21
        v = v_inf + (v - v_inf) * math.exp(-dt / tau_v)
        tm, th, tn, mi, hi, ni = rates(v - V_R)
        tm, th, tn = tm / phi, th / phi, tn / phi
        m = mi + (m - mi) * math.exp(-dt / tm)
        h = hi + (h - hi) * math.exp(-dt / th)
        n = ni + (n - ni) * math.exp(-dt / tn)
        g_na, g_k = G_NA * m ** 3 * h, G_K * n ** 4
        s1, s2 = g_na + g_k + G_LEAK, g_na * E_NA + g_k * E_K + G_LEAK * E_LEAK
        rows.append((t * dt, v, i, g_na, g_k, m, h, n))
    return rows


HEADER = ["t_ms", "v", "i_inj", "g_na", "g_k", "m", "h", "n"]


def spikes(rows, level=0.0):
    return upward_crossings([r[0] for r in rows], [r[1] for r in rows], level)


def main():
    e_na, e_k = nernst(50, 440), nernst(400, 20)
    write_csv("nernst.csv", ["z", "c_in_mM", "c_out_mM", "t_K", "e_mV"], [(1, 50.0, 440.0, 293.0, e_na), (1, 400.0, 20.0, 293.0, e_k)])

    _, _, _, mi, hi, ni = rates(0.0)
    write_csv("hh_rest_gates.csv", ["m_inf", "h_inf", "n_inf"], [(mi, hi, ni)])

    r23 = hh_run(lambda t: 2.3)
    write_csv("fig4_11.csv", HEADER, r23)
    r63 = hh_run(lambda t: 6.3)
    write_csv("fig4_11_6p3.csv", HEADER, r63)
    # Fig 4.4: 100 uA/cm2 for 0.1 ms starting at 0.5 ms, 25 ms (Tmax of Fig 4.9)
    r44 = hh_run(lambda t: 100.0 if 0.5 - 1e-9 <= t < 0.6 - 1e-9 else 0.0, steps=1250)
    write_csv("fig4_4.csv", HEADER, r44)

    sweep = [2.2, 2.3, 6.2, 6.3, 18.9]
    counts = []
    for i in sweep:
        sp = spikes(hh_run(lambda t, i=i: i))
        counts.append((i, len(sp), sp[0] if sp else float("nan"), (sp[-1] - sp[-2]) if len(sp) > 1 else float("nan")))
    write_csv("fig4_10_counts.csv", ["i_uA_cm2", "spikes_100ms", "first_ms", "last_isi_ms"], counts)

    # f-I sweep (type II): 0..30 uA/cm2, rate from the spikes in 50..500 ms
    fi = []
    for k in range(0, 61):
        i = 0.5 * k
        sp = [s for s in spikes(hh_run(lambda t, i=i: i, steps=25000)) if s >= 50.0]
        fi.append((i, 1000.0 * len(sp) / 450.0))
    write_csv("hh_fi_curve.csv", ["i_uA_cm2", "rate_hz"], fi)

    print("Nernst E_Na %.2f mV, E_K %.2f mV" % (e_na, e_k))
    print("rest gates m %.4f h %.4f n %.4f" % (mi, hi, ni))
    for row in counts:
        print("I=%.1f: %d spikes, first %.2f ms, last ISI %.2f ms" % row)
    print("f-I:", [(i, round(f, 1)) for i, f in fi if f > 0][:5])
    return dict(nernst=(e_na, e_k), gates=(mi, hi, ni), counts=counts, fi=fi, fig4_4=spikes(r44))


if __name__ == "__main__":
    main()
