#!/usr/bin/env python3
"""Backlog 3 content tool (docs/plans/backlog-3-lessonfeatures.md). Run from the repository root.

  whys FILE        add option_why from backlog3_option_why.json to one lesson.json or practice.json
                   (practice.json items whose options and answer equal lesson.json's get lesson.json's whys)
  note FILE        add the "note" of an existing practice.json (t01_01, t01_05, t01_07)
  practice ID      write tutorial/<unit>/<ID>/practice.json from the current lesson.json (t02_04_rc_battery,
                   t02_09_units_limits, t02_12_poisson_trains, t03_10_hebb_ltp); refuses to overwrite
  pins LOG         fill the empty "pins" of practice.json files from "practice pin <id>: {...}" lines of LOG
  backlog          write docs/usability/backlog-option-why.md
  verify BACKUP    every lesson.json / practice.json under tutorial/ equals its copy under BACKUP except for the
                   option_why fields, the practice "note" and the four new practice.json files

Every write is atomic (temp file + os.replace) and each command touches at most one file, except pins/backlog.
Exit code 0 = done (or nothing to do), 1 = refused (message on stderr).
"""
import copy
import glob
import json
import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "backlog3_option_why.json")


def die(msg):
    sys.stderr.write("backlog3: " + msg + "\n")
    sys.exit(1)


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write_atomic(path, text):
    d = os.path.dirname(os.path.abspath(path))
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".b3-", suffix=".tmp")
    with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    json.loads(read(tmp))  # never leave a broken file behind
    os.replace(tmp, path)


def dump(obj, ensure_ascii):
    return json.dumps(obj, indent=2, ensure_ascii=ensure_ascii) + "\n"


def roundtrip_mode(text):
    """ensure_ascii value with which json.dumps(indent=2) reproduces text exactly, or None."""
    obj = json.loads(text)
    for ea in (False, True):
        if dump(obj, ea) == text:
            return ea
    return None


def lesson_of(obj, path):
    return obj["lesson"] if path.endswith("practice.json") else obj


# ---------------------------------------------------------------- option_why

def item_target(lesson, e):
    """(options, correct, dict that gets option_why) of entry e in a lesson object."""
    if e["kind"] == "step":
        st = [s for s in lesson["steps"] if s["id"] == e["step"]]
        if len(st) != 1:
            die(f"{e['file']}: step {e['step']} found {len(st)} times")
        b = st[0]["body"]
        if b.get("type") != "prediction" or b["answer"].get("kind") != "choice":
            die(f"{e['file']}: step {e['step']} is not a choice prediction")
        return b["answer"]["options"], b["answer"]["correct"], b
    q = lesson.get("quiz", [])
    if e["quiz"] >= len(q):
        die(f"{e['file']}: no quiz question #{e['quiz']}")
    return q[e["quiz"]]["options"], q[e["quiz"]]["correct"], q[e["quiz"]]


def find_item(lesson, e):
    """(options, correct) of entry e in a lesson object, or None when the item is missing or not a choice."""
    if e["kind"] == "step":
        st = [s for s in lesson["steps"] if s["id"] == e["step"]]
        if len(st) != 1 or st[0]["body"].get("type") != "prediction" or st[0]["body"]["answer"].get("kind") != "choice":
            return None
        return st[0]["body"]["answer"]["options"], st[0]["body"]["answer"]["correct"]
    q = lesson.get("quiz", [])
    return (q[e["quiz"]]["options"], q[e["quiz"]]["correct"]) if e["quiz"] < len(q) else None


def entries_for(path):
    data = json.loads(read(DATA))
    mine = [e for e in data if e["file"] == path]
    if path.endswith("practice.json"):
        lp = path[: -len("practice.json")] + "lesson.json"
        base = json.loads(read(lp))
        prac = json.loads(read(path))["lesson"]
        explicit = {(e["kind"], e.get("step"), e.get("quiz")) for e in mine}
        for e in [x for x in data if x["file"] == lp]:
            key = (e["kind"], e.get("step"), e.get("quiz"))
            if key in explicit:
                continue
            a, b = find_item(base, e), find_item(prac, e)
            if a is not None and b is not None and a == b:
                mine.append(dict(e, file=path))
    return mine


def check_entry(lesson, e):
    opts, corr, tgt = item_target(lesson, e)
    if opts != e.get("option_texts", opts):
        sys.stderr.write(f"WORDING CHANGED {e['file']} {e['kind']} {e.get('step', e.get('quiz'))}: now {opts}, planned for "
                         f"{e['option_texts']}; check that every option_why still fits its option\n")
    if len(opts) != e["options"] or corr != e["correct"]:
        die(f"{e['file']} {e['kind']} {e.get('step', e.get('quiz'))}: has {len(opts)} options, correct {corr}; "
            f"the plan expects {e['options']} and {e['correct']} (option order or answer changed: stop)")
    w = e["option_why"]
    if len(w) != len(opts) or any((k == corr) != (not w[k].strip()) for k in range(len(w))):
        die(f"{e['file']}: bad option_why shape in the data file")
    return tgt


def text_insert(text, e, why):
    """Insert "option_why" after the explanation (step) or why (quiz) literal; keeps hand formatting."""
    obj = json.loads(text)
    lesson = lesson_of(obj, e["file"])
    _, _, tgt = item_target(lesson, e)
    if e["kind"] == "step":
        anchors = ['"id": ' + json.dumps(e["step"], ensure_ascii=ea) for ea in (False, True)]
        key, val = "explanation", tgt["explanation"]
    else:
        anchors = ['"question": ' + json.dumps(tgt["question"], ensure_ascii=ea) for ea in (False, True)]
        key, val = "why", tgt["why"]
    start = -1
    for a in anchors:
        if text.count(a) == 1:
            start = text.index(a)
            break
    if start < 0:
        die(f"{e['file']}: anchor for {key} not found exactly once")
    lit_pos, lit = -1, None
    for ea in (False, True):
        cand = '"' + key + '": ' + json.dumps(val, ensure_ascii=ea)
        p = text.find(cand, start)
        if p >= 0 and (lit_pos < 0 or p < lit_pos):
            lit_pos, lit = p, cand
    if lit_pos < 0:
        die(f"{e['file']}: {key} literal not found after its anchor")
    end = lit_pos + len(lit)
    line_start = text.rfind("\n", 0, lit_pos) + 1
    indent = re.match(r"[ \t]*", text[line_start:]).group(0)
    payload = '"option_why": ' + json.dumps(why, ensure_ascii=False)
    rest = text[end:]
    if re.match(r"[ \t]*\n", rest):
        new = text[:end] + ",\n" + indent + payload + rest
    else:
        new = text[:end] + ", " + payload + rest
    return new


def cmd_whys(path):
    text = read(path)
    obj = json.loads(text)
    entries = entries_for(path)
    if not entries:
        die(f"{path}: no option_why entries for this file")
    want = copy.deepcopy(obj)
    todo = []
    for e in entries:
        tgt = check_entry(lesson_of(want, path), e)
        if "option_why" in tgt:
            if tgt["option_why"] != e["option_why"]:
                die(f"{path}: {e['kind']} {e.get('step', e.get('quiz'))} already has a different option_why")
            continue
        tgt["option_why"] = e["option_why"]
        todo.append(e)
    if not todo:
        print(f"ok {path}: nothing to do")
        return
    mode = roundtrip_mode(text)
    if mode is not None:
        new = dump(want, mode)
    else:
        new = text
        for e in todo:
            new = text_insert(new, e, e["option_why"])
    if json.loads(new) != want:
        die(f"{path}: the edited file does not equal the expected object (nothing written)")
    write_atomic(path, new)
    print(f"ok {path}: {len(todo)} option_why added")


# ---------------------------------------------------------------- practice versions

NOTES = {
    "t01_01_computing_element": "What differs: the cells are simple model neurons, so each spike is a reset at the threshold, not a tall voltage peak.",
    "t01_05_columns_maps": "What differs: the 3,560-cell column is described, not run, because the built-in engine would be too slow for it.",
    "t01_07_learning_memory": "What differs: the memory made of rate-based synapses is described, not run, because the built-in engine has no such synapse.",
    "t02_04_rc_battery": "What differs: at the end a model neuron that never fires plays the RC circuit, and it starts above its target at -65 mV.",
    "t02_09_units_limits": "What differs: the bursting and chattering cells are described, not run, and the last check shows the simple cell's even rhythm instead.",
    "t02_12_poisson_trains": "What differs: the trains with a dead time or a changing rate are described, not run. The built-in engine has only the plain random source.",
    "t03_10_hebb_ltp": "What differs: the synapse weights cannot be recorded here, so the step that plots them is described, not run.",
}

ABOUT = ("Practice version of {short} for the built-in engine (bionet-ref, builtin components only). The app plays it "
         "instead of lesson.json when the full (Julia) engine is not running. Same step ids as lesson.json, so the reader "
         "anchors and meta.json apply; {what}. Pins measured on bionet-ref (app test "
         "tutorial::practice::tests::practice_variants_play_on_ref). Made from lesson.json by "
         "tutorial/schema/tools/backlog3.py (backlog 3).")


def lesson_dir(short):
    d = glob.glob(f"tutorial/u0*/{short}")
    if len(d) != 1:
        die(f"{short}: lesson folder found {len(d)} times")
    return d[0]


def steps(L):
    return {s["id"]: s for s in L["steps"]}


def to_narrative(s, title, text):
    assert s["body"]["type"] in ("checkpoint", "manipulation"), s["id"]
    sid = s["id"]
    s.clear()
    s.update({"id": sid, "title": title, "controls": {}, "body": {"type": "narrative", "text": text}})


def q(metric, pop, t0, t1, state=None):
    d = {"metric": metric, "pop": pop, "window": {"t_start_ms": t0, "t_end_ms": t1}}
    if state:
        d["state"] = state
    return d


def tr_at(pop, t, value, tol):
    return {"kind": "metric", "query": {"metric": "trace_at", "pop": pop, "t_ms": t}, "test": {"op": "approx", "value": value, "tol": tol}}


def p_t02_04(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.lif"]
    pops = {p["id"]: p for p in L["network"]["pops"]}
    assert pops["rc"]["component"] == "book.rc_circuit"
    pops["rc"]["component"] = "bionet.lif"
    pops["rc"]["params"] = [["tau_m", 3.6], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", 20.0], ["t_ref", 2.0], ["i_e", -694.4444]]
    S = steps(L)
    b = S["predict_above"]["body"]
    assert b["type"] == "prediction" and b["answer"]["kind"] == "numeric"
    b["prompt"] = ("Back to the battery idea, with the cell called rc. Its time constant is 3.6 ms. It starts at -65 mV, but a "
                   "negative input pulls it toward -75 mV. So it starts above its target. Where is it after 3.6 ms, in mV?")
    b["answer"] = {"kind": "numeric", "value": -71.32, "tol": 0.3, "unit": "mV"}
    b["explanation"] = "It falls toward -75 mV and covers 63 percent of the 10 mV gap. V = -75 + 10 x e^-1 = -71.32 mV."
    sa = S["start_above"]
    c = sa["body"]
    assert c["type"] == "checkpoint"
    sa["controls"] = {"visible": [{"pop": "rc", "name": "tau_m"}, {"pop": "rc", "name": "i_e"}]}
    c["conditions"] = [{"query": q("v_max", "rc", 0.0, 20.0, "v"), "test": {"op": "between", "lo": -65.5, "hi": -64.9}}]
    c["on_fail"] = "Starting at -65 mV and heading for -75 mV, the voltage at 3.6 ms should be -71.32 mV."
    c["explanation"] = "The voltage falls from -65 toward -75 mV. The same rule holds from any start: it covers 63 percent of the remaining gap each tau."
    sa["extra_conditions"] = [tr_at("rc", 3.6, -71.321, 0.01), tr_at("rc", 18.0, -74.933, 0.005)]
    return "the RC circuit of predict_above and start_above is a bionet.lif cell (v_th 20 mV, never fires) that starts at -65 mV and relaxes to -75 mV"


def p_t02_09(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.lif"]
    L["network"]["pops"] = [p for p in L["network"]["pops"] if p["id"] == "cell"]
    L["record"]["probes"] = [p for p in L["record"]["probes"] if p["pop"] == "cell"]
    L["layout"] = {k: v for k, v in L["layout"].items() if k == "cell"}
    S = steps(L)
    pp = S["predict_patterns"]
    b = pp["body"]
    assert b["type"] == "prediction" and b["answer"]["kind"] == "choice"
    b["observe"] = []
    b["explanation"] = "The chattering cell. Its fast groups pack in far more spikes. The full engine runs these three cells. This practice version only describes them."
    pp.pop("extra_observe", None)
    pp["instruments"] = [{"kind": "trace", "traces": [{"pop": "cell", "state": "v"}]}]
    t = S["teaser_patterns"]
    tb = t["body"]
    assert tb["type"] == "checkpoint"
    t["controls"] = {}
    t["setup"] = [{"pop": "cell", "name": "v_th", "value": -50.0}]
    t.pop("extra_conditions", None)
    t["instruments"] = [{"kind": "trace", "traces": [{"pop": "cell", "state": "v"}]}]
    tb["conditions"] = [
        {"query": q("spike_count", "cell", 0.0, 300.0), "test": {"op": "between", "lo": 6.0, "hi": 8.0}},
        {"query": q("isi_cv", "cell", 0.0, 300.0), "test": {"op": "le", "value": 0.01}},
    ]
    tb["on_fail"] = "The integrate-and-fire cell should fire about 7 evenly spaced spikes in 300 ms."
    tb["explanation"] = ("One variable and a steady push give a perfect clock: every gap between spikes is the same. Bursts and "
                         "chattering need a second, slow variable, like the Izhikevich cells of the full engine.")
    return "the three Izhikevich cells are left out; predict_patterns keeps its question without a run, and teaser_patterns runs the integrate-and-fire cell with its threshold at -50 mV"


REFR = ("Real neurons cannot fire twice within about 2 ms. So the coin rule gets one more step: after a spike, skip the coin "
        "for 2 ms. The built-in engine has no spike source with such a dead time, so this step is described here instead of "
        "run. With the full engine, 20 trains at 30 Hz show it. Their histogram is empty below 2 ms. The rate stays at 30 Hz, "
        "but the CV drops from 1 to about 0.94.")
INHOM = ("Real input rates change over time. Then the chance in each step is r(t) x dt. The built-in engine has no source "
         "with a changing rate, so this step is described here instead of run. With the full engine, the rate of 100 trains "
         "swings between 5 and 45 Hz twice a second. Spikes bunch up at the peaks, like a slow brain rhythm. On average the "
         "rate is still 25 Hz.")
WEIGHTS = ("With the full engine you can watch the 50 synaptic weights directly. Before the tetanus they all sit at 0.5 nS. "
           "During the burst they climb. Afterwards their mean is about 2.6 nS, and it stays there during the slow test input. "
           "The built-in engine cannot record weights, so this step is described here instead of run. The voltage check in the "
           "step before shows the same change from the outside.")


def p_t02_12(L):
    assert L.pop("engine") == "julia"
    L["components"] = ["bionet.poisson"]
    L["network"]["pops"] = [p for p in L["network"]["pops"] if p["id"] == "trials"]
    L["layout"] = {k: v for k, v in L["layout"].items() if k == "trials"}
    S = steps(L)
    to_narrative(S["refractory_poisson"], S["refractory_poisson"]["title"], REFR)
    to_narrative(S["inhomogeneous"], S["inhomogeneous"]["title"], INHOM)
    return "refractory_poisson (book.poisson_ref) and inhomogeneous (book.poisson_inhom) are told as narratives"


def p_t03_10(L):
    assert L.pop("engine") == "julia"
    assert L["record"].pop("proj_probes")
    S = steps(L)
    to_narrative(S["tetanus_weights"], "The weights themselves", WEIGHTS)
    return "no projection probes; tetanus_weights (it plots the weights) is told as a narrative"


PRACTICE = {"t02_04_rc_battery": p_t02_04, "t02_09_units_limits": p_t02_09, "t02_12_poisson_trains": p_t02_12, "t03_10_hebb_ltp": p_t03_10}


def cmd_practice(short):
    if short not in PRACTICE:
        die(f"{short}: not one of {sorted(PRACTICE)}")
    d = lesson_dir(short)
    out = os.path.join(d, "practice.json")
    if os.path.exists(out):
        die(f"{out} exists; delete it first to rebuild it")
    L = json.loads(read(os.path.join(d, "lesson.json")))
    ids = [s["id"] for s in L["steps"]]
    what = PRACTICE[short](L)
    if [s["id"] for s in L["steps"]] != ids:
        die(f"{short}: step ids changed")
    obj = {"about": ABOUT.format(short=short.split("_")[0], what=what), "note": NOTES[short], "lesson": L, "pins": []}
    write_atomic(out, dump(obj, False))
    print(f"ok {out}")


def cmd_note(path):
    short = os.path.basename(os.path.dirname(path))
    if short not in ("t01_01_computing_element", "t01_05_columns_maps", "t01_07_learning_memory"):
        die(f"{path}: note is only for the three existing practice files")
    text = read(path)
    obj = json.loads(text)
    if obj.get("note") == NOTES[short]:
        print(f"ok {path}: nothing to do")
        return
    if "note" in obj:
        die(f"{path}: has a different note")
    mode = roundtrip_mode(text)
    if mode is None:
        die(f"{path}: not in indent-2 form; edit it by hand: add \"note\" after \"about\"")
    new = {}
    for k, v in obj.items():
        new[k] = v
        if k == "about":
            new["note"] = NOTES[short]
    write_atomic(path, dump(new, mode))
    print(f"ok {path}: note added")


def cmd_pins(log):
    pat = re.compile(r"practice pin (t\d\d_\d\d_[a-z0-9_]+): (\{.*\})\s*$")
    got = {}
    for line in read(log).splitlines():
        m = pat.search(line)
        if m:
            got.setdefault(m.group(1), []).append(m.group(2))
    if not got:
        die(f"{log}: no 'practice pin' lines")
    for short, rows in sorted(got.items()):
        path = os.path.join(lesson_dir(short), "practice.json")
        text = read(path)
        obj = json.loads(text)
        if obj.get("pins"):
            print(f"skip {path}: has pins")
            continue
        pins, nulls = [], []
        for r in rows:
            p = json.loads(r)
            if p["value"] is None:
                nulls.append(p["condition"])
                continue
            if p not in pins:
                pins.append(p)
        if nulls:
            die(f"{short}: conditions with no measured value: {nulls}")
        obj["pins"] = pins
        write_atomic(path, dump(obj, roundtrip_mode(text) if roundtrip_mode(text) is not None else False))
        print(f"ok {path}: {len(pins)} pins")


# ---------------------------------------------------------------- backlog and verify

def choice_items(L):
    out = []
    for s in L.get("steps", []):
        b = s["body"]
        if b.get("type") == "prediction" and b["answer"].get("kind") == "choice":
            out.append((f"step `{s['id']}`", len(b["answer"]["options"]) - 1, bool(b.get("option_why"))))
    for i, qq in enumerate(L.get("quiz", [])):
        out.append((f"quiz #{i}", len(qq["options"]) - 1, bool(qq.get("option_why"))))
    return out


GROUPS = [
    ("Course lessons, units 3 to 7", "tutorial/u0[3-7]*/*/lesson.json"),
    ("Practice versions (practice.json)", "tutorial/u0*/*/practice.json"),
    ("Extra labs (lessons/)", "lessons/*/lesson.json"),
    ("Game bosses", "game/bosses/*/lesson.json"),
    ("Game labs", "game/labs/*/lesson.json"),
]

RULE = """## The rule (the same as for units 0 to 2)

- Every choice prediction step and every quick-check (quiz) question gets `option_why`: one entry per option, in
  option order. The entry of the right option is `""`. Every wrong option gets one or two sentences that name the
  misconception that leads a student to pick it.
- At most 30 words per sentence and at most 12.5 words per sentence on average in each entry.
- An entry never contains the right option's text or any of its numbers, never starts with Right, Correct, Yes or
  Exactly, and never refers to the book, a figure or a page.
- Never change option order, answers, step ids or grading values. Numeric predictions have no options and get no
  `option_why`.
- Practice versions copy the entries of lesson.json when the question is the same; a changed question gets its own.
- Checked by `bionet-tutorial-check` `option_why_rules` (course lessons) and `bionet-lessons-check`
  `lab_option_why_rules` (extra labs); the shape is checked when a lesson loads (L015 quiz, L347 prediction).
"""


def cmd_backlog():
    lines = ["# Backlog: per-option \"why\" feedback (generated file)", "",
             "Generated by `python3 tutorial/schema/tools/backlog3.py backlog` from the lesson files. Do not edit it by hand;",
             "run the script again after adding `option_why` entries.", "", RULE, "## Counts", "",
             "| Group | Files | Questions left | Wrong options left |", "|---|---|---|---|"]
    detail = []
    tq = tw = 0
    for name, pat in GROUPS:
        files = sorted(glob.glob(pat))
        nq = nw = 0
        sec = []
        for f in files:
            obj = json.loads(read(f))
            L = obj["lesson"] if f.endswith("practice.json") else obj
            for place, wrong, done in choice_items(L):
                if not done:
                    nq += 1
                    nw += wrong
                    sec.append(f"- `{f}` {place} ({wrong} wrong option{'s' if wrong != 1 else ''})")
        lines.append(f"| {name} | {len(files)} | {nq} | {nw} |")
        tq += nq
        tw += nw
        detail += ["", f"### {name}", ""] + (sec or ["- none"])
    lines.append(f"| **Total** | | **{tq}** | **{tw}** |")
    lines += ["", "## Questions left"] + detail + [""]
    os.makedirs("docs/usability", exist_ok=True)
    write_atomic_md("docs/usability/backlog-option-why.md", "\n".join(lines))
    print(f"ok docs/usability/backlog-option-why.md: {tq} questions, {tw} wrong options left")


def write_atomic_md(path, text):
    d = os.path.dirname(os.path.abspath(path))
    fd, tmp = tempfile.mkstemp(dir=d, prefix=".b3-", suffix=".tmp")
    with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    os.replace(tmp, path)


def strip_whys(o):
    if isinstance(o, dict):
        return {k: strip_whys(v) for k, v in o.items() if k != "option_why"}
    if isinstance(o, list):
        return [strip_whys(v) for v in o]
    return o


def cmd_verify(backup):
    bad = 0
    new_practice = {f"{lesson_dir(s)}/practice.json" for s in PRACTICE}
    for f in sorted(glob.glob("tutorial/u0*/*/lesson.json") + glob.glob("tutorial/u0*/*/practice.json")):
        b = os.path.join(backup, f)
        if f in new_practice:
            continue
        if not os.path.exists(b):
            print(f"NEW? {f}")
            bad += 1
            continue
        a, o = json.loads(read(f)), json.loads(read(b))
        if f.endswith("practice.json"):
            a.pop("note", None)
            a.pop("pins", None)
            o.pop("pins", None)
        if strip_whys(a) != strip_whys(o):
            print(f"CHANGED beyond option_why: {f}")
            bad += 1
    data = json.loads(read(DATA))
    for e in data:
        L = lesson_of(json.loads(read(e["file"])), e["file"])
        _, _, tgt = item_target(L, e)
        if tgt.get("option_why") != e["option_why"]:
            print(f"MISSING option_why: {e['file']} {e['kind']} {e.get('step', e.get('quiz'))}")
            bad += 1
    for f in sorted(glob.glob("tutorial/u0[012]*/*/lesson.json")):
        for place, wrong, done in choice_items(json.loads(read(f))):
            if not done:
                print(f"NO option_why: {f} {place}")
                bad += 1
    print("verify:", "ok" if bad == 0 else f"{bad} problems")
    sys.exit(1 if bad else 0)


def main():
    a = sys.argv[1:]
    if not a:
        die(__doc__)
    cmd = a[0]
    if cmd == "whys" and len(a) == 2:
        cmd_whys(a[1])
    elif cmd == "note" and len(a) == 2:
        cmd_note(a[1])
    elif cmd == "practice" and len(a) == 2:
        cmd_practice(a[1])
    elif cmd == "pins" and len(a) == 2:
        cmd_pins(a[1])
    elif cmd == "backlog" and len(a) == 1:
        cmd_backlog()
    elif cmd == "verify" and len(a) == 2:
        cmd_verify(a[1])
    else:
        die(__doc__)


if __name__ == "__main__":
    main()
