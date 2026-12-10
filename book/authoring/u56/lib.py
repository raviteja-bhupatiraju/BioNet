"""Tiny builders for bionet-lesson schema-1 JSON (with L-lessonfmt extensions)."""
import json, os

REPO = "/mnt/c/code/BioNet-tut-u12"
TUT = os.path.join(REPO, "tutorial")
BOOK = "Maida AS (2025) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience. Draft of May 3, 2025, University of Louisiana at Lafayette"

LIF_DEFAULTS = dict(tau_m=20.0, c_m=250.0, v_rest=-65.0, v_reset=-70.0, v_th=-50.0, t_ref=2.0, i_e=0.0)


def w(a, b):
    return {"t_start_ms": float(a), "t_end_ms": float(b)}


def q(metric, pop, a, b, state=None, neurons=None):
    d = {"metric": metric, "pop": pop, "window": w(a, b)}
    if neurons is not None:
        d["neurons"] = neurons
    if state is None and metric == "v_max":
        state = "v"
    if state is not None:
        d["state"] = state
    return d


def xq(metric, pop, a=None, b=None, **kw):
    d = {"metric": metric, "pop": pop}
    if a is not None:
        d["window"] = w(a, b)
    d.update(kw)
    return d


def approx(v, tol):
    return {"op": "approx", "value": float(v), "tol": float(tol)}


def between(lo, hi):
    return {"op": "between", "lo": float(lo), "hi": float(hi)}


def le(v):
    return {"op": "le", "value": float(v)}


def lt(v):
    return {"op": "lt", "value": float(v)}


def ge(v):
    return {"op": "ge", "value": float(v)}


def gt(v):
    return {"op": "gt", "value": float(v)}


def undefined():
    return {"op": "undefined"}


def cond(query, test):
    return {"query": query, "test": test}


def xcond(query, test):
    return {"kind": "metric", "query": query, "test": test}


def xdiff(a, b, test):
    return {"kind": "difference", "a": a, "b": b, "test": test}


def xratio(n, d, test):
    return {"kind": "ratio", "num": n, "den": d, "test": test}


def pset(pop, name, value):
    return {"pop": pop, "name": name, "value": float(value)}


def pref(pop, name):
    return {"pop": pop, "name": name}


def pctl(pop, name, lo, hi, step):
    return {"pop": pop, "name": name, "min": float(lo), "max": float(hi), "step": float(step)}


def expect(pop, name, value, tol):
    return {"pop": pop, "name": name, "value": float(value), "tol": float(tol)}


def controls(visible=(), changeable=()):
    c = {}
    vis = [pref(*v) if isinstance(v, tuple) else v for v in visible]
    ch = list(changeable)
    for x in ch:
        r = pref(x["pop"], x["name"])
        if r not in vis:
            vis.append(r)
    if vis:
        c["visible"] = vis
    if ch:
        c["changeable"] = ch
    return c


def step(sid, title, body, **kw):
    s = {"id": sid, "title": title, "controls": kw.pop("controls", {})}
    if "setup" in kw:
        s["setup"] = kw.pop("setup")
    if "run_ms" in kw:
        s["run_ms"] = float(kw.pop("run_ms"))
    s["body"] = body
    for k, v in kw.items():
        if v is not None and v != [] and v != {}:
            s[k] = v
    return s


def narrative(sid, title, text, **kw):
    return step(sid, title, {"type": "narrative", "text": text}, **kw)


def predict_num(sid, title, prompt, value, tol, unit, explanation, observe=(), **kw):
    body = {"type": "prediction", "prompt": prompt,
            "answer": {"kind": "numeric", "value": float(value), "tol": float(tol), "unit": unit},
            "observe": list(observe), "explanation": explanation}
    return step(sid, title, body, **kw)


def predict_choice(sid, title, prompt, options, correct, explanation, observe=(), **kw):
    body = {"type": "prediction", "prompt": prompt,
            "answer": {"kind": "choice", "options": list(options), "correct": correct},
            "observe": list(observe), "explanation": explanation}
    return step(sid, title, body, **kw)


def manipulation(sid, title, instruction, expect_params, conditions, explanation, **kw):
    body = {"type": "manipulation", "instruction": instruction, "expect_params": list(expect_params),
            "conditions": list(conditions), "explanation": explanation}
    if expect_params and "solution" not in kw:
        kw["solution"] = [pset(e["pop"], e["name"], e["value"]) for e in expect_params]
    if kw.get("expect_proj") and "proj_solution" not in kw:
        kw["proj_solution"] = [{"proj": e["proj"], "name": e["name"], "value": e["value"]} for e in kw["expect_proj"]]
    return step(sid, title, body, **kw)


def challenge(sid, title, goal, conditions, hints, explanation, **kw):
    body = {"type": "challenge", "goal": goal, "conditions": list(conditions), "hints": list(hints),
            "explanation": explanation}
    return step(sid, title, body, **kw)


def checkpoint(sid, title, conditions, on_fail, explanation, **kw):
    body = {"type": "checkpoint", "conditions": list(conditions), "on_fail": on_fail, "explanation": explanation}
    return step(sid, title, body, **kw)


def reflection(sid, title, prompt, model_answer, **kw):
    return step(sid, title, {"type": "reflection", "prompt": prompt, "model_answer": model_answer}, **kw)


def pop(pid, comp, size=1, **params):
    return {"id": pid, "size": size, "component": comp, "params": [[k, float(v)] for k, v in params.items()]}


def lif(pid, size=1, **params):
    return pop(pid, "bionet.lif", size, **params)


def proj(pid, pre, post, syn, weight, delay, conn=None, **params):
    d = {"id": pid, "pre": pre, "post": post, "synapse": syn, "conn": conn or "AllToAll",
         "weight": float(weight), "delay_ms": float(delay), "params": [[k, float(v)] for k, v in params.items()]}
    return d


def probe(pid, state="v", neurons=(0,)):
    return {"pop": pid, "state": state, "neurons": list(neurons)}


def quiz(question, options, correct, why):
    return {"question": question, "options": list(options), "correct": correct, "why": why}


def tr(pop, state="v", neurons=None):
    d = {"pop": pop, "state": state}
    if neurons is not None:
        d["neurons"] = neurons
    return d


def inst_trace(*traces, title=None, overlays=()):
    d = {"kind": "trace", "traces": list(traces)}
    if title:
        d["title"] = title
    if overlays:
        d["overlays"] = list(overlays)
    return d


def inst_raster(*pops, title=None):
    d = {"kind": "raster", "pops": list(pops)}
    if title:
        d["title"] = title
    return d


def lesson(lid, title, summary, misc, goals, components, refs, network, record, steps, recap, quizzes,
           engine=None, book=None, instruments=None, layout=None):
    d = {"schema": 1, "id": "bionet.tutorial." + lid}
    if engine:
        d["engine"] = engine
    d.update({"title": title, "version": "0.1.0", "summary": summary,
              "misconception": dict(zip(["statement", "why_plausible", "correct_view", "how_attacked"], misc)),
              "learning_goals": goals, "components": components, "references": refs,
              "network": network, "record": record, "steps": steps, "recap": recap, "quiz": quizzes})
    if layout:
        d["layout"] = layout
    if book:
        d["book"] = book
    if instruments:
        d["instruments"] = instruments
    return d


def net(pops, projs=(), dt=0.1, seed=1):
    return {"dt_ms": float(dt), "seed": seed, "pops": list(pops), "projs": list(projs)}


def write(unit_dir, lid, obj, name="lesson.json"):
    d = os.path.join(TUT, unit_dir, lid)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, name), "w", newline="\n") as f:
        json.dump(obj, f, indent=2, ensure_ascii=False)
        f.write("\n")
