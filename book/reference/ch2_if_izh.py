"""Chapter 2 references: integrate-and-fire (Figs 2.10, 2.11) and the Izhikevich simple model
(Fig 2.13, Table 2.1, Table 2.2), transcribed from the book listings.

Time conventions: a value printed at time t is the state after the step that ends at t. Spike
times are recorded twice: `t_end` = end of the step in which V crossed the peak/threshold (the
BioNet engine convention, Frame t = k*dt) and `t_book` = t_end - dt, the start of that step, which
is how the book's tables count. With the Jacobi update order (U from the old V) `t_book`
reproduces Table 2.2 exactly at dt = 0.01 and at dt = 1; the Gauss-Seidel order of the Fig 2.13
listing drifts by up to 0.13 ms (dt 0.01) and 24 ms (dt 1).
"""
import math

from common import write_csv

# ------------------------------------------------------------------ IF neuron (Figs 2.10, 2.11)


def if_run(v_th, dt, t_max, method, tau=1.0, r=1.0, i_inj=1.0, e_r=0.0):
    """Fig 2.10 program (method 'ee') or its forward-Euler twin ('fe'). Returns rows (t, V) and spike times (s)."""
    v_inf = r * i_inj
    v, t, rows, spikes = e_r, 0.0, [(0.0, e_r)], []
    n = round(t_max / dt)
    for k in range(1, n + 1):
        if method == "ee":
            v = v_inf + (v - v_inf) * math.exp(-dt / tau)  # line 16, eq 2.42
        else:
            v = v + dt * (v_inf - v) / tau  # eq 2.36
        if v > v_th:  # lines 17-18
            v = e_r
            spikes.append(k * dt)
        t = k * dt
        rows.append((t, v))
    return rows, spikes


def if_exact(v_th, dt, t_max, tau=1.0, v_inf=1.0):
    """Closed form with a reset at every exact threshold crossing (period tau*ln(v_inf/(v_inf-v_th)))."""
    period = tau * math.log(v_inf / (v_inf - v_th))
    rows = []
    for k in range(round(t_max / dt) + 1):
        t = k * dt
        rows.append((t, v_inf * (1.0 - math.exp(-math.fmod(t, period) / tau))))
    return rows, period


def fig2_10():
    rows, spikes = if_run(0.632, 0.02, 5.0, "ee")
    write_csv("fig2_10.csv", ["t_s", "v"], rows)
    return spikes


def fig2_11():
    """FE vs EE error against the exact solution, V_th 0.9, dt 0.02 s, 20 s (Fig 2.11)."""
    ex, period = if_exact(0.9, 0.02, 20.0)
    fe, sfe = if_run(0.9, 0.02, 20.0, "fe")
    ee, see = if_run(0.9, 0.02, 20.0, "ee")
    rows = [(t, x, f, e, x - f, x - e) for (t, x), (_, f), (_, e) in zip(ex, fe, ee)]
    write_csv("fig2_11.csv", ["t_s", "v_exact", "v_fe", "v_ee", "err_fe", "err_ee"], rows)
    write_csv("fig2_11_spikes.csv", ["k", "t_exact_s", "t_fe_end_s", "t_ee_end_s", "t_fe_book_s", "t_ee_book_s"],
              [(k + 1, (k + 1) * period, a, b, a - 0.02, b - 0.02) for k, (a, b) in enumerate(zip(sfe, see))])
    return period, sfe, see


# ------------------------------------------------------------------ Izhikevich simple model

TYPES = {  # Table 2.1
    "RS": dict(C=100.0, vr=-60.0, vt=-40.0, k=0.7, a=0.03, b=-2.0, c=-50.0, d=100.0, vpeak=35.0),
    "IB": dict(C=150.0, vr=-75.0, vt=-45.0, k=1.2, a=0.01, b=5.0, c=-56.0, d=130.0, vpeak=50.0),
    "CH": dict(C=50.0, vr=-60.0, vt=-40.0, k=1.5, a=0.03, b=1.0, c=-40.0, d=150.0, vpeak=25.0),
}


def izh_run(p, i_inj, t_on, dt, t_max, order="gs"):
    """Fig 2.13 program. order 'gs': U uses the new V (the listing, lines 19-20);
    'jacobi': U uses the old V. Input is I_inj while t > t_on (t = time at the start of the step).
    Returns rows (t, V_padded, U) and spike times."""
    v = p["vr"]
    u, t, rows, spikes = 0.0, 0.0, [(0.0, v, 0.0)], []
    n = round(t_max / dt)
    for k in range(1, n + 1):
        i = i_inj if t > t_on else 0.0
        dv = dt * (p["k"] * (v - p["vr"]) * (v - p["vt"]) - u + i) / p["C"]
        if order == "gs":
            v += dv
            u += dt * p["a"] * (p["b"] * (v - p["vr"]) - u)
        else:
            u += dt * p["a"] * (p["b"] * (v - p["vr"]) - u)
            v += dv
        vp = v
        t = k * dt  # t_msec += dt (line 38), computed without accumulation drift
        if v > p["vpeak"]:
            spikes.append(t)
            v = p["c"]
            vp = p["vpeak"]
            u += p["d"]
        rows.append((t, vp, u))
    return rows, spikes


def table2_2():
    out = {}
    for dt, tag in ((1.0, "dt1"), (0.01, "dt0p01")):
        for order in ("jacobi", "gs"):
            rows, sp = izh_run(TYPES["RS"], 70.0, 100.0, dt, 1000.0, order)
            out[(tag, order)] = sp
            if order == "jacobi":
                step = 1 if dt == 1.0 else 10  # 0.1 ms resolution for the overlay
                write_csv(f"table2_2_rs_{tag}.csv", ["t_ms", "v", "u"], rows[::step])
    dts = {"dt1": 1.0, "dt0p01": 0.01}
    write_csv("table2_2_spikes.csv", ["variant", "k", "t_end_ms", "t_book_ms"],
              [(f"{tag}_{order}", k + 1, t, round(t - dts[tag], 10)) for (tag, order), sp in out.items() for k, t in enumerate(sp)],
              text_cols=1)
    return out


def fig2_12_13():
    res = {}
    for name, i_inj in (("RS", 85.0), ("IB", 550.0), ("CH", 600.0)):
        rows, sp = izh_run(TYPES[name], i_inj, 30.0, 0.1, 300.0, "gs")
        res[name] = sp
        write_csv(f"fig2_12_{name.lower()}.csv", ["t_ms", "v", "u"], rows)
    write_csv("fig2_12_spikes.csv", ["type", "k", "t_end_ms", "t_book_ms"],
              [(n, k + 1, t, round(t - 0.1, 10)) for n, sp in res.items() for k, t in enumerate(sp)], text_cols=1)
    return res


def main():
    s10 = fig2_10()
    period, sfe, see = fig2_11()
    t22 = table2_2()
    t12 = fig2_12_13()
    print("fig2_10 spikes (s):", [round(x, 2) for x in s10])
    print("fig2_11 exact period %.4f s; first FE %.2f s, first EE %.2f s" % (period, sfe[0], see[0]))
    for key, sp in t22.items():
        print("table2_2", key, [round(x, 2) for x in sp])
    for n, sp in t12.items():
        print("fig2_12", n, len(sp), [round(x, 1) for x in sp][:12])
    return dict(fig2_10=s10, fig2_11=(period, sfe, see), table2_2=t22, fig2_12=t12)


if __name__ == "__main__":
    main()
