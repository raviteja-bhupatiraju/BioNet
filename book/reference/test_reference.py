"""Acceptance checks of the reference implementations (book-gap.md L-harness acceptance 1 and the
numbers other lanes rely on). Run: python3 test_reference.py (regenerates out/ as a side effect)."""
import math

import run_all


def close(a, b, tol):
    return abs(a - b) <= tol


def main():
    r = run_all.main()
    c2, c4, c5, c6, c7 = (r[k] for k in ("ch2_if_izh", "ch4_hh", "ch5_cable", "ch6_compartments", "ch7_dynamics"))
    checks = []

    def check(name, ok):
        checks.append((name, bool(ok)))

    # Table 2.2: Jacobi order, spikes timed at the start of their step (the book's convention)
    book_001 = [200.05, 347.85, 495.70, 643.55, 791.40, 939.26]
    book_1 = [203, 350, 499, 649, 796, 943]
    sp = c2["table2_2"]
    check("table2_2 dt=0.01 exact to 0.01 ms", all(close(t - 0.01, b, 0.005) for t, b in zip(sp[("dt0p01", "jacobi")], book_001)) and len(sp[("dt0p01", "jacobi")]) == 6)
    check("table2_2 dt=1 exact", [t - 1.0 for t in sp[("dt1", "jacobi")]] == book_1)
    check("fig2_10 ISI = tau", all(close(t, k + 1.0, 1e-9) for k, t in enumerate(c2["fig2_10"])))
    period, sfe, see = c2["fig2_11"]
    check("fig2_11 EE first spike within one step of tau ln 10", close(see[0] - 0.02, period, 0.02))
    check("fig2_11 FE spike 1-3 steps earlier than EE", 1 <= round((see[0] - sfe[0]) / 0.02) <= 3)
    t12 = c2["fig2_12"]
    check("fig2_12 RS 85 pA: 3 spikes near 94/194/295", len(t12["RS"]) == 3 and all(close(a, b, 2) for a, b in zip(t12["RS"], [94, 194, 295])))
    check("fig2_12 IB 550 pA: 5 spikes", len(t12["IB"]) == 5)
    check("fig2_13 CH 600 pA: 26-30 spikes", 26 <= len(t12["CH"]) <= 30)

    e_na, e_k = c4["nernst"]
    check("nernst E_Na 55.2", close(e_na, 55.2, 0.1))
    check("nernst E_K -75.9", close(e_k, -75.9, 0.1))
    m, h, n = c4["gates"]
    check("rest gates", close(m, 0.0529, 0.001) and close(h, 0.596, 0.001) and close(n, 0.318, 0.001))
    counts = {row[0]: row[1] for row in c4["counts"]}
    check("fig4_10 2.2 -> 0 spikes", counts[2.2] == 0)
    check("fig4_10 2.3 -> 1 spike", counts[2.3] == 1)
    check("fig4_10 6.2 -> 3 spikes", counts[6.2] == 3)
    check("fig4_10 6.3 -> 6 spikes", counts[6.3] == 6)
    check("fig4_10 18.9 -> >= 8 spikes", counts[18.9] >= 8)
    check("fig4_4 pulse -> 1 spike", len(c4["fig4_4"]) == 1)

    h5 = c5["heat"]
    check("fig5_5 FE dt 0.0012 stable", h5[0.0012]["monotone"] and h5[0.0012]["max500"] < 0.01)
    check("fig5_5 FE dt 0.0013 unstable", not h5[0.0013]["monotone"] and h5[0.0013]["max500"] > 1.0 and h5[0.0013]["rough40"] > 10 * h5[0.0012]["rough40"])
    check("fig5_10 CN/BE stable at 0.0025", h5[("cn", 0.0025)]["max500"] < 0.5 and h5[("be", 0.0025)]["max500"] < 0.5)
    tab = {(s, dt): e for s, dt, _, e, _ in h5["table5_1"]}
    for s, want, tol in (("fe", 2, 0.3), ("be", 2, 0.3), ("cn", 4, 0.6)):
        check(f"table5_1 {s} order", all(close(tab[(s, a)] / tab[(s, a / 2)], want, tol) for a in (0.0012, 0.0006, 0.0003)))
    fe_ok, fe_bad = c5["fe_cable"]
    check("fig5_12 FE 0.0062 stable, 0.00625 unstable", fe_ok < 1.0 and fe_bad > 10.0)
    check("fig5_16 AP velocity 0.505 mm/ms (1 -> 2 mm)", close(c5["ap"]["velocity"], 0.505, 0.01))
    check("fig6_19 == fig5_21", c6["diff_6_19"] < 1e-10)
    check("fig6_20 == fig5_22", c6["diff_6_20"] < 1e-10)
    check("hines == dense", all(w < 1e-12 for w in c6["hines"].values()))

    check("linear oscillator RK4 error", c7["linear_osc_max_err"] < 1e-6)
    check("vdp period 8.86", close(c7["vdp_period"], 8.86, 0.05))
    check("fhn period 11.23", close(c7["fhn_period_I-0.4"], 11.23, 0.05))
    check("fhn I=0 converges to (1.199, -0.624)", close(c7["fhn_I0_final_x1"], 1.199, 0.005) and close(c7["fhn_I0_final_x2"], -0.624, 0.005))
    check("fhn I=-0.4 fixed point (0.907, -0.258), trace 0.268, det 0.857",
          close(c7["fhn_fp_x1_I-0.4"], 0.907, 0.002) and close(c7["fhn_fp_x2_I-0.4"], -0.258, 0.002)
          and close(c7["fhn_trace_I-0.4"], 0.268, 0.001) and close(c7["fhn_det_I-0.4"], 0.857, 0.001))
    check("fhn hopf -0.3465", close(c7["fhn_hopf_I"], -0.3465, 0.001))
    check("lotka invariant", c7["lotka_invariant_drift"] < 1e-4)
    check("lorenz bounded and chaotic", c7["lorenz_max_abs_x"] < 30 and c7["lorenz_sep_t40"] > 1.0)

    bad = [n for n, ok in checks if not ok]
    for n, ok in checks:
        print(("PASS " if ok else "FAIL ") + n)
    print(f"{len(checks) - len(bad)}/{len(checks)} reference checks passed")
    raise SystemExit(1 if bad else 0)


if __name__ == "__main__":
    main()
