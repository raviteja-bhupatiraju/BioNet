#!/usr/bin/env python3
"""Generates the L-ch56 book examples (chapters 5-6) with oracle values from ref56.py.

Usage: gen56.py <repo root> [slug ...]
Writes examples/<slug>/{network,view,example}.json in canonical JSON (sorted keys, 2-space indent, trailing newline).
"""
import json, math, os, re, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ref56 import Model, chain, alpha, crossing, ncross

ROOT = None
PASSIVE = {"rL": 200.0, "gL": 0.05, "e_l": 0.0, "v_init": 0.0, "cm": 1.0, "spike_thresh": 200.0}
ALPHA_AMP = 3000 * 0.5 / math.e          # book 30*alphaFun(t, 0.5) in 1e-10 A -> 551.8 pA peak
LAMBDA = 1.0
R_LAMBDA = 2.0 / (2 * math.pi * 2e-6 * 1e-3)   # ohm, rm/(2 pi a lambda) (eq. 5.34)

# ------------------------------------------------------------------ small builders

def seg(K, **kw):
    return {f"seg{K}_{k}": float(v) for k, v in kw.items()}

def inj(J, **kw):
    return {f"inj{J}_{k}": float(v) for k, v in kw.items()}

def merge(*ds):
    out = {}
    for d in ds:
        out.update(d)
    return {k: float(v) for k, v in out.items()}

def pop(label, size, params, comp="bionet.cable_passive"):
    return {"component": comp, "label": label, "params": merge(params), "size": int(size)}

def probe_instr(target, neurons, label, state="v"):
    return {"kind": {"neurons": [int(n) for n in neurons], "state": state, "target": target, "type": "state_probe"}, "label": label}

def raster(target, label):
    return {"kind": {"target": {"node": target, "port": "spikes"}, "type": "spike_raster"}, "label": label}

def tolv(v, rel=1e-5, ab=2e-6):
    return float(rel * max(1.0, abs(v)) + ab)

def P(pop_, i, state="v"):
    return f"{pop_}.{state}[{int(i)}]"

def c_at(probe, t, v, tol=None, run=None, note=None, items=None):
    d = {"metric": "probe_at", "probe": probe, "t_ms": float(t), "approx": float(v), "tol": tol if tol is not None else tolv(v)}
    return opt(d, run, note, items)

def opt(d, run=None, note=None, items=None):
    if run:
        d["run"] = run
    if note:
        d["note"] = note
    if items:
        d["items"] = items
    return d

def at(probe, t):
    return {"metric": "probe_at", "probe": probe, "t_ms": float(t)}

def ratio(a, b, **exp):
    d = {"metric": "ratio", "a": a, "b": b}
    d.update(exp)
    return d

def diff(a, b, **exp):
    d = {"metric": "difference", "a": a, "b": b}
    d.update(exp)
    return d

def rnd(x, k=6):
    """Round for readable JSON while keeping canonical serde-compatible numbers (no exponent forms)."""
    x = float(x)
    if x == 0:
        return 0.0
    mag = math.floor(math.log10(abs(x)))
    r = round(x, max(0, k - 1 - mag))
    return float(r)

def fix_numbers(o):
    if isinstance(o, float):
        return rnd(o, 10)
    if isinstance(o, list):
        return [fix_numbers(x) for x in o]
    if isinstance(o, dict):
        return {k: fix_numbers(v) for k, v in o.items()}
    return o

def ryu(x):
    """f64 formatting of serde_json (ryu): shortest digits, decimal for -5 < kk <= 16, else scientific."""
    if x == 0:
        return "0.0"
    r = repr(abs(x))
    if "e" in r:
        mant, e = r.split("e")
        e = int(e)
    else:
        mant, e = r, 0
    if "." in mant:
        ip, fp = mant.split(".")
    else:
        ip, fp = mant, ""
    digits = (ip + fp).lstrip("0")
    lead = len(ip + fp) - len((ip + fp).lstrip("0"))
    k = e - len(fp)                     # value = int(ip+fp) * 10^k
    allds = ip + fp
    digits = allds.lstrip("0").rstrip("0")
    ntrail = len(allds.lstrip("0")) - len(digits)
    k += ntrail
    n = len(digits)
    kk = n + k
    sign = "-" if x < 0 else ""
    if 0 <= k and kk <= 16:
        out = digits + "0" * k + ".0"
    elif 0 < kk <= 16:
        out = digits[:kk] + "." + digits[kk:]
    elif -5 < kk <= 0:
        out = "0." + "0" * (-kk) + digits
    else:
        ex = kk - 1
        out = digits[0] + ("." + digits[1:] if n > 1 else "") + "e" + str(ex)
    return sign + out

def _ser(o, ind):
    sp = "  " * ind
    if isinstance(o, bool):
        return "true" if o else "false"
    if isinstance(o, float):
        return ryu(o)
    if isinstance(o, int):
        return str(o)
    if isinstance(o, str):
        return json.dumps(o, ensure_ascii=True)
    if isinstance(o, list):
        if not o:
            return "[]"
        return "[\n" + ",\n".join(sp + "  " + _ser(v, ind + 1) for v in o) + "\n" + sp + "]"
    if isinstance(o, dict):
        if not o:
            return "{}"
        return "{\n" + ",\n".join(sp + "  " + json.dumps(k) + ": " + _ser(o[k], ind + 1) for k in sorted(o)) + "\n" + sp + "}"
    if o is None:
        return "null"
    raise TypeError(type(o))

def dumps(o):
    return _ser(o, 0) + "\n"

TEXT_FIELDS = ("title", "one_line", "what_to_watch")

def check_text(slug, meta):
    errs = []
    for f in TEXT_FIELDS:
        s = meta[f]
        if not s.isascii():
            errs.append(f"{f} not ascii")
    lims = {"title": (3, 80), "one_line": (10, 140), "what_to_watch": (40, 700)}
    for f, (lo, hi) in lims.items():
        if not lo <= len(meta[f]) <= hi:
            errs.append(f"{f} length {len(meta[f])}")
    if not meta["one_line"].endswith("."):
        errs.append("one_line must end with .")
    if not 2 <= len(meta["try_this"]) <= 5:
        errs.append("try_this count")
    for t in meta["try_this"]:
        if not 20 <= len(t) <= 300 or not t.isascii():
            errs.append(f"try_this length {len(t)}: {t[:40]}")
    for s in [meta["one_line"], meta["what_to_watch"]] + meta["try_this"]:
        for sent in re.split(r"[.!?]", s):
            if len(sent.split()) > 28:
                errs.append(f"long sentence: {sent.strip()[:60]}")
    if errs:
        raise SystemExit(f"{slug}: " + "; ".join(errs))

def write_example(slug, title, one_line, difficulty, tags, what, try_this, pops, projections, instruments, dt, duration,
                  book, checks, bands):
    net = {
        "groups": {},
        "instruments": instruments,
        "meta": {"description": one_line, "title": title},
        "populations": pops,
        "projections": projections,
        "protocol": {"duration_ms": float(duration), "steps": []},
        "schema_version": 1,
        "sim": {"dt_ms": float(dt), "seed": 1},
    }
    nodes = {}
    for i, pid in enumerate(sorted(pops)):
        nodes[pid] = {"collapsed": False, "pos": [100.0 + 300.0 * (i % 4), 100.0 + 260.0 * (i // 4)]}
    view = {"nodes": nodes, "pan": [0.0, 0.0], "schema_version": 1, "zoom": 1.0}
    book = dict(book)
    book["engine"] = "julia"
    meta = {
        "book": book,
        "book_checks": checks,
        "difficulty": difficulty,
        "expected": {"duration_ms": float(duration), "engines": "julia",
                     "pops": [{"count_max": int(bands[p][1]), "count_min": int(bands[p][0]), "pop": p} for p in sorted(pops)]},
        "one_line": one_line,
        "schema": 1,
        "tags": tags,
        "title": title,
        "try_this": try_this,
        "what_to_watch": what,
    }
    check_text(slug, meta)
    d = os.path.join(ROOT, "examples", slug)
    os.makedirs(d, exist_ok=True)
    for name, obj in (("network.json", net), ("view.json", view), ("example.json", meta)):
        with open(os.path.join(d, name), "w") as f:
            f.write(dumps(fix_numbers(obj)))
    print(f"wrote {slug}: {len(checks)} checks")

def run_passive(model, theta, dt, steps, Ifun=None, scheme=0, record=None):
    """Runs a model; Ifun(t) -> pA vector (or None). Returns (t, traces[steps+1, n]) of recorded compartments."""
    n = model.n
    rec = list(range(n)) if record is None else list(record)
    out = np.zeros((steps + 1, len(rec)))
    out[0] = model.V[rec]
    z = np.zeros(n)
    for k in range(steps):
        I0 = Ifun(k * dt) if Ifun else z
        I1 = Ifun((k + 1) * dt) if Ifun else z
        model.step(theta, dt, I0, I1, scheme=scheme)
        out[k + 1] = model.V[rec]
    return np.arange(steps + 1) * dt, out

def line(n, L, a, rL=200.0, bcs=(), gl=0.05, **kw):
    return Model([L] * n, [a] * n, chain(n), rL, gl=[gl] * n, bcs=bcs, E=(50.0, -77.0, 0.0), **kw)

# ------------------------------------------------------------------ chapter 5: steady states

def ex_electrotonic_spread():
    n, L = 801, 25.0
    I = 2 * 0.020 / R_LAMBDA * 1e12          # pA giving Vpeak = 20 mV (eq. 5.33)
    m = line(n, L, 2.0, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)])
    Iv = np.zeros(n); Iv[400] = I
    dt, steps = 5.0, 60
    t, tr = run_passive(m, 1.0, dt, steps, lambda t: Iv)
    T = steps * dt
    v0 = tr[-1, 400]
    ck = [c_at(P("cable", 400), T, v0, note="oracle: steady peak at the injection site"),
          c_at(P("cable", 400), T, 20.0, tol=0.2, note="book Fig 5.2: Vpeak = I R_lambda / 2 = 20 mV (1 %)")]
    for k, j in ((1, 440), (2, 480), (3, 520)):
        r = tr[-1, j] / v0
        ck.append(ratio(at(P("cable", j), T), at(P("cable", 400), T), approx=rnd(r), tol=tolv(r), note=f"oracle: V({k} mm)/V(0)"))
        ck.append(ratio(at(P("cable", j), T), at(P("cable", 400), T), approx=rnd(math.exp(-k)), rel_tol=0.01,
                        note=f"eq. 5.32: V({k} mm)/V(0) = exp(-{k}) within 1 %"))
    ck.append(diff(at(P("cable", 360), T), at(P("cable", 440), T), between=[-1e-4, 1e-4], note="symmetric about the site"))
    ck.append(diff(at(P("cable", 400), T), at(P("cable", 400), 200.0), between=[-0.01, 0.01], note="steady state reached (tau = 20 ms)"))
    ck.append(c_at(P("cable", 400), 20.0, tr[4, 400], note="oracle: backward-Euler charging at t = 20 ms"))
    pops = {"cable": pop("Dendrite, 20 mm (801 compartments)", n, merge(PASSIVE, {"theta": 1.0},
            seg(1, ncomp=n, len_um=n * L, radius_um=2.0, bc0=1, bc1=1), inj(1, comp=400, amp=rnd(I, 7))))}
    instr = {"probe_cable_v": probe_instr("cable", range(0, n, 4), "V along the cable (every 4th compartment, 0.1 mm apart)")}
    write_example("book_ch05_electrotonic_spread", "Electrotonic spread from a point source",
        "A steady current injected into a long dendrite gives 20 mV at the site, falling by a factor e every millimetre.", 1,
        ["cable", "compartments", "biophysics"],
        "A 20 mm dendrite of radius 2 um is cut into 801 compartments of 25 um. 251 pA flow in at the middle compartment. After about 100 ms the voltage stops changing. At the site it is 20 mV. One length constant (1 mm) away it is 37 percent of that, two away 14 percent, three away 5 percent. Plot the probe against position to see the double-sided exponential of book Fig 5.2.",
        ["Double the radius to 4 um. The length constant grows by the square root of 2, so the bump widens to about 1.41 mm.",
         "Halve gL to 0.025 mS/cm2. Both the length constant and the peak voltage grow; predict by how much before you run it.",
         "Switch theta from 1 (backward Euler) to 0.5 (Crank-Nicolson) at this 5 ms step and look at the first few steps: the short wavelengths ring."],
        pops, {}, instr, dt, T,
        {"items": ["5.1", "5.2"], "figures": ["5.2"], "pages": [146, 147, 150, 151, 152, 153, 154, 155]}, ck, {"cable": (0, 0)})

def ex_two_sources():
    n, L = 801, 25.0
    dt, steps = 5.0, 60
    T = steps * dt
    res = {}
    for name, sites in (("left_only", [360]), ("right_only", [440]), ("both", [360, 440])):
        m = line(n, L, 2.0, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)])
        Iv = np.zeros(n)
        for s in sites:
            Iv[s] = 100.0
        res[name] = run_passive(m, 1.0, dt, steps, lambda t: Iv)[1][-1]
    a0 = 100e-12 * R_LAMBDA / 2 * 1e3             # mV, peak of one source
    ck = []
    for name in res:
        for j in (360, 400, 440):
            ck.append(c_at(P(name, j), T, res[name][j], note=f"oracle: {name} at x = {(j - 400) * 0.025:.1f} mm"))
    ck += [c_at(P("both", 400), T, 2 * a0 * math.exp(-1), tol=0.01 * 2 * a0 * math.exp(-1), note="eq. 5.37 at x = 0 (book Fig 5.3: 5.86 mV)"),
           c_at(P("both", 360), T, a0 * (1 + math.exp(-2)), tol=0.01 * a0 * (1 + math.exp(-2)), note="eq. 5.37 at x = -1 mm (9.03 mV)"),
           ratio(at(P("both", 400), T), at(P("left_only", 400), T), approx=2.0, tol=2e-4, note="superposition at x = 0: both = left + right = 2 left"),
           ratio(at(P("both", 360), T), at(P("left_only", 360), T), approx=rnd(1 + res["right_only"][360] / res["left_only"][360]), tol=2e-4,
                 note="superposition at x = -1 mm: both/left = 1 + right/left"),
           ratio(at(P("both", 360), T), at(P("left_only", 360), T), approx=rnd(1 + math.exp(-2)), rel_tol=0.01, note="1 + exp(-2) within 1 %")]
    pops = {}
    for name, sites, label in (("left_only", [360], "Input at -1 mm only"), ("right_only", [440], "Input at +1 mm only"),
                               ("both", [360, 440], "Both inputs")):
        ps = merge(PASSIVE, {"theta": 1.0}, seg(1, ncomp=n, len_um=n * L, radius_um=2.0, bc0=1, bc1=1))
        for J, s in enumerate(sites, 1):
            ps.update(inj(J, comp=s, amp=100.0))
        pops[name] = pop(label, n, ps)
    instr = {f"probe_{p}_v": probe_instr(p, range(200, 601, 4), f"{pops[p]['label']}: V from -5 to 5 mm") for p in pops}
    write_example("book_ch05_two_sources", "Superposition of two point sources",
        "Two 100 pA inputs 2 mm apart add up exactly: the passive cable is linear, so voltages superpose.", 1,
        ["cable", "biophysics"],
        "Three identical 20 mm dendrites. The first gets 100 pA at -1 mm, the second 100 pA at +1 mm, the third both. Compare their steady voltage profiles. The third is the sum of the other two everywhere: 9.03 mV under each input and 5.86 mV in the middle, as in book Fig 5.3. This works because nothing in a passive cable depends on the voltage itself.",
        ["Move the right input to +2 mm and predict the voltage in the middle from the exponential decay before running.",
         "Make one input negative (-100 pA). The profile becomes antisymmetric and crosses zero exactly in the middle.",
         "Open the cable_hh version in chapter 5's AP example: with active channels superposition fails."],
        pops, {}, instr, dt, T,
        {"items": ["5.3"], "figures": ["5.3"], "pages": [155, 156], "overlay": "book/reference/out/fig5_12.csv"}, ck,
        {p: (0, 0) for p in pops})

def ex_segment_injection():
    L = 25.0
    n1, n2 = 360, 80
    n = 2 * n1 + n2
    lines_ = np.zeros(n); lines_[n1:n1 + n2] = 0.1 * L          # pA per compartment
    m = line(n, L, 2.0, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)])
    dt, steps = 5.0, 60
    T = steps * dt
    v = run_passive(m, 1.0, dt, steps, lambda t: lines_)[1][-1]
    rul = 2.0 / (2 * math.pi * 2e-6) * 1e-7 * 1e3
    x = lambda j: -10 + 0.0125 + 0.025 * j
    def ana(xx):
        return rul * (1 - math.exp(-1) * math.cosh(xx)) if abs(xx) <= 1 else rul * math.sinh(1) * math.exp(-abs(xx))
    ck = []
    for j in (399, 420, 440, 480, 520):
        ck.append(c_at(P("cable", j), T, v[j], note=f"oracle at x = {x(j):.4f} mm"))
        ck.append(c_at(P("cable", j), T, ana(x(j)), tol=0.01 * ana(0), note=f"eq. 5.42-5.44 at x = {x(j):.4f} mm (1 % of the peak)"))
    ck.append(c_at(P("cable", 399), T, 10.06, tol=0.1, note="book Fig 5.4 peak, about 10 mV"))
    pops = {"cable": pop("Dendrite with uniform input over -1..1 mm", n, merge(PASSIVE, {"theta": 1.0, "nseg": 3},
            seg(1, ncomp=n1, len_um=n1 * L, radius_um=2.0, bc0=1), seg(2, parent=1, ncomp=n2, len_um=n2 * L, radius_um=2.0, iline=0.1),
            seg(3, parent=2, ncomp=n1, len_um=n1 * L, radius_um=2.0, bc1=1)))}
    instr = {"probe_cable_v": probe_instr("cable", range(200, 600, 2), "V from -5 to 5 mm")}
    write_example("book_ch05_segment_injection", "Uniform input over a stretch of cable",
        "Current spread evenly over 2 mm of dendrite gives a flat-topped bump: an inverted cosh inside, exponential tails outside.", 2,
        ["cable", "biophysics"],
        "The dendrite is three segments: 9 mm, then 2 mm that receive 0.1 pA per micrometre, then 9 mm. The steady profile peaks at about 10 mV in the middle. Inside the input stretch it follows 1 - cosh(x)/e (book eq. 5.43); outside it decays as exp(-|x|) (eq. 5.42 and 5.44). It looks like a Gaussian but is not one.",
        ["Double the input stretch to 4 mm (segment 2 with 160 compartments, outer segments 8 mm each). The top flattens.",
         "Shrink it to 0.2 mm while keeping the total current (iline 1.0). The result approaches the point-source profile of book Fig 5.2.",
         "Compare the peak with a single point source of the same total current, 200 pA."],
        pops, {}, instr, dt, T, {"items": ["5.4"], "figures": ["5.4"], "pages": [155, 156, 157]}, ck, {"cable": (0, 0)})

# ------------------------------------------------------------------ chapter 5: heat equation

def heat_ic(N):
    x = np.linspace(0, 1, N)
    return np.where(x <= 0.5, x, 1 - x)

def heat_model(N, bcl=1, bcr=1):
    dx = 1.0 / (N - 1)
    bcs = []
    if bcl in (1, 2):
        bcs.append((0, bcl, 0.0))
    if bcr in (1, 2):
        bcs.append((N - 1, bcr, 0.0))
    return Model([dx] * N, [1.0] * N, chain(N), 1.0, heat=True, bcs=bcs, V0=heat_ic(N))

def heat_params(N, theta, bc0=1, bc1=1):
    """Triangle IC: segment 1 = nodes 0..N//2 rising 0 -> 0.5, segment 2 = the rest falling."""
    dx = 1.0 / (N - 1)
    n1 = N // 2 + 1
    n2 = N - n1
    return merge({"heat_mode": 1.0, "nseg": 2.0, "theta": theta, "v_init": 0.0, "spike_thresh": 200.0},
                 seg(1, ncomp=n1, len_um=rnd(n1 * dx, 12), vi0=0.0, vi1=0.5, bc0=bc0),
                 seg(2, parent=1, ncomp=n2, len_um=rnd(n2 * dx, 12), vi0=rnd(0.5 - dx, 12), vi1=0.0, bc1=bc1))

def heat_run(N, theta, dt, steps, bcl=1, bcr=1):
    m = heat_model(N, bcl, bcr)
    return run_passive(m, theta, dt, steps)

def zigzag(v):
    return float(np.max(np.abs(v[:-2] - 2 * v[1:-1] + v[2:])))

def heat_exact(N, T, sealed=False):
    """Semi-discrete exact solution (eigen-expansion of the discrete Laplacian), Dirichlet right end."""
    V0 = heat_ic(N); h2 = (1.0 / (N - 1)) ** 2; J = N - 1
    out = np.zeros(N)
    for k in range(1, (J if sealed else J - 1) + 1):
        mu = (k - 0.5) * math.pi / J if sealed else k * math.pi / J
        lam = -4 / h2 * math.sin(mu / 2) ** 2
        mode = (lambda j: math.cos(mu * j)) if sealed else (lambda j: math.sin(mu * j))
        c = (2 / J) * (V0[0] / 2 if sealed else 0.0) + sum((2 / J) * V0[j] * mode(j) for j in range(1, J))
        for j in range(N):
            out[j] += c * math.exp(lam * T) * mode(j)
    return out

def ex_heat_fe():
    runs = [(0.0012, 40), (0.0013, 40), (0.0013, 80), (0.0003, 160)]
    res = {}
    for ri, (dt, steps) in enumerate(runs):
        res[ri] = {"coarse": heat_run(21, 0.0, dt, steps), "fine": heat_run(41, 0.0, dt, steps)}
    ck = []
    t15 = 15 * 0.0012; t40 = 40 * 0.0012
    tc, trc = res[0]["coarse"]
    for j in (5, 10):
        ck.append(c_at(P("coarse", j), t15, trc[15, j], note=f"book Fig 5.7 listing, 15 steps, node {j}"))
        ck.append(c_at(P("coarse", j), t40, trc[40, j], note=f"book Fig 5.7 listing, 40 steps, node {j}"))
    ck.append({"metric": "probe_max", "probe": P("coarse", 10), "le": 0.5, "note": "stable: never exceeds the initial maximum"})
    ck.append(diff(at(P("coarse", 9), t40), at(P("coarse", 10), t40), between=[-0.06, 0.0],
                   note="smooth: neighbour of the peak slightly lower, no zig-zag"))
    # unstable runs
    _, tr1 = res[1]["coarse"]
    ck.append(c_at(P("coarse", 10), 40 * 0.0013, tr1[40, 10], run=1, note="oracle: dt = 0.0013, 40 steps, node 10"))
    ck.append(c_at(P("coarse", 9), 40 * 0.0013, tr1[40, 9], run=1, note="oracle: dt = 0.0013, 40 steps, node 9"))
    z12, z13 = zigzag(trc[40]), zigzag(tr1[40])
    ck.append(diff(at(P("coarse", 10), 40 * 0.0013), at(P("coarse", 9), 40 * 0.0013), run=1,
                   approx=rnd(tr1[40, 10] - tr1[40, 9]), tol=1e-5, note="book Fig 5.5b: neighbours move apart (zig-zag)"))
    _, tr2 = res[2]["coarse"]
    mx = float(tr2[:, 10].max()); mn = float(tr2[:, 9].min())
    ck.append({"metric": "probe_max", "probe": P("coarse", 10), "run": 2, "gt": 0.5, "note": f"dt = 0.0013 for 80 steps exceeds the initial maximum 0.5 (oracle {mx:.4f})"})
    ck.append({"metric": "probe_min", "probe": P("coarse", 9), "run": 2, "lt": 0.0, "note": f"and goes negative (oracle {mn:.4f})"})
    # fine grid: dt/4 rule
    _, trf0 = res[0]["fine"]
    ck.append({"metric": "probe_max", "probe": P("fine", 20), "gt": 1000.0, "note": f"Fig 5.8: halving dx at the same dt (eta = 1.92) explodes (oracle {np.max(np.abs(trf0[:, 20])):.3g})"})
    _, trf3 = res[3]["fine"]
    ck.append(c_at(P("fine", 20), 160 * 0.0003, trf3[160, 20], run=3, note="Fig 5.8: dt/4 = 0.0003 is stable again (oracle)"))
    ck.append(c_at(P("coarse", 10), 160 * 0.0003, res[3]["coarse"][1][160, 10], run=3, note="coarse grid at dt 0.0003 (oracle)"))
    ck.append(diff(at(P("fine", 20), 160 * 0.0003), at(P("coarse", 10), 160 * 0.0003), run=3, between=[-0.005, 0.005],
                   note="both grids agree on the solution at t = 0.048"))
    pops = {"coarse": pop("Rod, 21 nodes (dx = 0.05)", 21, heat_params(21, 0.0)),
            "fine": pop("Rod, 41 nodes (dx = 0.025)", 41, heat_params(41, 0.0))}
    instr = {"probe_coarse_v": probe_instr("coarse", range(21), "Coarse grid V(x)"),
             "probe_fine_v": probe_instr("fine", range(41), "Fine grid V(x)")}
    book_runs = [{"label": f"dt = {dt}, {steps} steps", "dt_ms": dt, "duration_ms": rnd(dt * steps, 12)} for dt, steps in runs]
    write_example("book_ch05_heat_forward_euler", "Forward Euler on the heat equation: a stability cliff",
        "Forward Euler is fine at dt = 0.0012 and falls apart at 0.0013: the mesh ratio dt/dx2 must stay at or below one half.", 2,
        ["cable", "numerics"],
        "This is the dimensionless cable equation dV/dt = d2V/dx2 of book section 5.3, a rod from 0 to 1 that starts as a triangle and is held at 0 at both ends. Run 0 (dt = 0.0012) reproduces book Fig 5.5a: the triangle sags smoothly. Runs 1 and 2 (dt = 0.0013) grow a zig-zag that ends above the start. The fine grid (dx halved) explodes already at 0.0012 and needs dt/4 = 0.0003 (run 3, book Fig 5.8).",
        ["Compute the mesh ratio eta = dt/dx2 for each run and grid. The cliff sits at eta = 0.5 (book eq. 5.62).",
         "Set theta to 0.5 on both rods and run 1 again: Crank-Nicolson does not care about eta.",
         "Count how many steps the fine grid needs to reach t = 0.048 compared with the coarse one, and how much work each step is."],
        pops, {}, instr, 0.0012, 40 * 0.0012,
        {"items": ["5.5", "5.6", "5.7"], "figures": ["5.5", "5.6", "5.7", "5.8"], "pages": [158, 159, 160, 161, 162, 163, 164, 165],
         "overlay": "book/reference/out/fig5_5_dt0p0012.csv", "runs": book_runs}, ck, {"coarse": (0, 0), "fine": (100, 2000)})

def ex_backward_euler():
    runs = [(0.0012, 40), (0.0025, 40), (0.01, 40)]
    ck = []
    for ri, (dt, steps) in enumerate(runs):
        _, fe = heat_run(21, 0.0, dt, steps)
        _, be = heat_run(21, 1.0, dt, steps)
        T = dt * steps
        for j in (5, 10):
            ck.append(c_at(P("be", j), T, be[-1, j], run=ri, note=f"oracle (book Fig 5.9 listing): BE, dt {dt}, node {j}"))
        ck.append({"metric": "probe_max", "probe": P("be", 10), "run": ri, "le": 0.5, "note": "BE stays below the initial maximum"})
        if ri == 0:
            ck.append({"metric": "trace_diff", "probes": [P("fe", 10), P("be", 10)], "le": 0.025,
                       "note": f"at dt 0.0012 FE and BE nearly agree (oracle {np.max(np.abs(fe[1:, 10] - be[1:, 10])):.5f})"})
        else:
            big = float(np.max(np.abs(fe[:, 10])))
            ck.append({"metric": "probe_max", "probe": P("fe", 9), "run": ri, "gt": 0.5,
                       "note": f"FE at dt {dt} is unstable (oracle max |V| {big:.3g})"})
    pops = {"fe": pop("Forward Euler (theta = 0)", 21, heat_params(21, 0.0)),
            "be": pop("Backward Euler (theta = 1)", 21, heat_params(21, 1.0))}
    instr = {f"probe_{p}_v": probe_instr(p, range(21), f"{pops[p]['label']} V(x)") for p in pops}
    book_runs = [{"label": f"dt = {dt}", "dt_ms": dt, "duration_ms": rnd(dt * s, 12)} for dt, s in runs]
    write_example("book_ch05_backward_euler", "Backward Euler: stable at any step size",
        "Backward Euler solves a linear system each step and in return stays stable at any step size, where forward Euler blows up.", 2,
        ["cable", "numerics"],
        "Two copies of the triangle rod run side by side: forward Euler (theta 0) and backward Euler (theta 1, book Fig 5.9). At dt = 0.0012 the two curves almost coincide. At dt = 0.0025 and 0.01 forward Euler explodes while backward Euler still decays smoothly to zero. Backward Euler has to solve A V(n+1) = V(n), a tridiagonal system, every step.",
        ["Look at backward Euler at dt = 0.01: is it still accurate, or only stable? Compare its value at t = 0.4 with the dt = 0.0012 run.",
         "Try dt = 0.1. Backward Euler stays bounded even with a mesh ratio of 40.",
         "Write down the matrix A of book eq. 5.67 for 5 nodes and solve it by hand with the Thomas algorithm of section 5.8.5."],
        pops, {}, instr, 0.0012, 40 * 0.0012,
        {"items": ["5.8", "5.16"], "figures": ["5.9", "5.26"], "pages": [166, 167, 195, 196, 197, 198, 199, 200], "runs": book_runs}, ck,
        {"fe": (0, 0), "be": (0, 0)})

def ex_crank_nicolson():
    runs = [(0.0012, 500), (0.0025, 500)]
    ck = []
    for ri, (dt, steps) in enumerate(runs):
        _, tr = heat_run(21, 0.5, dt, steps, bcl=2)
        for k in (15, 100, 500):
            for j in (0, 10):
                ck.append(c_at(P("rod", j), k * dt, tr[k, j], run=ri, note=f"book Figs 5.10-5.11 listing: dt {dt}, {k} steps, node {j}"))
        ck.append({"metric": "probe_max", "probe": P("rod", 0), "run": ri, "le": 0.5, "note": "stable"})
    pops = {"rod": pop("Rod: sealed left end, clamped right end", 21, heat_params(21, 0.5, bc0=2, bc1=1))}
    instr = {"probe_rod_v": probe_instr("rod", range(21), "V(x)")}
    book_runs = [{"label": f"dt = {dt}", "dt_ms": dt, "duration_ms": rnd(dt * s, 12)} for dt, s in runs]
    write_example("book_ch05_crank_nicolson", "Crank-Nicolson with a sealed end",
        "Crank-Nicolson averages forward and backward Euler; with a sealed left end the triangle drains only through the right end.", 2,
        ["cable", "numerics"],
        "The book's Crank-Nicolson program (Figs 5.11, 5.18, 5.19): theta = 0.5, the left end sealed with the ghost-point trick of eq. 5.75, the right end clamped at 0. Run 0 uses dt = 0.0012, run 1 dt = 0.0025, both for 500 steps (book Fig 5.10a and b). The left end keeps a flat slope while the voltage leaks out at the right.",
        ["Compare the values after 100 steps in run 0 (t = 0.12) and after 48 steps of run 1 (t = 0.12): both are accurate.",
         "Set theta to 1 and compare: backward Euler drains a little more slowly at the same dt because of its first-order error.",
         "Change the left boundary seg1_bc0 from 2 (ghost point) to 1 (clamped) and see the left half drain too."],
        pops, {}, instr, 0.0012, 500 * 0.0012,
        {"items": ["5.10", "5.9"], "figures": ["5.10", "5.11", "5.18", "5.19"], "pages": [167, 168, 169, 170, 171, 187, 188, 189],
         "overlay": "book/reference/out/fig5_10_cn_dt0p0012.csv", "runs": book_runs}, ck, {"rod": (0, 0)})

def ex_accuracy_order():
    T = 0.06
    dts = [0.0012, 0.0006, 0.0003]
    exact = heat_exact(21, T)
    ck = []
    errs = {}
    for ri, dt in enumerate(dts):
        steps = round(T / dt)
        for name, th in (("fe", 0.0), ("be", 1.0), ("cn", 0.5)):
            _, tr = heat_run(21, th, dt, steps)
            v = tr[-1, 10]
            e = v - exact[10]
            errs[(name, ri)] = e
            ck.append(c_at(P(name, 10), T, v, tol=max(abs(e) * 0.15, 1e-8), run=ri,
                           note=f"{name} at dt {dt}: exact {exact[10]:.8f} + error {e:.3e} (within 15 % of the error)"))
    for name in ("fe", "be", "cn"):
        print(name, [f"{errs[(name, k)]:.3e}" for k in range(3)], "ratios", errs[(name, 0)] / errs[(name, 1)], errs[(name, 1)] / errs[(name, 2)])
    pops = {"fe": pop("Forward Euler", 21, heat_params(21, 0.0)), "be": pop("Backward Euler", 21, heat_params(21, 1.0)),
            "cn": pop("Crank-Nicolson", 21, heat_params(21, 0.5))}
    instr = {f"probe_{p}_v": probe_instr(p, [10], f"{pops[p]['label']}: V at x = 0.5") for p in pops}
    book_runs = [{"label": f"dt = {dt}", "dt_ms": dt, "duration_ms": T} for dt in dts]
    write_example("book_ch05_accuracy_order", "Accuracy order of FE, BE and Crank-Nicolson",
        "Halving the step halves the error of forward and backward Euler but quarters the error of Crank-Nicolson (book Table 5.1).", 3,
        ["numerics", "cable"],
        "The triangle rod is solved three times, at dt = 0.0012, 0.0006 and 0.0003, with forward Euler, backward Euler and Crank-Nicolson side by side. The value at x = 0.5 and t = 0.06 is compared with the exact solution of the same 21-node grid. Forward and backward Euler err in opposite directions by similar amounts, each error halving per run. The Crank-Nicolson error is far smaller and drops by four.",
        ["Read the measured values in the check report and compute the error ratios between runs yourself.",
         "Why compare with the exact solution of the 21-node grid, not of the continuous rod? Because the grid error O(dx2) would hide the time error.",
         "Average the forward and backward Euler values. How close is that to Crank-Nicolson, and why?"],
        pops, {}, instr, dts[0], T,
        {"items": ["5.10"], "tables": ["5.1"], "pages": [170, 171, 172], "overlay": "book/reference/out/table5_1.csv", "runs": book_runs},
        ck, {p: (0, 0) for p in pops})

def ex_boundary_conditions():
    dt, steps = 0.0025, 500
    ck = []
    tr = {}
    for name, bcl in (("killed", 1), ("sealed_ghost", 2), ("sealed_natural", 0)):
        tr[name] = heat_run(21, 0.5, dt, steps, bcl=bcl)[1]
    for name in tr:
        for k in (100, 500):
            for j in (0, 10):
                ck.append(c_at(P(name, j), k * dt, tr[name][k, j], note=f"oracle: {name}, step {k}, node {j}"))
    ck.append({"metric": "probe_max", "probe": P("killed", 0), "le": 0.0, "note": "Dirichlet (killed) end stays at 0"})
    ck.append({"metric": "probe_min", "probe": P("killed", 0), "ge": 0.0, "note": "Dirichlet (killed) end stays at 0"})
    r = tr["sealed_ghost"][100, 10] / tr["killed"][100, 10]
    ck.append(ratio(at(P("sealed_ghost", 10), 100 * dt), at(P("killed", 10), 100 * dt), approx=rnd(r), tol=tolv(r),
                    note="the sealed rod keeps more charge in its middle (oracle ratio)"))
    pops = {"killed": pop("Both ends clamped at 0 (Dirichlet, killed end)", 21, heat_params(21, 0.5, bc0=1)),
            "sealed_ghost": pop("Left end sealed (book ghost point)", 21, heat_params(21, 0.5, bc0=2)),
            "sealed_natural": pop("Left end sealed (V0 = V1 style, no ghost)", 21, heat_params(21, 0.5, bc0=0))}
    instr = {f"probe_{p}_v": probe_instr(p, range(21), f"{p}: V(x)") for p in pops}
    write_example("book_ch05_boundary_conditions", "Killed ends and sealed ends",
        "A clamped end lets voltage leak out; a sealed end lets no current through, so the voltage there levels off instead.", 1,
        ["cable", "numerics"],
        "Three triangle rods with Crank-Nicolson at dt = 0.0025. The right end is always clamped at 0. On the left, the first rod is clamped too (a killed end, book p. 159), the second is sealed with the ghost point of eq. 5.75, the third sealed by giving the end node a single neighbour, the simpler V0 = V1 idea of eq. 5.74. The sealed rods drain only to the right and keep more voltage.",
        ["Compare the two sealed variants at step 100. They differ slightly because the end node stands for half a cell in one and a full cell in the other.",
         "Make both ends sealed (seg2_bc1 = 2). Now no charge can leave: the profile flattens to the mean value 0.25 instead of decaying.",
         "Which boundary condition fits the tip of a dendrite, and which one an axon cut by the experimenter?"],
        pops, {}, instr, dt, steps * dt,
        {"items": ["5.9"], "pages": [159, 168, 169], "overlay": "book/reference/out/fig5_10_cn_dt0p0025.csv"}, ck, {p: (0, 0) for p in pops})

# ------------------------------------------------------------------ chapter 5: full linear cable

def ex_constant_input():
    n, L = 401, 25.0
    runs = [(0.5, 0.31, 484), (0.0, 0.0062, 24194), (0.0, 0.00625, 24194)]
    ck = []
    sites = {"input1": [160], "input2": [240], "both": [160, 240]}
    fe_bad = None
    for ri, (th, dt, steps) in enumerate(runs):
        T = dt * steps
        for name, ss in sites.items():
            m = line(n, L, 2.0, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)])
            Iv = np.zeros(n)
            for s in ss:
                Iv[s] = 100.0
            rec = [160, 180, 200, 201, 240]
            t, tr = run_passive(m, th, dt, steps, lambda t: Iv, record=rec)
            if ri < 2:
                ck.append(c_at(P(name, 200), T, tr[-1, 2], run=ri, note=f"oracle: {name}, x = 0 at 150 ms"))
                ck.append(c_at(P(name, 160), T, tr[-1, 0], run=ri, note=f"oracle: {name}, x = -1 mm at 150 ms"))
                if name == "both":
                    k20 = round(20.0 / dt)
                    ck.append(c_at(P(name, 200), k20 * dt, tr[k20, 2], run=ri, note="oracle: x = 0 at about one time constant (20 ms)"))
                    ck.append(c_at(P(name, 200), T, 5.86, tol=0.06, run=ri, note="book Fig 5.13a: about 5.86 mV at x = 0"))
                    ck.append(c_at(P(name, 160), T, 9.03, tol=0.09, run=ri, note="book Fig 5.13b: about 9.03 mV at x = -1 mm"))
            elif name == "both":
                fe_bad = tr
                d = tr[-1, 2] - tr[-1, 3]
                ck.append(diff(at(P(name, 200), T), at(P(name, 201), T), run=ri, approx=rnd(d), tol=max(abs(d) * 0.01, 1e-4),
                               note="FE at dt 0.00625: neighbouring compartments split apart (oracle)"))
    print("fe_bad end", fe_bad[-1])
    pops = {}
    for name, ss in sites.items():
        ps = merge(PASSIVE, {"theta": 0.5}, seg(1, ncomp=n, len_um=n * L, radius_um=2.0, bc0=1, bc1=1))
        for J, s in enumerate(ss, 1):
            ps.update(inj(J, comp=s, amp=100.0))
        pops[name] = pop({"input1": "Input 1 only (x = -1 mm)", "input2": "Input 2 only (x = +1 mm)", "both": "Both inputs"}[name], n, ps)
    instr = {f"probe_{p}_v": probe_instr(p, range(0, n, 8), f"{pops[p]['label']}: V(x), every 8th compartment") for p in pops}
    instr["probe_both_sites"] = probe_instr("both", [160, 200, 240], "Both inputs: V at -1, 0 and +1 mm (Fig 5.13)")
    book_runs = [{"label": "Crank-Nicolson, dt 0.31 ms", "dt_ms": 0.31, "duration_ms": rnd(0.31 * 484, 12)},
                 {"label": "forward Euler, dt 0.0062 ms", "dt_ms": 0.0062, "duration_ms": rnd(0.0062 * 24194, 12),
                  "params": [{"node": p, "name": "theta", "value": 0.0} for p in sorted(pops)]},
                 {"label": "forward Euler, dt 0.00625 ms (unstable)", "dt_ms": 0.00625, "duration_ms": rnd(0.00625 * 24194, 12),
                  "params": [{"node": p, "name": "theta", "value": 0.0} for p in sorted(pops)]}]
    write_example("book_ch05_constant_input", "Two constant inputs, solved three ways",
        "Crank-Nicolson reaches the same steady state in 484 steps that forward Euler needs 24,194 for, and forward Euler breaks at 0.00625 ms.", 2,
        ["cable", "numerics"],
        "The book's numerical version of the two-source problem (Figs 5.12, 5.13, 5.20): a 10 mm dendrite clamped at both ends, 100 pA at -1 and +1 mm. Run 0 is Crank-Nicolson at dt = 0.31 ms. Run 1 is forward Euler at 0.0062 ms, 50 times smaller. Both end at 5.86 mV in the middle and 9.03 mV under the inputs after 150 ms. Run 2, forward Euler at 0.00625 ms, slowly grows a zig-zag.",
        ["Compute the forward-Euler stability number 4 delta + phi gm of book eq. 5.79 for dt = 0.0062 and 0.00625 ms (delta = phi a/(2 rL dx2)).",
         "Run 0 again with theta = 1. Backward Euler reaches the same steady state; compare the values at 20 ms.",
         "Watch how fast the middle charges compared with the membrane time constant tau = rm cm = 20 ms."],
        pops, {}, instr, 0.31, 0.31 * 484,
        {"items": ["5.11", "5.12"], "figures": ["5.12", "5.13", "5.20"], "tables": ["5.2"], "pages": [172, 173, 174, 175, 176, 177, 178, 189, 190, 191],
         "overlay": "book/reference/out/fig5_12.csv", "runs": book_runs}, ck, {p: (0, 0) for p in pops})

def ex_alpha_input():
    n, L = 241, 25.0
    dt, steps = 0.05, 200
    m = line(n, L, 2.0, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)])
    def I(t):
        z = np.zeros(n); z[120] = ALPHA_AMP * alpha(t, 0.5); return z
    t, tr = run_passive(m, 0.5, dt, steps, I)
    ck = []
    for j, col in ((120, "v_0mm"), (160, "v_1mm"), (200, "v_2mm")):
        for k in (20, 50, 100, 200):
            ck.append(c_at(P("cable", j), k * dt, tr[k, j], note=f"oracle (book Figs 5.21, 6.19): compartment {j} at {k * dt:.2f} ms"))
    kp = int(np.argmax(tr[:, 120]))
    ck.append(diff(at(P("cable", 120), 1.1), at(P("cable", 120), 0.9), ge=0.0, note=f"centre voltage peaks at about 1 ms, after the current (oracle peak at {kp * dt:.2f} ms)"))
    ck.append(diff(at(P("cable", 120), 1.1), at(P("cable", 120), 1.3), ge=0.0, note="and falls again after its peak"))
    ck.append(c_at(P("cable", 120), kp * dt, tr[kp, 120], note="oracle: peak value at the injection site"))
    k1 = int(np.argmax(tr[:, 160])); k2 = int(np.argmax(tr[:, 200]))
    ck.append(diff(at(P("cable", 200), k2 * dt), at(P("cable", 160), k1 * dt), lt=0.0, note=f"the response shrinks with distance (peaks at {k1 * dt:.2f} and {k2 * dt:.2f} ms)"))
    for j in (100, 140, 180):
        ck.append(c_at(P("cable", j), 2.5, tr[50, j], note=f"Fig 5.14b snapshot at 2.5 ms, compartment {j}"))
        ck.append(c_at(P("cable", j), 10.0, tr[200, j], note=f"Fig 5.14b snapshot at 10 ms, compartment {j}"))
    pops = {"cable": pop("Dendrite, 6 mm (241 compartments)", n, merge(PASSIVE, {"theta": 0.5},
            seg(1, ncomp=n, len_um=n * L, radius_um=2.0, bc0=1, bc1=1), inj(1, comp=120, kind=1, amp=rnd(ALPHA_AMP, 7), tau=0.5)))}
    instr = {"probe_cable_v": probe_instr("cable", range(n), "V along the cable"),
             "probe_cable_sites": probe_instr("cable", [120, 160, 200], "V at 0, 1 and 2 mm (Fig 5.14a)")}
    write_example("book_ch05_alpha_input", "A brief input current spreading along a dendrite",
        "An alpha-shaped current pulse at the centre of a 6 mm dendrite: the voltage peaks later and lower the farther you look.", 1,
        ["cable", "biophysics", "stimulus"],
        "A 551.8 pA alpha current peaking at 0.5 ms enters the middle of a 6 mm dendrite clamped at both ends (book Figs 5.14 and 5.21, Crank-Nicolson at dt = 0.05 ms). The voltage at the site peaks at 1 ms, after the current. One and two millimetres away the response is smaller and later. At 10 ms the current is long gone but the voltage is still spread over the cable.",
        ["Change the time-to-peak inj1_tau from 0.5 to 2 ms. The voltage peak moves later but by less than 1.5 ms.",
         "Halve the radius. The response at 1 mm drops much more than at the injection site.",
         "Book Fig 6.19 computes this with compartment notation. Here both are the same program: each node is a 25 um compartment."],
        pops, {}, instr, dt, steps * dt,
        {"items": ["5.13", "6.4"], "figures": ["5.14", "5.21", "6.19"], "pages": [178, 179, 191, 192, 238, 239, 240],
         }, ck, {"cable": (0, 0)})

# ------------------------------------------------------------------ chapter 5: action potentials

HH = {"active": 1.0, "rL": 100.0, "theta": 0.5, "spike_thresh": 0.0}

def axon_model(n=101, L=40.0, a=1.0):
    return Model([L] * n, [a] * n, chain(n), 100.0, gna=[120] * n, gk=[36] * n, gl=[0.3] * n,
                 bcs=[(0, 3, 0.0), (n - 1, 3, 0.0)], V0=[-65.0] * n, active=True)

def ex_colliding_aps():
    n = 101
    runs = [("Crank-Nicolson, staggered gates (scheme 0)", 0.5, 0.02, 400, 0),
            ("Crank-Nicolson, book listing order (scheme 1)", 0.5, 0.02, 400, 1),
            ("backward Euler", 1.0, 0.02, 400, 0),
            ("Crank-Nicolson, dt 0.1 ms", 0.5, 0.1, 80, 0),
            ("forward Euler, dt 0.02 ms (unstable)", 0.0, 0.02, 400, 0),
            ("forward Euler, dt 0.01 ms", 0.0, 0.01, 800, 0)]
    ck = []
    nsp0 = None
    for ri, (label, th, dt, steps, sch) in enumerate(runs):
        m = axon_model()
        try:
            with np.errstate(all="ignore"):
                t, tr = run_passive(m, th, dt, steps, scheme=sch)
        except Exception as e:
            tr = None
        finite = tr is not None and np.all(np.isfinite(tr))
        if not finite:
            ck.append({"metric": "run_error", "run": ri, "code": "nonfinite_state", "note": "forward Euler: 2 delta = phi g = 0.625 per side breaks the stability limit (the run diverges)"})
            continue
        t1 = crossing(t, tr[:, 25], 0.0); t2 = crossing(t, tr[:, 50], 0.0)
        vel = 1.0 / (crossing(t, tr[:, 37], 0.0) - crossing(t, tr[:, 12], 0.0))
        print(label, "t1mm", t1, "t2mm", t2, "vel", vel, "peaks", tr[:, 25].max(), tr[:, 50].max())
        ck.append({"metric": "crossing_time", "probe": P("axon", 25), "level": 0.0, "run": ri, "approx": rnd(t1), "tol": 0.002,
                   "note": f"oracle ({label}): AP arrives at 1 mm"})
        ck.append({"metric": "crossing_velocity", "probes": [P("axon", 12), P("axon", 37)], "level": 0.0, "distance_mm": 1.0, "run": ri,
                   "approx": rnd(vel), "tol": 0.002, "note": f"oracle ({label}): speed between 0.5 and 1.5 mm"})
        if ri == 0:
            nsp0 = sum(ncross(tr[1:, j], 0.0) for j in range(n))
            ck += [{"metric": "crossing_time", "probe": P("axon", 25), "level": 0.0, "approx": 2.35, "tol": 0.25,
                    "note": "book Fig 5.16a: about 2.4 ms to reach 1 mm (book: about 1 mm per 2.5 ms)"},
                   {"metric": "crossing_velocity", "probes": [P("axon", 12), P("axon", 37)], "level": 0.0, "distance_mm": 1.0, "approx": 0.47,
                    "tol": 0.05, "note": "constant conduction speed 0.47 mm/ms (book-gap's 0.40 is not what the book algorithm gives)"},
                   {"metric": "crossing_velocity", "probes": [P("axon", 25), P("axon", 37)], "level": 0.0, "distance_mm": 0.48, "approx": 0.47,
                    "tol": 0.05, "note": "same speed between 1 and 1.48 mm: constant velocity"}]
            for j in (0, 13, 25, 38, 50, 63, 75, 88, 100):
                ck.append({"metric": "crossing_count", "probe": P("axon", j), "level": 0.0, "between": [1, 1],
                           "note": f"compartment {j} fires exactly once: the APs annihilate"})
            ck.append(diff({"metric": "probe_max", "probe": P("axon", 50)}, {"metric": "probe_max", "probe": P("axon", 25)},
                           approx=rnd(tr[:, 50].max() - tr[:, 25].max()), tol=0.01, note="collision peak at 2 mm is higher (oracle)"))
            ck.append(diff({"metric": "probe_max", "probe": P("axon", 38)}, {"metric": "probe_max", "probe": P("axon", 13)},
                           between=[-2.0, 2.0], note="the AP keeps its shape: equal peaks at 0.52 and 1.52 mm"))
            ck.append({"metric": "trace_diff", "probes": [P("axon", 25), P("axon", 75)], "le": 0.001, "note": "symmetric axon: 1 mm and 3 mm traces agree"})
            ck.append(c_at(P("axon", 25), 3.0, tr[150, 25], tol=2e-4, note="oracle: Fig 5.17a snapshot at 3 ms, 1 mm"))
            ck.append(c_at(P("axon", 50), 4.5, tr[225, 50], tol=2e-4, note="oracle: Fig 5.17b snapshot at 4.5 ms, 2 mm"))
    pops = {"axon": pop("Squid-type axon, 4 mm (101 compartments of 40 um)", n,
            merge(HH, seg(1, ncomp=n, len_um=4040.0, radius_um=1.0, bc0=3, bc1=3)), comp="bionet.cable_hh")}
    instr = {"probe_axon_v": probe_instr("axon", range(n), "V(x, t) for the space-time plot (Fig 5.16b)"),
             "probe_axon_sites": probe_instr("axon", [25, 50], "V at 1 mm and 2 mm (Fig 5.16a)"),
             "raster_axon": raster("axon", "Spikes per compartment")}
    book_runs = []
    for (label, th, dt, steps, sch) in runs:
        r = {"label": label, "dt_ms": dt, "duration_ms": rnd(dt * steps, 12), "params": []}
        if th != 0.5:
            r["params"].append({"node": "axon", "name": "theta", "value": th})
        if sch:
            r["params"].append({"node": "axon", "name": "scheme", "value": float(sch)})
        if not r["params"]:
            del r["params"]
        book_runs.append(r)
    write_example("book_ch05_colliding_aps", "Colliding action potentials",
        "Action potentials started at both ends of a 4 mm axon travel inward at 0.47 mm/ms and annihilate when they meet.", 2,
        ["cable", "biophysics", "ion_channels"],
        "A 4 mm squid-type axon of radius 1 um with Hodgkin-Huxley channels in each of 101 compartments (book Figs 5.15 to 5.17). Both ends are kicked at t = 0, so two action potentials run toward the middle at constant speed and shape. They meet at 2 mm, where the peak is a little higher, and vanish: the membrane behind each is refractory. Every compartment fires exactly once.",
        ["Open the space-time probe as a heat map: parallel straight stripes mean constant speed and shape (Fig 5.16b).",
         "Compare run 3 (dt = 0.1 ms) with run 0. The book says the larger step still works; check the speed.",
         "Run 4 uses forward Euler at dt = 0.02 ms and diverges. Halve dt (run 5) and it works again.",
         "Raise the temperature factor phi to 3: the AP gets faster and narrower."],
        pops, {}, instr, 0.02, 8.0,
        {"items": ["5.14", "5.15", "6.5", "5.16"], "figures": ["5.15", "5.16", "5.17", "5.22", "5.23", "5.24", "6.20"],
         "pages": [179, 180, 181, 182, 183, 184, 185, 186, 192, 193, 194, 195, 240, 241], "overlay": "book/reference/out/fig5_16.csv",
         "runs": book_runs}, ck, {"axon": (nsp0, nsp0)})

# ------------------------------------------------------------------ chapter 6

def ex_compartment_size():
    Lb = [40.0] * 24 + [200.0] + [40.0] * 75
    nb = len(Lb)
    mb = Model(Lb, [1.0] * nb, chain(nb), 100.0, gna=[120] * nb, gk=[36] * nb, gl=[0.3] * nb,
               bcs=[(0, 3, 0.0), (nb - 1, 3, 0.0)], V0=[-65.0] * nb, active=True)
    t, tb = run_passive(mb, 0.5, 0.02, 400)
    mu = axon_model()
    _, tu = run_passive(mu, 0.5, 0.02, 400)
    e_big = float(np.max(np.abs(tb[1:, 24] - tb[1:, 73])))
    e_reg = float(np.max(np.abs(tb[1:, 12] - tb[1:, 87])))
    print("Fig 6.8 e_big", e_big, "e_reg", e_reg)
    ck = [{"metric": "trace_diff", "probes": [P("one_big", 24), P("one_big", 73)], "approx": rnd(e_big), "tol": 0.01,
           "note": "oracle: big compartment (1.06 mm) vs its mirror (3.10 mm)"},
          {"metric": "trace_diff", "probes": [P("one_big", 12), P("one_big", 87)], "approx": rnd(e_reg), "tol": 0.01,
           "note": "oracle: regular compartment (0.50 mm) vs its mirror (3.66 mm)"},
          ratio({"metric": "trace_diff", "probes": [P("one_big", 24), P("one_big", 73)]},
                {"metric": "trace_diff", "probes": [P("one_big", 12), P("one_big", 87)]}, ge=3.0,
                note="book Fig 6.8: the large compartment visibly degrades the AP (more than 3 times the regular mismatch)"),
          {"metric": "trace_diff", "probes": [P("one_big", 24), P("one_big", 73)], "ge": 1.0, "note": "by more than 1 mV"},
          {"metric": "trace_diff", "probes": [P("uniform", 25), P("uniform", 75)], "le": 0.001, "note": "the uniform axon is symmetric"},
          c_at(P("one_big", 24), 3.0, tb[150, 24], tol=2e-4, note="oracle: big compartment at 3 ms (Fig 6.8a)"),
          c_at(P("one_big", 73), 3.0, tb[150, 73], tol=2e-4, note="oracle: its mirror at 3 ms")]
    pops = {"uniform": pop("Uniform axon: 101 x 40 um", 101, merge(HH, seg(1, ncomp=101, len_um=4040.0, radius_um=1.0, bc0=3, bc1=3)), comp="bionet.cable_hh"),
            "one_big": pop("Axon with one 200 um compartment at 1.06 mm", nb, merge(HH, {"nseg": 3.0},
                seg(1, ncomp=24, len_um=960.0, radius_um=1.0, bc0=3), seg(2, parent=1, ncomp=1, len_um=200.0, radius_um=1.0),
                seg(3, parent=2, ncomp=75, len_um=3000.0, radius_um=1.0, bc1=3)), comp="bionet.cable_hh")}
    instr = {"probe_one_big_v": probe_instr("one_big", range(nb), "One big compartment: V(x, t)"),
             "probe_uniform_v": probe_instr("uniform", range(101), "Uniform: V(x, t)"),
             "probe_pairs": probe_instr("one_big", [12, 24, 73, 87], "Big compartment, regular one and their mirrors")}
    write_example("book_ch06_compartment_size", "How long may a compartment be?",
        "Replacing one 40 um compartment by a 200 um one distorts the action potential there, while its mirror image stays clean.", 2,
        ["compartments", "numerics", "cable"],
        "Two colliding-AP axons. The uniform one has 101 compartments of 40 um. In the other, compartment 24 is 200 um long, centred at 1.06 mm (book Fig 6.8). Compare its voltage with the mirror compartment at 3.10 mm. They should be identical, but the big one is off by several millivolts. The d-lambda rule of eq. 6.1 gives lambda_100 = 0.399 mm, so compartments should stay below about 40 um.",
        ["Compute lambda_100 of eq. 6.1 for a = 1 um, rL = 100 ohm cm, cm = 1 uF/cm2 and divide by 10.",
         "Make the big compartment 80 um and then 400 um. How does the mismatch grow?",
         "Plot the big compartment and its mirror on one graph at around 3 ms: the big one rises in a coarser step."],
        pops, {}, instr, 0.02, 8.0,
        {"items": ["6.2", "6.6"], "figures": ["6.4", "6.8"], "pages": [207, 208, 219, 220]}, ck,
        {"uniform": (101, 101), "one_big": (nb, nb)})

def ex_unequal_compartments():
    n1, L1, n2, L2 = 400, 25.0, 1000, 10.0
    Ls = [L1] * n1 + [L2] * n2
    as_ = [2.0] * n1 + [1.0] * n2
    n = n1 + n2
    m = Model(Ls, as_, chain(n), 200.0, gl=[0.05] * n, bcs=[(0, 1, 0.0), (n - 1, 1, 0.0)], E=(50.0, -77.0, 0.0))
    Iv = np.zeros(n); Iv[n1 - 1] = 100.0
    dt, steps = 5.0, 60
    v = run_passive(m, 1.0, dt, steps, lambda t: Iv)[1][-1]
    T = dt * steps
    rm, rL = 2e4, 200.0
    lam = lambda a: math.sqrt(a * 1e-4 * rm / (2 * rL)) * 10    # mm
    Ginf = lambda a: math.pi * (a * 1e-4) ** 2 / (rL * lam(a) / 10)   # S
    V0 = 100e-12 / (Ginf(2.0) + Ginf(1.0)) * 1e3
    l1, l2 = lam(2.0), lam(1.0)
    print("junction", V0, v[n1 - 1], v[n1], "lambdas", l1, l2)
    ck = [c_at(P("cable", n1 - 1), T, v[n1 - 1], note="oracle: last thick compartment (input site)"),
          c_at(P("cable", n1), T, v[n1], note="oracle: first thin compartment"),
          c_at(P("cable", n1 - 1), T, V0, tol=0.02 * V0, note="two semi-infinite cables: V0 = I/(G1 + G2), G = pi a2/(rL lambda) (2 %)"),
          ratio(at(P("cable", n1), T), at(P("cable", n1 - 1), T), approx=rnd(v[n1] / v[n1 - 1]), tol=1e-4, note="oracle: continuity across the junction"),
          ratio(at(P("cable", n1), T), at(P("cable", n1 - 1), T), between=[0.97, 1.0], note="voltage is (almost) continuous at the junction")]
    # decay in each part
    xa = (n1 - 1 - 40)
    ck.append(ratio(at(P("cable", xa), T), at(P("cable", n1 - 1), T), approx=rnd(v[xa] / v[n1 - 1]), tol=1e-4, note="oracle: 1 mm into the thick part"))
    ck.append(ratio(at(P("cable", xa), T), at(P("cable", n1 - 1), T), approx=rnd(math.exp(-1.0 / l1)), rel_tol=0.02, note="thick part decays with lambda = 1 mm"))
    xb = n1 + 70
    dist = 0.0125 + 0.005 + 0.01 * 70     # mm from the input-site centre to compartment xb centre
    ck.append(ratio(at(P("cable", xb), T), at(P("cable", n1), T), approx=rnd(v[xb] / v[n1]), tol=1e-4, note="oracle: 0.7 mm into the thin part"))
    ck.append(ratio(at(P("cable", xb), T), at(P("cable", n1), T), approx=rnd(math.exp(-0.7 / l2)), rel_tol=0.02,
                    note=f"thin part decays with lambda = {l2:.3f} mm"))
    pops = {"cable": pop("2 um dendrite (400 x 25 um) joined to a 1 um dendrite (1000 x 10 um)", n, merge(PASSIVE, {"theta": 1.0, "nseg": 2.0},
            seg(1, ncomp=n1, len_um=n1 * L1, radius_um=2.0, bc0=1), seg(2, parent=1, ncomp=n2, len_um=n2 * L2, radius_um=1.0, bc1=1),
            inj(1, comp=n1 - 1, amp=100.0)))}
    instr = {"probe_cable_v": probe_instr("cable", list(range(0, n1, 4)) + list(range(n1, n, 10)), "V along the cable (0.1 mm apart)")}
    write_example("book_ch06_unequal_compartments", "Compartments of different size and radius",
        "A thick dendrite meets a thin one: the voltage stays continuous at the junction and each part decays with its own lambda.", 3,
        ["compartments", "cable", "biophysics"],
        "A 10 mm dendrite of radius 2 um (compartments of 25 um) is joined to a 10 mm dendrite of radius 1 um (compartments of 10 um). 100 pA enter at the junction. The steady voltage is the same on both sides of the junction, about 11.8 mV. It falls with lambda = 1 mm into the thick part and with lambda = 0.71 mm into the thin part. The coupling between the two unequal compartments uses book eq. 6.11.",
        ["Predict the junction voltage from the two input conductances before reading it: the thin side takes only about a quarter of the current.",
         "Swap the radii of the two segments. Where does the input current mostly flow now?",
         "Check eq. 6.11: why is the coupling density from the thick to the thin compartment different from thin to thick?"],
        pops, {}, instr, dt, T, {"items": ["6.3", "6.11"], "pages": [208, 209, 210, 211, 212, 213, 214, 238]}, ck, {"cable": (0, 0)})

def myelin_layout():
    Ls, kinds, segs = [], [], []
    def add(n, L, k):
        Ls.extend([L / n] * n); kinds.extend([k] * n)
    add(40, 1600.0, "u")
    for i in range(1, 11):
        add(10, 2000.0, "m")
        if i < 10:
            add(1, 3.0, "n")
    add(40, 1600.0, "u")
    return Ls, kinds

def ex_myelinated():
    Ls, kinds = myelin_layout()
    n = len(Ls)
    sc = lambda k, u, m_, nd: {"u": u, "m": m_, "n": nd}[k]
    m = Model(Ls, [2.0] * n, chain(n), 100.0, cm=[sc(k, 1, 0.005, 1) for k in kinds], gna=[120 * sc(k, 2, 0, 10) for k in kinds],
              gk=[36 * sc(k, 2, 0, 10) for k in kinds], gl=[0.3 * sc(k, 2, 0.005, 10) for k in kinds], bcs=[(0, 3, 0.0)],
              V0=[-65.0] * n, active=True)
    t, tr = run_passive(m, 0.5, 0.02, 400)
    pos = np.cumsum(Ls) - np.array(Ls) / 2      # um
    nodes = [i for i, k in enumerate(kinds) if k == "n"]
    tc = [crossing(t, tr[:, j], 0.0) for j in range(n)]
    v_un = (pos[30] - pos[10]) / 1000 / (tc[30] - tc[10])
    v_my = (pos[nodes[-1]] - pos[nodes[0]]) / 1000 / (tc[nodes[-1]] - tc[nodes[0]])
    fronts = []
    for s in (100, 200, 300):
        reached = [j for j in range(n) if np.any(tr[:s + 1, j] >= 0)]
        fronts.append(pos[max(reached)] / 1000)
    print("myelin v_un", v_un, "v_my", v_my, "fronts", fronts, "nodes", nodes[0], nodes[-1])
    ck = [{"metric": "crossing_velocity", "probes": [P("axon", 10), P("axon", 30)], "level": 0.0, "distance_mm": rnd((pos[30] - pos[10]) / 1000),
           "approx": rnd(v_un), "tol": 0.003, "note": "oracle: speed in the bare (unmyelinated) start"},
          {"metric": "crossing_velocity", "probes": [P("axon", nodes[0]), P("axon", nodes[-1])], "level": 0.0,
           "distance_mm": rnd((pos[nodes[-1]] - pos[nodes[0]]) / 1000), "approx": rnd(v_my), "rel_tol": 0.01, "note": "oracle: speed from the first to the last node of Ranvier"},
          ratio({"metric": "crossing_velocity", "probes": [P("axon", nodes[0]), P("axon", nodes[-1])], "level": 0.0, "distance_mm": rnd((pos[nodes[-1]] - pos[nodes[0]]) / 1000)},
                {"metric": "crossing_velocity", "probes": [P("axon", 10), P("axon", 30)], "level": 0.0, "distance_mm": rnd((pos[30] - pos[10]) / 1000)},
                ge=5.0, note="book Fig 6.10: saltatory conduction is far faster than the bare axon (at least 5 times)"),
          {"metric": "crossing_count", "probe": P("axon", n - 1), "level": 0.0, "between": [1, 1], "note": "the AP re-enters the bare end and reaches the far end"}]
    for j in (nodes[0], nodes[4], nodes[-1], 160, n - 1):
        ck.append({"metric": "crossing_time", "probe": P("axon", j), "level": 0.0, "approx": rnd(tc[j]), "tol": 0.005,
                   "note": f"oracle: arrival at {pos[j] / 1000:.2f} mm"})
    # fronts as in Fig 6.10: the last compartment reached by 2, 4, 6 ms
    for s, fr in zip((2.0, 4.0, 6.0), fronts):
        j = int(np.argmin(np.abs(pos / 1000 - fr)))
        ck.append({"metric": "crossing_time", "probe": P("axon", j), "level": 0.0, "le": s,
                   "note": f"Fig 6.10: front at {fr:.2f} mm by {s:.0f} ms (L-cable C4: 1.34 / 17.12 / 21.85 mm)"})
    params = merge(HH, {"nseg": 21.0}, seg(1, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=2, gk_scale=2, gl_scale=2, bc0=3))
    K = 1
    for i in range(1, 11):
        K += 1
        params.update(seg(K, parent=K - 1, ncomp=10, len_um=2000.0, radius_um=2.0, cm_scale=0.005, gna_scale=0, gk_scale=0, gl_scale=0.005))
        if i < 10:
            K += 1
            params.update(seg(K, parent=K - 1, ncomp=1, len_um=3.0, radius_um=2.0, gna_scale=10, gk_scale=10, gl_scale=10))
    params.update(seg(21, parent=20, ncomp=40, len_um=1600.0, radius_um=2.0, gna_scale=2, gk_scale=2, gl_scale=2))
    pops = {"axon": pop("Partially myelinated axon, 23.2 mm (189 compartments)", n, params, comp="bionet.cable_hh")}
    instr = {"probe_axon_v": probe_instr("axon", range(n), "V(x, t), all 189 compartments"),
             "probe_axon_nodes": probe_instr("axon", nodes, "V at the nine nodes of Ranvier"),
             "raster_axon": raster("axon", "Spikes per compartment")}
    write_example("book_ch06_myelinated_axon", "Saltatory conduction in a myelinated axon",
        "With myelin between nodes of Ranvier the action potential jumps from node to node and crosses 20 mm in about 2 ms.", 3,
        ["compartments", "biophysics", "ion_channels"],
        "The book's myelinated axon (Tables 6.1 and 6.2, Fig 6.10): 1.6 mm of bare axon, ten 2 mm myelinated stretches with nine 3 um nodes of Ranvier between them, and 1.6 mm of bare axon. An AP started at the left end crawls through the first bare part. Then it races across the myelin, where low capacitance and no channels let the voltage spread fast. The nodes, with ten times the channel density, regenerate it.",
        ["Compare the arrival times at the first and the last node with the time spent in the first 1.6 mm.",
         "Set the myelin capacitance scale of the internodes (seg2_cm_scale, seg4_cm_scale and so on) back to 1 for one internode and watch the AP stall there.",
         "Remove the channels from one node (its gna_scale to 0). Can the AP jump over a dead node?"],
        pops, {}, instr, 0.02, 8.0,
        {"items": ["6.1", "6.7"], "figures": ["6.1", "6.2", "6.9", "6.10"], "tables": ["6.1", "6.2"], "pages": [204, 205, 206, 220, 221, 222, 223, 224]},
        ck, {"axon": (n, n)})

def tree_nbrs(order="a"):
    nb = [[] for _ in range(160)]
    def lk(a, b):
        nb[a].append(b); nb[b].append(a)
    for s in range(4):
        for i in range(39):
            lk(40 * s + i, 40 * s + i + 1)
    lk(39, 80); lk(79, 80); lk(119, 120)
    return nb

def tree_model(bc):
    return Model([25.0] * 160, [2.0] * 160, tree_nbrs(), 200.0, gl=[0.05] * 160, bcs=[(0, bc, 0.0), (40, bc, 0.0), (159, bc, 0.0)], E=(50.0, -77.0, 0.0))

def tree_params(bc):
    return merge(PASSIVE, {"theta": 0.5, "nseg": 4.0},
                 seg(1, ncomp=40, len_um=1000.0, radius_um=2.0, bc0=bc),
                 seg(2, parent=3, attach=0, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=bc),
                 seg(3, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0),
                 seg(4, parent=3, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=bc),
                 inj(1, comp=60, kind=1, amp=rnd(ALPHA_AMP, 7), tau=0.5))

def tree_I(t, site=60):
    z = np.zeros(160); z[site] = ALPHA_AMP * alpha(t, 0.5); return z

def ex_branched():
    ck = []
    for ri, bc in enumerate((1, 2)):
        _, tr = run_passive(tree_model(bc), 0.5, 0.05, 200, tree_I)
        for k in (50, 200):
            for j in (0, 20, 39, 41, 60, 79, 80, 100, 120, 159):
                ck.append(c_at(P("tree", j), k * 0.05, tr[k, j], run=ri,
                               note=f"oracle ({'Dirichlet' if bc == 1 else 'sealed'}): book compartment {j + 1} at {k * 0.05:.1f} ms"))
        if bc == 1:
            for j in (0, 40, 159):
                ck.append({"metric": "probe_max", "probe": P("tree", j), "run": ri, "le": 0.0, "note": f"Dirichlet end (book compartment {j + 1}) stays 0"})
        else:
            ck.append({"metric": "probe_min", "probe": P("tree", 159), "run": ri, "window_ms": [5.0, 10.0], "gt": 0.0, "note": "sealed end holds charge"})
        ck.append(ratio(at(P("tree", 39), 10.0), at(P("tree", 80), 10.0), run=ri, between=[0.95, 1.05],
                        note="continuous across the branch point (book compartments 40 and 81)"))
    pops = {"tree": pop("Branched dendrite: 4 segments x 40 compartments (book numbering)", 160, tree_params(1))}
    instr = {"probe_tree_v": probe_instr("tree", range(160), "V of all 160 compartments (book Fig 6.15 x-axis)")}
    book_runs = [{"label": "Dirichlet (killed) ends", "dt_ms": 0.05, "duration_ms": 10.0},
                 {"label": "sealed ends", "dt_ms": 0.05, "duration_ms": 10.0,
                  "params": [{"node": "tree", "name": n_, "value": 2.0} for n_ in ("seg1_bc0", "seg2_bc1", "seg4_bc1")]}]
    write_example("book_ch06_branched_passive", "A branched passive dendrite",
        "Current injected into one branch of a Y-shaped dendrite spreads through the branch point into the other branches.", 2,
        ["compartments", "cable"],
        "Four 1 mm segments of 40 compartments, numbered as in book Fig 6.13: segments 1 and 2 meet segment 3 at its left end, segment 4 continues it. An alpha current enters book compartment 61, in the middle of segment 2. Snapshots at 2.5 and 10 ms reproduce book Fig 6.15. Run 0 clamps the three free ends at 0, run 1 seals them and the voltage stays in the tree.",
        ["Probe compartments 40 and 81 (indices 39 and 80): the voltage is continuous across the branch point.",
         "Move the injection to compartment 140 on segment 4 and compare how much reaches segments 1 and 2.",
         "Halve the radius of segment 1 only. Does more or less current flow into it?"],
        pops, {}, instr, 0.05, 10.0,
        {"items": ["6.8", "6.9"], "figures": ["6.11", "6.12", "6.13", "6.14", "6.15", "6.21", "6.22", "6.23", "6.24"],
         "pages": [225, 226, 227, 228, 229, 230, 231, 232, 233, 242, 243, 244], "runs": book_runs},
        ck, {"tree": (0, 0)})

def ex_hines():
    # tree_b = same tree with a different segment order (Hines root = book compartment 81)
    pb = merge(PASSIVE, {"theta": 0.5, "nseg": 4.0},
               seg(1, ncomp=40, len_um=1000.0, radius_um=2.0),
               seg(2, parent=1, attach=0, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),
               seg(3, parent=1, attach=0, rev=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),
               seg(4, parent=1, attach=1, ncomp=40, len_um=1000.0, radius_um=2.0, bc1=1),
               inj(1, comp=100, kind=1, amp=rnd(ALPHA_AMP, 7), tau=0.5))
    amap = lambda jb: {0: 80, 1: 0, 2: 40, 3: 120}[jb // 40] + jb % 40
    _, tr = run_passive(tree_model(1), 0.5, 0.05, 200, tree_I)
    pk = float(np.max(np.abs(tr)))
    ck = []
    for jb in (100, 40, 79, 80, 0, 39, 159):
        ja = amap(jb)
        ck.append({"metric": "trace_diff", "probes": [P("tree_a", ja), P("tree_b", jb)], "le": rnd(2e-5 * pk + 1e-6),
                   "note": f"same physical compartment (book {ja + 1}) numbered {ja} and {jb}: identical voltage"})
        ck.append(c_at(P("tree_b", jb), 2.5, tr[50, ja], note=f"oracle at 2.5 ms, book compartment {ja + 1}"))
    _, trb = run_passive(tree_model(1), 1.0, 20.0, 20, lambda t: np.where(np.arange(160) == 60, 100.0, 0.0))
    ck.append({"metric": "probe_max", "probe": P("tree_a", 60), "run": 1, "lt": 1000.0, "note": "backward Euler at dt = 20 ms stays bounded (diagonally dominant matrix)"})
    ck.append({"metric": "run_error", "run": 2, "code": "nonfinite_state", "note": "forward Euler at dt = 0.05 ms: phi g = 4 per side, far beyond 1/2; the run diverges"})
    pops = {"tree_a": pop("Tree numbered as in book Fig 6.13 (root: compartment 1)", 160, tree_params(1)),
            "tree_b": pop("Same tree, segments listed in another order (root: compartment 81)", 160, pb)}
    instr = {"probe_a": probe_instr("tree_a", range(160), "Tree A: all compartments"),
             "probe_b": probe_instr("tree_b", range(160), "Tree B: all compartments")}
    book_runs = [{"label": "Crank-Nicolson, dt 0.05 ms", "dt_ms": 0.05, "duration_ms": 10.0},
                 {"label": "backward Euler, dt 20 ms, constant input", "dt_ms": 20.0, "duration_ms": 400.0,
                  "params": [{"node": p, "name": "theta", "value": 1.0} for p in ("tree_a", "tree_b")] +
                            [{"node": p, "name": "inj1_kind", "value": 0.0} for p in ("tree_a", "tree_b")] +
                            [{"node": p, "name": "inj1_amp", "value": 100.0} for p in ("tree_a", "tree_b")]},
                 {"label": "forward Euler, dt 0.05 ms (diverges)", "dt_ms": 0.05, "duration_ms": 20.0,
                  "params": [{"node": p, "name": "theta", "value": 0.0} for p in ("tree_a", "tree_b")]}]
    write_example("book_ch06_hines_numbering", "Hines numbering: same tree, same answer",
        "The Hines solver handles any numbering of a branched tree in linear time; two numberings of one tree give identical voltages.", 3,
        ["compartments", "numerics"],
        "Tree A is the branched dendrite of book Fig 6.13 with its root at compartment 1. Tree B is the same tree with the segments listed in a different order, so the Hines elimination starts from compartment 81. Both receive the same alpha current in the same physical place. Their voltages agree to the last digit the probes show. Run 1 uses backward Euler at a huge step and stays bounded; run 2, forward Euler, diverges.",
        ["Write the 6 x 6 matrix of book Fig 6.16 for the tree of Fig 6.11 and eliminate it row by row as in Table 6.3.",
         "Why does every row of a Hines matrix have at most one entry right of the diagonal? Think of each compartment's single parent.",
         "Check diagonal dominance (eq. 6.65) for a row of A and of D at dt = 0.05 ms. Which matrix loses it?"],
        pops, {}, instr, 0.05, 10.0,
        {"items": ["6.10", "6.11", "6.8"], "figures": ["6.11", "6.12", "6.13", "6.16", "6.17", "6.18"], "tables": ["6.3"],
         "pages": [225, 226, 227, 233, 234, 235, 236, 237], "runs": book_runs}, ck, {"tree_a": (0, 0), "tree_b": (0, 0)})

def ex_neuron():
    nd, na = 40, 100
    n = 1 + 2 * nd + na
    soma, tipA, tipB, ax0, axE = 0, nd, 2 * nd, 2 * nd + 1, n - 1
    pops = {"neuron": pop("Neuron: soma, two passive dendrites, HH axon", n, merge(HH, {"nseg": 4.0, "input_comp": float(soma), "spike_comp": float(axE)},
                seg(1, ncomp=1, len_um=20.0, radius_um=10.0),
                seg(2, parent=1, attach=0, ncomp=nd, len_um=1000.0, radius_um=1.0, gna_scale=0, gk_scale=0),
                seg(3, parent=1, attach=0, ncomp=nd, len_um=1000.0, radius_um=1.0, gna_scale=0, gk_scale=0),
                seg(4, parent=1, attach=1, ncomp=na, len_um=4000.0, radius_um=1.0)), comp="bionet.cable_hh"),
            "electrode": {"component": "bionet.single_spike", "label": "Electrode source", "params": {"t_spike": 10000000.0}, "size": 1}}
    proj = {"soma_step": {"conn": {"type": "all_to_all"}, "delay_ms": 0.025, "label": "Current step into the soma (1 to 3 ms)",
                          "params": {"t_on": 1.0, "t_off": 3.0}, "post": {"node": "neuron", "port": "i_syn"},
                          "pre": {"node": "electrode", "port": "spikes"}, "synapse": "book.stim_step", "weight": 2000.0}}
    # oracle-free physiology bands (the electrode timing is engine semantics); ref model for the axon speed
    ck = [{"metric": "crossing_count", "probe": P("neuron", soma), "level": 0.0, "between": [1, 1], "note": "the soma fires one action potential"},
          {"metric": "crossing_count", "probe": P("neuron", axE), "level": 0.0, "between": [1, 1], "note": "it reaches the axon terminal"},
          {"metric": "crossing_velocity", "probes": [P("neuron", ax0 + 25), P("neuron", ax0 + 75)], "level": 0.0, "distance_mm": 2.0,
           "approx": 0.47, "tol": 0.06, "note": "conducted at the speed of the book's axon (0.47 mm/ms)"},
          {"metric": "probe_max", "probe": P("neuron", tipA), "lt": -40.0, "note": "the passive dendrite tip stays far below the soma peak"},
          {"metric": "trace_diff", "probes": [P("neuron", tipA), P("neuron", tipB)], "le": 0.001, "note": "the two identical dendrites respond identically"},
          {"metric": "spike_count", "pop": "neuron", "between": [1, 1], "note": "one output spike, reported by the terminal (spike_comp)"},
          {"metric": "spike_count", "pop": "neuron", "run": 1, "between": [0, 0], "note": "a weaker step stays below threshold"},
          {"metric": "crossing_count", "probe": P("neuron", soma), "level": 0.0, "run": 1, "between": [0, 0], "note": "no spike at the soma either"}]
    instr = {"probe_neuron_v": probe_instr("neuron", range(n), "V of every compartment"),
             "probe_neuron_key": probe_instr("neuron", [soma, tipA, ax0 + 50, axE], "Soma, dendrite tip, mid-axon, terminal"),
             "raster_neuron": raster("neuron", "Output spike (axon terminal)")}
    book_runs = [{"label": "2 nA for 2 ms", "dt_ms": 0.025, "duration_ms": 15.0},
                 {"label": "0.1 nA for 2 ms (subthreshold)", "dt_ms": 0.025, "duration_ms": 15.0,
                  "params": [{"node": "soma_step", "name": "weight", "value": 100.0}]}]
    write_example("book_ch06_neuron", "Assembling a neuron: soma, dendrites and axon",
        "A current step into the soma of a small model neuron fires an action potential that runs down the axon to the terminal.", 2,
        ["compartments", "biophysics", "stimulus"],
        "Book section 6.10 in one population. It has a soma (a 20 um cylinder with the area of a 20 um sphere), two passive 1 mm dendrites and a 4 mm Hodgkin-Huxley axon. A book.stim_step electrode feeds the soma only (input_comp). The axon terminal reports the output spike (spike_comp). With 2 nA for 2 ms the soma fires and the spike reaches the terminal about 9 ms later. Run 1, with 0.1 nA, stays subthreshold.",
        ["Find the threshold current of the soma by changing the projection weight in steps of 200 pA.",
         "Give the dendrites channels (seg2_gna_scale and seg2_gk_scale to 1). Does the spike now invade them?",
         "Make the soma larger (radius 20 um). The same current depolarises it less: why?"],
        pops, proj, instr, 0.025, 15.0,
        {"items": ["6.12"], "pages": [237], "runs": book_runs}, ck, {"neuron": (1, 1), "electrode": (0, 0)})

ALL = {
    "book_ch05_electrotonic_spread": ex_electrotonic_spread,
    "book_ch05_two_sources": ex_two_sources,
    "book_ch05_segment_injection": ex_segment_injection,
    "book_ch05_heat_forward_euler": ex_heat_fe,
    "book_ch05_backward_euler": ex_backward_euler,
    "book_ch05_crank_nicolson": ex_crank_nicolson,
    "book_ch05_accuracy_order": ex_accuracy_order,
    "book_ch05_boundary_conditions": ex_boundary_conditions,
    "book_ch05_constant_input": ex_constant_input,
    "book_ch05_alpha_input": ex_alpha_input,
    "book_ch05_colliding_aps": ex_colliding_aps,
    "book_ch06_compartment_size": ex_compartment_size,
    "book_ch06_unequal_compartments": ex_unequal_compartments,
    "book_ch06_myelinated_axon": ex_myelinated,
    "book_ch06_branched_passive": ex_branched,
    "book_ch06_hines_numbering": ex_hines,
    "book_ch06_neuron": ex_neuron,
}

if __name__ == "__main__":
    ROOT = sys.argv[1]
    for s in (sys.argv[2:] or ALL):
        ALL[s]()
