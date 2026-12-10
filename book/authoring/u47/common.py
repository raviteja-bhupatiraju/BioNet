"""Shared builders for the L-tutorial-u47 lesson generator (scratch tool, not in the repo).

Output per lesson directory (docs/plans/l-tutorial-core.md §1): lesson.json, meta.json, reader.md,
widgets/*.json, assets/*.svg.
"""
import json, os, re

REPO = "/mnt/c/code/BioNet-tut-u47"
TUT = os.path.join(REPO, "tutorial")
HERE = os.path.dirname(os.path.abspath(__file__))


def W(a, b):
    return {"t_start_ms": float(a), "t_end_ms": float(b)}


# ---- tests
def approx(v, tol): return {"op": "approx", "value": float(v), "tol": float(tol)}
def between(lo, hi): return {"op": "between", "lo": float(lo), "hi": float(hi)}
def lt(v): return {"op": "lt", "value": float(v)}
def le(v): return {"op": "le", "value": float(v)}
def gt(v): return {"op": "gt", "value": float(v)}
def ge(v): return {"op": "ge", "value": float(v)}
UNDEF = {"op": "undefined"}


# ---- base metric queries (frozen MetricQuery)
def q(metric, pop, a, b, state=None, neurons=None):
    d = {"metric": metric, "pop": pop, "window": W(a, b)}
    if neurons is not None:
        d["neurons"] = neurons
    if state is not None:
        d["state"] = state
    return d


def c(query, test):
    return {"query": query, "test": test}


# ---- extended queries / conditions (XQuery, XCondition)
def xq(metric, pop, window=None, state=None, t_ms=None, level=None, index=None, neurons=None):
    d = {"metric": metric, "pop": pop}
    if neurons is not None:
        d["neurons"] = neurons
    if state is not None:
        d["state"] = state
    if window is not None:
        d["window"] = W(*window)
    if t_ms is not None:
        d["t_ms"] = float(t_ms)
    if level is not None:
        d["level"] = float(level)
    if index is not None:
        d["index"] = index
    return d


def xm(query, test): return {"kind": "metric", "query": query, "test": test}
def xdiff(a, b, test): return {"kind": "difference", "a": a, "b": b, "test": test}
def xratio(a, b, test): return {"kind": "ratio", "num": a, "den": b, "test": test}


# ---- answers
def choice(options, correct): return {"kind": "choice", "options": options, "correct": correct}
def numeric(v, tol, unit): return {"kind": "numeric", "value": float(v), "tol": float(tol), "unit": unit}


# ---- steps
def step(id, title, body, **kw):
    s = {"id": id, "title": title}
    for k in ("controls", "setup", "run_ms", "dt_ms"):
        if k in kw:
            s[k] = kw.pop(k)
    s["body"] = body
    s.update(kw)
    return s


def narrative(id, title, text, **kw):
    return step(id, title, {"type": "narrative", "text": text}, **kw)


def prediction(id, title, prompt, answer, explanation, observe=None, **kw):
    b = {"type": "prediction", "prompt": prompt, "answer": answer}
    if observe:
        b["observe"] = observe
    b["explanation"] = explanation
    return step(id, title, b, **kw)


def checkpoint(id, title, conditions, on_fail, explanation, **kw):
    return step(id, title, {"type": "checkpoint", "conditions": conditions, "on_fail": on_fail, "explanation": explanation}, **kw)


def manipulation(id, title, instruction, expect, explanation, conditions=None, **kw):
    kw.setdefault("solution", [{"pop": e["pop"], "name": e["name"], "value": e["value"]} for e in expect])
    return step(id, title, {"type": "manipulation", "instruction": instruction, "expect_params": expect,
                            "conditions": conditions or [], "explanation": explanation}, **kw)


def challenge(id, title, goal, conditions, explanation, hints=None, **kw):
    return step(id, title, {"type": "challenge", "goal": goal, "conditions": conditions, "hints": hints or [],
                            "explanation": explanation}, **kw)


def reflection(id, title, prompt, model, **kw):
    return step(id, title, {"type": "reflection", "prompt": prompt, "model_answer": model}, **kw)


def ctl(visible=None, changeable=None):
    d = {}
    if visible:
        d["visible"] = [{"pop": p, "name": n} for p, n in visible]
    if changeable:
        d["changeable"] = [{"pop": p, "name": n, "min": float(a), "max": float(b), "step": float(s)} for p, n, a, b, s in changeable]
    return d


def ps(pop, name, value): return {"pop": pop, "name": name, "value": float(value)}
def pe(pop, name, value, tol): return {"pop": pop, "name": name, "value": float(value), "tol": float(tol)}


def pop(id, component, params, size=1):
    return {"id": id, "size": size, "component": component, "params": [[k, float(v)] for k, v in params]}


def probe(pop, state, neurons=(0,)):
    return {"pop": pop, "state": state, "neurons": list(neurons)}


def quiz(question, options, correct, why):
    return {"question": question, "options": options, "correct": correct, "why": why}


def misc(statement, why_plausible, correct_view, how_attacked):
    return {"statement": statement, "why_plausible": why_plausible, "correct_view": correct_view, "how_attacked": how_attacked}


MAIDA = "Maida AS (2025 draft) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience."


# ---- writing lint, mirroring bionet-tutorial-check text.rs / reader.rs
def words(s):
    return s.split()


def _split(text, join_lines):
    if join_lines:
        text = " ".join(text.split("\n"))
    out = []
    for para in text.split("\n"):
        cur = []
        for w in para.split():
            cur.append(w)
            if w.endswith((".", "!", "?", ":")) and not w.endswith("..."):
                out.append(cur); cur = []
        if cur:
            out.append(cur)
    return out


def sent_lens(text, join_lines=False):
    return [len(x) for x in _split(text, join_lines)]


def long_sents(text, join_lines=False):
    return [" ".join(x) for x in _split(text, join_lines) if len(x) > 30]


def learner_texts(lesson):
    t = [lesson["summary"]]
    for s in lesson["steps"]:
        b = s["body"]
        for k in ("text", "prompt", "explanation", "instruction", "goal", "on_fail", "model_answer"):
            if k in b:
                t.append(b[k])
        t += b.get("hints", [])
        if b.get("answer", {}).get("kind") == "choice":
            t += b["answer"]["options"]
    t += lesson.get("recap", [])
    for qq in lesson.get("quiz", []):
        t += [qq["question"], qq["why"]] + qq["options"]
    return t


def reader_prose(reader):
    paras, cur, block = [], [], None
    for line in reader.split("\n"):
        t = line.strip()
        if t.startswith(":::"):
            if cur: paras.append((" ".join(cur), block)); cur = []
            block = None if t == ":::" else t[3:].split()[0]
            continue
        if not t or t.startswith("#") or t.startswith("$$") or t.startswith("{{"):
            if cur: paras.append((" ".join(cur), block)); cur = []
            continue
        if block in ("code", "quote", "further", "book"):
            continue
        is_item = t.startswith("- ") or t.startswith("* ") or re.match(r"^\d+\. ", t)
        if is_item and cur:
            paras.append((" ".join(cur), block)); cur = []
        t = re.sub(r"\$[^$]*\$", "x", t).replace("*", "").replace("`", "")
        cur.append(t.lstrip("-* "))
    if cur: paras.append((" ".join(cur), block))
    return paras


def lint(lesson, reader):
    lens, long = [], []
    for t in learner_texts(lesson):
        lens += sent_lens(t); long += long_sents(t)
    big = []
    for p, blk in reader_prose(reader):
        lens += sent_lens(p, True); long += long_sents(p, True)
        if len(p.split()) > 120 and blk != "original":
            big.append(p[:80])
    return sum(lens) / max(1, len(lens)), long, big


def quote_lint(reader):
    qs = re.findall(r":::quote page=(\d+) words=(\d+)\n(.*?)\n:::", reader, re.S)
    bad = [(p, w, len(words(b)), b) for p, w, b in qs if len(words(b)) > 25 or len(words(b)) != int(w)]
    if len(qs) > 2:
        bad.append(("count", len(qs)))
    if any(l.startswith("|") for l in reader.split("\n")):
        bad.append(("table", "markdown tables are not prose-safe"))
    return bad


def fix_quote_counts(reader):
    def rep(m):
        return f":::quote page={m.group(1)} words={len(words(m.group(2)))}\n{m.group(2)}\n:::"
    return re.sub(r":::quote page=(\d+)(?: words=\d+)?\n(.*?)\n:::", rep, reader, flags=re.S)


# ---- shared tutorial data (read-only)
MANIFEST = json.load(open(os.path.join(TUT, "tutorial.json")))
COVERAGE = json.load(open(os.path.join(TUT, "coverage.json")))
PINS_FILE = os.path.join(HERE, "measured_pins.json")
MEASURED = json.load(open(PINS_FILE)) if os.path.exists(PINS_FILE) else {}


def manifest_entry(slug):
    for u in MANIFEST["units"]:
        for l in u["lessons"]:
            if l["id"] == slug:
                return l
    raise KeyError(slug)


def coverage_figures(slug):
    out = {}
    for r in COVERAGE["figures"]:
        for t in r.get("targets", []):
            if t["lesson"] == slug:
                for st in t.get("steps", []):
                    out.setdefault(st, []).append(r["figure"])
    return out


def write_lesson(unit_dir, slug, lesson, meta, reader, widgets=None, svgs=None):
    reader = fix_quote_counts(reader)
    for d_ in meta.pop("_deferred", []):
        ids = [s["id"] for s in lesson["steps"]]
        lesson["steps"].insert(ids.index(d_["after"]) + 1, d_["step"])
    d = os.path.join(TUT, unit_dir, slug)
    os.makedirs(d, exist_ok=True)
    if os.path.exists(os.path.join(d, "extras.json")):
        os.remove(os.path.join(d, "extras.json"))
    figs = coverage_figures(slug)
    for sid, sm in meta["steps"].items():
        f = sorted({x for lab in sm.get("plan", []) for x in figs.get(lab, [])}, key=lambda z: [int(p) for p in re.findall(r"\d+", z)])
        if f:
            sm["figures"] = f
    ids = [s["id"] for s in lesson["steps"]]
    meta["steps"] = {k: meta["steps"][k] for k in ids if k in meta["steps"] and meta["steps"][k]}
    meta["pins"] = MEASURED.get(slug, [])
    with open(os.path.join(d, "lesson.json"), "w") as f:
        json.dump(lesson, f, indent=2, ensure_ascii=False); f.write("\n")
    with open(os.path.join(d, "meta.json"), "w") as f:
        json.dump(meta, f, indent=2, ensure_ascii=False); f.write("\n")
    with open(os.path.join(d, "reader.md"), "w") as f:
        f.write(reader.strip() + "\n")
    for sub in ("widgets", "assets"):
        p = os.path.join(d, sub)
        if os.path.isdir(p):
            for fn in os.listdir(p):
                os.remove(os.path.join(p, fn))
            os.rmdir(p)
    if widgets:
        wd = os.path.join(d, "widgets")
        os.makedirs(wd, exist_ok=True)
        for name, spec in widgets.items():
            spec = {"schema": 1, "kind": spec["kind"], "id": name, **{k: v for k, v in spec.items() if k != "kind"}}
            with open(os.path.join(wd, name + ".json"), "w") as f:
                json.dump(spec, f, indent=2, ensure_ascii=False); f.write("\n")
    if svgs:
        os.makedirs(os.path.join(d, "assets"), exist_ok=True)
        for name, text in svgs.items():
            with open(os.path.join(d, "assets", name + ".svg"), "w") as f:
                f.write(text.strip() + "\n")
    mean, long, big = lint(lesson, reader)
    qb = quote_lint(reader)
    kinds = [s["body"]["type"] for s in lesson["steps"]]
    shape = kinds[0] == "narrative" and kinds[-1] == "reflection"
    status = "ok" if mean <= 12.5 and not long and not qb and not big and shape else "LINT"
    print(f"{slug}: steps {len(lesson['steps'])}, mean words {mean:.2f}, pins {len(meta['pins'])}, {status}")
    for s_ in long: print(f"   long: {s_}")
    for b in qb: print(f"   quote: {b}")
    for b in big: print(f"   >120 words: {b}")
    if not shape: print(f"   shape: {kinds[0]} ... {kinds[-1]}")


def lesson(slug, title, summary, misconception, goals, components, refs, network, record, steps, recap, quizq,
           book, instruments=None):
    d = {"schema": 1, "id": "bionet.tutorial." + slug, "engine": "julia", "version": "0.1.0", "title": title,
         "summary": summary, "misconception": misconception, "learning_goals": goals, "components": components,
         "references": refs, "network": network, "record": record, "steps": steps, "recap": recap, "quiz": quizq,
         "book": book}
    if instruments:
        d["instruments"] = instruments
    return d


def extras(slug, tier, prereq, sections, pages, steps=None, deferred=None, note=None, figures=None, equations=None,
           tables=None, labs=None, plan=None):
    """Build meta.json (schema/meta.schema.json). tier/needs come from the manifest (must match)."""
    from plans import PLANS
    e = manifest_entry(slug)
    plan = plan or PLANS.get(slug, {})
    st = {}
    for sid, sm in (steps or {}).items():
        m = {}
        if plan.get(sid):
            m["plan"] = plan[sid]
        if "reader_anchor" in sm:
            m["reader_anchor"] = sm["reader_anchor"]
        if "widget" in sm:
            m["widgets"] = [sm["widget"]]
        if sm.get("keep_requires"):
            m["requires"] = sm["keep_requires"]
        notes = [sm[k] for k in ("note", "widget_task", "readout") if k in sm]
        if "example" in sm:
            notes.append("example: " + sm["example"])
        if notes:
            m["note"] = "; ".join(notes)
        st[sid] = m
    for d_ in deferred or []:
        sid = d_["step"]["id"]
        mm = st.setdefault(sid, {})
        if plan.get(sid):
            mm["plan"] = plan[sid]
    for sid, labs_ in plan.items():
        if labs_ and sid not in st:
            st[sid] = {"plan": labs_}
    m = {"schema": 1, "lesson": "bionet.tutorial." + slug, "tier": e["tier"], "needs": e.get("needs", []),
         "prerequisites": prereq, "requires": [], "labs": labs or [], "steps": st}
    m["_deferred"] = deferred or []
    return m
