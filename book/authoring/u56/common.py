"""Helpers that build tutorial lesson.json / meta.json for units 5-6 (lane L-tutorial-u56).

Pins: every condition built with pin=True becomes a meta.json pin; its value comes from
pins_measured.json (filled by harvest.py from a checker run), 0.0 until measured.
"""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = "/mnt/c/code/BioNet-tut-u56"
MEASURED_PATH = os.path.join(HERE, "pins_measured.json")
MEASURED = json.load(open(MEASURED_PATH)) if os.path.exists(MEASURED_PATH) else {}

BOOK_REF = "Maida AS (2025 draft) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience."


def fmt(x):
    """Rust `{}` formatting of an f64 for the simple numbers used here."""
    x = float(x)
    if x == int(x) and abs(x) < 1e15:
        return str(int(x))
    r = repr(x)
    if "e" in r:
        raise ValueError(f"avoid exponent formatting in descriptions: {x}")
    return r


# ------------------------------------------------------------------ network

def P(**kw):
    return [[k, float(v)] for k, v in kw.items()]


def pop(id, component, size, params):
    return {"id": id, "size": int(size), "component": component, "params": params}


PASSIVE_BASE = dict(rL=200.0, gL=0.05, e_l=0.0, v_init=0.0, cm=1.0, spike_thresh=200.0, theta=0.5)
HH_BASE = dict(active=1.0, rL=100.0, theta=0.5, spike_thresh=0.0)


def seg(k, **kw):
    return {f"seg{k}_{n}": v for n, v in kw.items()}


def inj(j, **kw):
    return {f"inj{j}_{n}": v for n, v in kw.items()}


def merge(*ds):
    out = {}
    for d in ds:
        out.update(d)
    return out


def cable(id, size, params, hh=False):
    comp = "bionet.cable_hh" if hh else "bionet.cable_passive"
    return pop(id, comp, size, [[k, float(v)] for k, v in params.items()])


# ------------------------------------------------------------------ queries and conditions

def W(a, b):
    return {"t_start_ms": float(a), "t_end_ms": float(b)}


def q(metric, p, neurons=None, window=None, t_ms=None, level=None, distance=None, state=None, index=None):
    d = {"metric": metric, "pop": p}
    if neurons is not None:
        d["neurons"] = list(neurons)
    if state is not None:
        d["state"] = state
    if window is not None:
        d["window"] = W(*window)
    if t_ms is not None:
        d["t_ms"] = float(t_ms)
    if index is not None:
        d["index"] = index
    if level is not None:
        d["level"] = float(level)
    if distance is not None:
        d["distance"] = float(distance)
    return d


def at(p, n, t):
    return q("trace_at", p, [n], t_ms=t)


def tmax(p, n, a, b):
    return q("trace_max", p, [n], window=(a, b))


def tmin(p, n, a, b):
    return q("trace_min", p, [n], window=(a, b))


def xtime(p, n, a, b, level=0.0):
    return q("crossing_time", p, [n], window=(a, b), level=level)


def xcount(p, n, a, b, level=0.0):
    return q("crossing_count", p, [n], window=(a, b), level=level)


def xvel(p, i, j, dist, a, b, level=0.0):
    return q("crossing_velocity", p, [i, j], window=(a, b), level=level, distance=dist)


SPIKE_METRICS = {"mean_rate", "spike_count", "isi_cv", "first_spike_time", "isi_mean", "spike_time", "last_spike_time", "active_fraction"}


def describe_q(d):
    who = d["pop"] if "neurons" not in d else f"{d['pop']}[{', '.join(str(n) for n in d['neurons'])}]"
    if d["metric"] in SPIKE_METRICS:
        what = f"{d['metric']} of {who}"
    else:
        what = f"{d['metric']} of {who}.{d.get('state', 'v')}"
    if "window" in d:
        return f"{what} in [{fmt(d['window']['t_start_ms'])}, {fmt(d['window']['t_end_ms'])}) ms"
    if "t_ms" in d:
        return f"{what} at {fmt(d['t_ms'])} ms"
    return what


def approx(v, tol):
    return {"op": "approx", "value": float(v), "tol": float(tol)}


def between(lo, hi):
    return {"op": "between", "lo": float(lo), "hi": float(hi)}


def ge(v):
    return {"op": "ge", "value": float(v)}


def le(v):
    return {"op": "le", "value": float(v)}


def gt(v):
    return {"op": "gt", "value": float(v)}


def lt(v):
    return {"op": "lt", "value": float(v)}


class Cond(dict):
    pin = False
    tol = None


def C(query, test, pin=False, tol=None):
    c = Cond(kind="metric", query=query, test=test)
    c.pin, c.tol = pin, tol
    c.desc = describe_q(query)
    return c


def R(num, den, test, pin=False, tol=None):
    c = Cond(kind="ratio", num=num, den=den, test=test)
    c.pin, c.tol = pin, tol
    c.desc = f"({describe_q(num)}) / ({describe_q(den)})"
    return c


def D(a, b, test, pin=False, tol=None):
    c = Cond(kind="difference", a=a, b=b, test=test)
    c.pin, c.tol = pin, tol
    c.desc = f"({describe_q(a)}) - ({describe_q(b)})"
    return c


class Obs(dict):
    pin = False
    tol = None


def O(query, pin=False, tol=None):
    o = Obs(query)
    o.pin, o.tol = pin, tol
    o.desc = describe_q(query)
    return o


# ------------------------------------------------------------------ steps

def _common(step, kw):
    for k in ("run_ms", "dt_ms", "setup", "controls", "instruments", "solution", "book", "equations", "sweep", "protocol"):
        if k in kw and kw[k] is not None:
            step[k] = kw[k]
    return step


def narr(id, title, text, **kw):
    return _common({"id": id, "title": title, "body": {"type": "narrative", "text": text}}, kw)


def pred_choice(id, title, prompt, options, correct, explanation, observe=None, **kw):
    s = {"id": id, "title": title, "body": {"type": "prediction", "prompt": prompt,
                                           "answer": {"kind": "choice", "options": options, "correct": correct},
                                           "explanation": explanation}}
    if observe:
        s["extra_observe"] = observe
    return _common(s, kw)


def pred_num(id, title, prompt, value, tol, unit, explanation, observe=None, **kw):
    s = {"id": id, "title": title, "body": {"type": "prediction", "prompt": prompt,
                                           "answer": {"kind": "numeric", "value": float(value), "tol": float(tol), "unit": unit},
                                           "explanation": explanation}}
    if observe:
        s["extra_observe"] = observe
    return _common(s, kw)


def check(id, title, conds, on_fail, explanation, **kw):
    s = {"id": id, "title": title, "body": {"type": "checkpoint", "conditions": [], "on_fail": on_fail, "explanation": explanation}}
    if conds:
        s["extra_conditions"] = conds
    return _common(s, kw)


def ctrl(changeable, visible_extra=()):
    ch = [{"pop": p, "name": n, "min": float(lo), "max": float(hi), "step": float(st)} for (p, n, lo, hi, st) in changeable]
    vis = [{"pop": p, "name": n} for (p, n, *_r) in changeable] + [{"pop": p, "name": n} for (p, n) in visible_extra]
    return {"visible": vis, "changeable": ch}


def manip(id, title, instruction, changeable, expect, conds, explanation, **kw):
    s = {"id": id, "title": title,
         "controls": ctrl(changeable),
         "body": {"type": "manipulation", "instruction": instruction,
                  "expect_params": [{"pop": p, "name": n, "value": float(v), "tol": float(t)} for (p, n, v, t) in expect],
                  "conditions": [], "explanation": explanation},
         "solution": [{"pop": p, "name": n, "value": float(v)} for (p, n, v, _t) in expect]}
    if conds:
        s["extra_conditions"] = conds
    return _common(s, kw)


def challenge(id, title, goal, changeable, conds, hints, explanation, solution, **kw):
    s = {"id": id, "title": title, "controls": ctrl(changeable),
         "body": {"type": "challenge", "goal": goal, "conditions": [], "hints": hints, "explanation": explanation},
         "solution": [{"pop": p, "name": n, "value": float(v)} for (p, n, v) in solution]}
    s["extra_conditions"] = conds
    return _common(s, kw)


def reflect(id, title, prompt, model):
    return {"id": id, "title": title, "body": {"type": "reflection", "prompt": prompt, "model_answer": model}}


def quiz(question, options, correct, why):
    return {"question": question, "options": options, "correct": correct, "why": why}


# ------------------------------------------------------------------ instruments

def i_space_time(p, title=None):
    d = {"kind": "space_time", "pop": p, "state": "v"}
    if title:
        d["title"] = title
    return d


def i_profile(p, ts, title=None):
    d = {"kind": "profile", "pop": p, "state": "v", "t_ms": [float(t) for t in ts]}
    if title:
        d["title"] = title
    return d


def i_trace(sel, title=None):
    d = {"kind": "trace", "traces": [{"pop": p, "state": "v", "neurons": list(ns)} for (p, ns) in sel]}
    if title:
        d["title"] = title
    return d


# ------------------------------------------------------------------ lesson assembly

def default_tol(v):
    return max(abs(v) * 2e-4, 1e-6)


def build(short, unit_dir, title, summary, misconception, goals, components, network, record, layout, book, steps,
          recap, quizzes, meta_steps, prerequisites, tier="needs", needs=("L-cable",), labs=(), instruments=None,
          references=(), lesson_requires=()):
    lid = f"bionet.tutorial.{short}"
    lesson = {"schema": 1, "id": lid, "title": title, "version": "0.1.0", "summary": summary,
              "misconception": misconception, "learning_goals": goals, "components": components,
              "references": [BOOK_REF + " " + r for r in references] if references else [BOOK_REF],
              "network": network, "record": record, "layout": layout, "engine": "julia", "book": book}
    if instruments:
        lesson["instruments"] = instruments
    lesson["steps"] = steps
    lesson["recap"] = recap
    lesson["quiz"] = quizzes
    # pins
    pins = []
    for s in steps:
        items = list(s.get("extra_conditions", [])) + list(s.get("extra_observe", []))
        for c in items:
            if getattr(c, "pin", False):
                key = f"{short}|{s['id']}|{c.desc}"
                val = MEASURED.get(key)
                if val is None:
                    pins.append({"step": s["id"], "condition": c.desc, "value": 0.0, "tol": 0.0})
                else:
                    pins.append({"step": s["id"], "condition": c.desc, "value": val,
                                 "tol": c.tol if c.tol is not None else default_tol(val)})
    meta = {"schema": 1, "lesson": lid, "tier": tier, "needs": list(needs), "prerequisites": prerequisites,
            "requires": list(lesson_requires), "labs": list(labs), "steps": meta_steps, "pins": pins}
    step_ids = [s["id"] for s in steps]
    for k in meta_steps:
        assert k in step_ids, (short, k)
    d = os.path.join(REPO, "tutorial", unit_dir, short)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "lesson.json"), "w") as f:
        json.dump(lesson, f, indent=1, ensure_ascii=False)
        f.write("\n")
    with open(os.path.join(d, "meta.json"), "w") as f:
        json.dump(meta, f, indent=1, ensure_ascii=False)
        f.write("\n")
    return d


def widget(lesson_dir, w):
    d = os.path.join(lesson_dir, "widgets")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, w["id"] + ".json"), "w") as f:
        json.dump(w, f, indent=1, ensure_ascii=False)
        f.write("\n")


def ms(plan=None, anchor=None, requires=None, widgets=None, figures=None, note=None):
    d = {}
    if plan:
        d["plan"] = plan
    if anchor:
        d["reader_anchor"] = anchor
    if requires:
        d["requires"] = requires
    if widgets:
        d["widgets"] = widgets
    if figures:
        d["figures"] = figures
    if note:
        d["note"] = note
    return d
