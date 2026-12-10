#!/usr/bin/env python3
"""Book-reference rewrite for student-facing course text (UX batch 4, docs/plans/ux-batch-4-lessons.md).

Standard library only. Deterministic and idempotent: a second run changes nothing.

  python3 tutorial/schema/tools/book_refs.py --check   FILE...       dry run of the mechanical rules; exit 1 if any change
  python3 tutorial/schema/tools/book_refs.py --write   FILE...       apply the mechanical rules
  python3 tutorial/schema/tools/book_refs.py --edits   EDITS.json [FILE...]  apply the hand edits of EDITS.json (only
                                                                      those of the FILEs when FILEs are given)
  python3 tutorial/schema/tools/book_refs.py --edit-files EDITS.json  list the files EDITS.json touches
  python3 tutorial/schema/tools/book_refs.py --report  FILE...       book references that remain (tab separated)
  python3 tutorial/schema/tools/book_refs.py --backlog OUT.md FILE...  write the counted backlog file
  python3 tutorial/schema/tools/book_refs.py --verify OLD_ROOT FILE... prove ids, numbers and structure are unchanged
                                                                      against a copy of the files taken before

FILE: lesson.json, practice.json, widgets/*.json, unit.json, game JSON or reader.md. Only string values whose own key
is in TEXT_KEYS change; ids, numbers, option order, answers and pins never do. In reader.md only prose lines change
(never :::book, :::quote, :::code or :::erratum blocks, $$ math, {{...}} directives or {#anchors}). Every file is
checked before it is written: its structural fingerprint (JSON with every TEXT_KEYS string blanked; for reader.md the
anchors, equation labels, directives, glossary links, block lines and heading count) must not change, and the numbers
outside citations must stay the same and in the same order. On any failure nothing is written and the exit code is 2.
"""
import json
import os
import re
import sys

TEXT_KEYS = {
    'title', 'summary', 'learning_goals', 'statement', 'why_plausible', 'correct_view', 'how_attacked', 'recap',
    'text', 'prompt', 'explanation', 'instruction', 'goal', 'hints', 'on_fail', 'model_answer', 'options',
    'question', 'why', 'label', 'caption', 'goals', 'desc', 'tagline', 'story', 'claim', 'correction', 'explain',
    'cards', 'short',
}

FIG = r"Fig(?:ure)?s?\.?\s?(\d+\.\d+)[a-z]?(?:\s?(?:-|–|and|to)\s?(\d+\.\d+)[a-z]?)?"
EQ = r"(?:[Ee]qs?\.?|[Ee]quations?)\s?(\d+\.\d+)[a-z]?(?:\s?(?:-|–|and|to)\s?(\d+\.\d+)[a-z]?)?"
PAGE = r"pp?\.\s?\d+(?:\s?[-–]\s?\d+)?(?:,\s?\d+(?:\s?[-–]\s?\d+)?)*"
CIT_TOKEN = re.compile(
    r"\s*(?:" + "|".join([
        r"Maida(?:\s(?:AS|\(\d{4}\)|\d{4}))?",
        r"(?:the\s|The\s)?book(?:'s)?",
        r"Preface",
        r"Tables?\s\d+\.\d+",
        "(?P<fig>" + FIG + ")",
        "(?P<eq>" + EQ + ")",
        PAGE,
        r"§\s?\d+(?:\.\d+)*",
        r"(?:[Ss]ections?|[Cc]hapters?)\s\d+(?:\.\d+)*",
        r",", r"and",
    ]) + r")\s*"
)
HAS_CITE = re.compile(r"Maida|book|Preface|Table|Fig|[Ee]q|p\.|pp\.|§|[Ss]ection|[Cc]hapter")
PAREN = re.compile(r"(\s?)\(([^()]*)\)")
FIG_ONLY = re.compile(FIG)
EQ_ONLY = re.compile(EQ)
LESSON_RANGE = re.compile(r"\b([Ll])essons t(\d\d)_(\d\d) (to|and) t(\d\d)_(\d\d)\b")
LESSON_ID = re.compile(r"\b([Ll])essons? t(\d\d)_(\d\d)\b")
BARE_ID = re.compile(r"(?<![\w/.])t(\d\d)_(\d\d)\b(?!_)")
CHAPTERS = re.compile(r"\b([Cc])hapters (\d) (and|to) (\d)\b(?! of (?:the book|Maida))")
CHAPTER = re.compile(r"\b([Cc])hapter (\d)\b(?! of (?:the book|Maida))")
BOOKISH_BEFORE = re.compile(r"(?i)(?:\bbook(?:'s)?|\bmaida)\W+(?:\w+\W+){0,2}$")
OVERLAY_BOOK = re.compile(r"^book\b,?\s*")
NUM = re.compile(r"-?\d+(?:\.\d+)?")
SKIP_BLOCKS = ("book", "quote", "code", "erratum")

REPORT = [
    ("book", re.compile(r"\b[Bb]ook(?:'s)?\b")),
    ("page", re.compile(r"\bpp?\.\s?\d+")),
    ("maida", re.compile(r"\bMaida\b")),
    ("chapter", re.compile(r"\b[Cc]hapters? \d|\b[Ss]ections? \d+\.\d|§\s?\d")),
    ("table", re.compile(r"\bTables? \d+\.\d+")),
    ("fig", re.compile(FIG)),
    ("eq", re.compile(EQ)),
]


# Deliberate mentions written by the plan's rules (not counted in the backlog): the book is optional, slips for its readers.
DELIBERATE = re.compile(r"For readers of the printed book:?|If you do not have the book, skip ahead\.|You do not need the book\.?|"
                        r"by Anthony Maida|for readers who have it|readers of the (?:printed )?textbook")


class Fail(Exception):
    pass


def write_atomic(path, text):
    """Write `text` to `path` through a temporary file, so a crash never leaves a half-written file."""
    tmp = path + ".tmp-book-refs"
    with open(tmp, "w", encoding="utf-8", newline="") as fh:
        fh.write(text)
        fh.flush()
        os.fsync(fh.fileno())
    os.replace(tmp, path)


# ---------------------------------------------------------------- rules
def citation_part(part):
    """(is a pure citation, figure ids, equation ids) of one ';'-separated part of a parenthetical."""
    pos, figs, eqs = 0, [], []
    if not part.strip():
        return False, [], []
    while pos < len(part):
        m = CIT_TOKEN.match(part, pos)
        if not m or m.end() == pos:
            return False, [], []
        if m.group('fig'):
            figs += [x for x in FIG_ONLY.search(m.group('fig')).groups() if x]
        if m.group('eq'):
            eqs += [x for x in EQ_ONLY.search(m.group('eq')).groups() if x]
        pos = m.end()
    return bool(HAS_CITE.search(part)), figs, eqs


def rule_paren(s, page_figs, page_eqs):
    """R1: a parenthetical made only of citation tokens is removed; figure and equation numbers shown on the
    lesson's own reader page survive as "Fig. N.N" / "eq. N.N"."""
    def repl(m):
        lead, inner = m.group(1), m.group(2)
        keep, changed = [], False
        for p in inner.split(';'):
            pure, figs, eqs = citation_part(p)
            if not pure:
                keep.append(p.strip())
                continue
            changed = True
            kept = [f"Fig. {f}" for f in figs if f in page_figs] + [f"eq. {e}" for e in eqs if e in page_eqs]
            if kept:
                keep.append(", ".join(dict.fromkeys(kept)))
        if not changed:
            return m.group(0)
        return f"{lead}({'; '.join(keep)})" if keep else ""
    return PAREN.sub(repl, s)


def ref(u, k):
    return f"{int(u)}.{int(k)}"


def rule_lesson_ids(s):
    """R2: course lesson ids become the course map's numbers (t02_12 -> 2.12)."""
    s = LESSON_RANGE.sub(lambda m: f"{m.group(1)}essons {ref(m.group(2), m.group(3))} {m.group(4)} {ref(m.group(5), m.group(6))}", s)
    s = LESSON_ID.sub(lambda m: f"{m.group(1)}esson {ref(m.group(2), m.group(3))}", s)
    return BARE_ID.sub(lambda m: f"lesson {ref(m.group(1), m.group(2))}", s)


def rule_chapters(s):
    """R3: "Chapter N" becomes "Unit N" (unit N teaches chapter N), unless the book is named just before or after."""
    def two(m):
        if BOOKISH_BEFORE.search(s[:m.start()]):
            return m.group(0)
        return f"{'U' if m.group(1) == 'C' else 'u'}nits {m.group(2)} {m.group(3)} {m.group(4)}"

    def one(m):
        if BOOKISH_BEFORE.search(s[:m.start()]):
            return m.group(0)
        return f"{'U' if m.group(1) == 'C' else 'u'}nit {m.group(2)}"
    s = CHAPTERS.sub(two, s)
    return CHAPTER.sub(one, s)


def rule_overlay(s, key):
    """R4: figure overlay legends "book ..." become "published curve ..."."""
    if key != 'label' or not OVERLAY_BOOK.match(s):
        return s
    rest = OVERLAY_BOOK.sub("", s)
    return "published curve" + ("" if not rest else (" " + rest if rest.startswith("(") else ", " + rest))


def tidy(s):
    s = re.sub(r" +([.,;:!?])", r"\1", s)
    return re.sub(r"(?<=\S)  +", " ", s)


def transform(s, key, page_figs, page_eqs):
    out = rule_overlay(s, key)
    out = rule_chapters(out)
    out = rule_paren(out, page_figs, page_eqs)
    out = rule_lesson_ids(out)
    if out != s:
        out = "\n".join(tidy(line) for line in out.split("\n"))
    return out


def masked_numbers(s):
    """Numbers outside citation material, in order. No rewrite may change this list."""
    def paren(m):
        rest = [p for p in m.group(2).split(';') if not citation_part(p)[0]]
        return "" if not rest else "(" + ";".join(rest) + ")"
    s = PAREN.sub(paren, s)
    s = LESSON_RANGE.sub("", s)
    s = LESSON_ID.sub("", s)
    s = re.sub(r"\b[Ll]essons? \d+\.\d+(?: (?:to|and) \d+\.\d+)?", "", s)
    s = BARE_ID.sub("", s)
    s = re.sub(r"\b[CcUu](?:hapter|nit)s? \d+(?: (?:and|to) \d+)?", "", s)
    s = re.sub(FIG, "", s)
    s = re.sub(EQ, "", s)
    return NUM.findall(s)


# ---------------------------------------------------------------- JSON with string spans (layout preserved)
STRING = re.compile(r'"(?:[^"\\]|\\.)*"', re.S)
SCALAR = re.compile(r"-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?|true|false|null")


def scan_spans(src):
    """Every JSON string value with its (start, end) offsets and key path, in one iterative pass (no recursion)."""
    spans, i, n = [], 0, len(src)
    stack = []  # frames: [kind '{' or '[', path tuple, next list index, pending key]
    path = ()
    expect_key = False  # the next string in the current object is a key
    while i < n:
        c = src[i]
        if c in " \t\r\n,:":
            i += 1
            continue
        if c in "{[":
            here = path
            if stack:
                top = stack[-1]
                here = top[1] + ((top[3],) if top[0] == "{" else (top[2],))
                if top[0] == "[":
                    top[2] += 1
            stack.append([c, here, 0, None])
            expect_key = c == "{"
            i += 1
            continue
        if c in "}]":
            stack.pop()
            expect_key = bool(stack) and stack[-1][0] == "{"
            i += 1
            continue
        top = stack[-1] if stack else None
        if c == '"':
            m = STRING.match(src, i)
            if not m:
                raise Fail(f"bad JSON string at offset {i}")
            v = json.loads(m.group(0))
            if top is not None and top[0] == "{" and expect_key:
                top[3] = v
                expect_key = False
            else:
                if top is None:
                    p = ()
                elif top[0] == "{":
                    p = top[1] + (top[3],)
                    expect_key = True
                else:
                    p = top[1] + (top[2],)
                    top[2] += 1
                spans.append((i, m.end(), v, p))
                if top is not None and top[0] == "{":
                    expect_key = True
            i = m.end()
            continue
        m = SCALAR.match(src, i)
        if not m:
            raise Fail(f"bad JSON at offset {i}")
        if top is not None and top[0] == "[":
            top[2] += 1
        elif top is not None:
            expect_key = True
        i = m.end()
    return spans


def spans_of(src):
    return scan_spans(src)


def text_key(path):
    keys = [p for p in path if isinstance(p, str)]
    return keys[-1] if keys and keys[-1] in TEXT_KEYS else None


def fingerprint(obj, path=()):
    if isinstance(obj, dict):
        return {k: fingerprint(v, path + (k,)) for k, v in obj.items()}
    if isinstance(obj, list):
        return [fingerprint(v, path + (i,)) for i, v in enumerate(obj)]
    if isinstance(obj, str) and text_key(path):
        return "<TEXT>"
    return obj


def page_refs(path):
    """Figure and equation numbers shown on the lesson's own reader page."""
    d = os.path.dirname(path)
    if os.path.basename(d) == 'widgets':
        d = os.path.dirname(d)
    rd = os.path.join(d, 'reader.md')
    if not os.path.isfile(rd):
        return set(), set()
    src = open(rd, encoding='utf-8').read()
    figs = {f.rstrip('abcdefghijklmnopqrstuvwxyz') for f in re.findall(r"\{\{figure (\d+\.\d+[a-z]?)\}\}", src)}
    return figs, set(re.findall(r"\{eq=(\d+\.\d+)[a-z]?\}", src))


def splice(src, replacements):
    out, last = [], 0
    for a, b, new in sorted(replacements):
        out += [src[last:a], json.dumps(new, ensure_ascii=False)]
        last = b
    out.append(src[last:])
    return "".join(out)


def checked_json(path, src, new):
    if fingerprint(json.loads(src)) != fingerprint(json.loads(new)):
        raise Fail(f"{path}: structural fingerprint changed")
    return new


def json_file(path, src):
    figs, eqs = page_refs(path)
    reps, changes = [], []
    for a, b, v, p in spans_of(src):
        key = text_key(p)
        if not key:
            continue
        nv = transform(v, key, figs, eqs)
        if nv == v:
            continue
        if masked_numbers(v) != masked_numbers(nv):
            raise Fail(f"{path}: {'/'.join(map(str, p))}: a number outside a citation would change")
        reps.append((a, b, nv))
        changes.append(("/".join(map(str, p)), v, nv))
    return checked_json(path, src, splice(src, reps)), changes


# ---------------------------------------------------------------- reader.md
def md_fingerprint(src):
    return (re.findall(r"\{#[^}]+\}", src), re.findall(r"\{eq=[^}]+\}", src), re.findall(r"\{\{[^}]+\}\}", src),
            re.findall(r"\[\[[^\]]+\]\]", src), re.findall(r"^:::.*$", src, re.M), len(re.findall(r"^#+ ", src, re.M)))


def prose_lines(src):
    """(line number, line, is prose) for every line of a reader."""
    block, math = None, False
    for n, line in enumerate(src.split("\n"), 1):
        s = line.strip()
        if math:
            math = "$$" not in s
            yield n, line, False
        elif s.startswith(":::"):
            block = None if s == ":::" else (s[3:].split() or [None])[0]
            yield n, line, False
        elif s.startswith("$$"):
            math = s.count("$$") < 2
            yield n, line, False
        else:
            yield n, line, not (block in SKIP_BLOCKS or s.startswith("{{"))


def md_file(path, src):
    figs, eqs = page_refs(path)
    out, changes = [], []
    for n, line, prose in prose_lines(src):
        if not prose:
            out.append(line)
            continue
        anchor = re.search(r"\s*\{#[^}]+\}\s*$", line)
        body, tail = (line[:anchor.start()], line[anchor.start():]) if anchor else (line, "")
        nb = transform(body, 'text', figs, eqs)
        if nb != body:
            if masked_numbers(body) != masked_numbers(nb):
                raise Fail(f"{path}: line {n}: a number outside a citation would change")
            changes.append((f"L{n}", body, nb))
        out.append(nb + tail)
    new = "\n".join(out)
    if md_fingerprint(src) != md_fingerprint(new):
        raise Fail(f"{path}: reader fingerprint changed")
    return new, changes


# ---------------------------------------------------------------- hand edits
def resolve(obj, path):
    """Concrete path: a string element applied to a list picks the item whose "id" equals it."""
    out, cur = [], obj
    for p in path:
        if isinstance(cur, list) and isinstance(p, str):
            idx = [i for i, x in enumerate(cur) if isinstance(x, dict) and x.get("id") == p]
            if len(idx) != 1:
                raise Fail(f"no unique item with id {p!r}")
            p = idx[0]
        cur = cur[p]
        out.append(p)
    return tuple(out), cur


def edit_value(where, cur, e):
    """New text of one field, or None when the edit is already in place. Two forms: {"new": full text,
    "expect": substring the current text must contain} or {"find": substring occurring exactly once, "replace": text}."""
    if "new" in e:
        if cur == e["new"]:
            return None
        if e["expect"] not in cur:
            raise Fail(f"{where}: current text does not contain {e['expect']!r}: {cur[:160]!r}")
        return e["new"]
    n = cur.count(e["find"])
    if n == 0 and e["replace"] in cur:
        return None
    if n != 1:
        raise Fail(f"{where}: {e['find']!r} occurs {n} times (want exactly 1) in {cur[:160]!r}")
    return cur.replace(e["find"], e["replace"])


def apply_edits(edits_path, only=None):
    edits = [e for e in json.load(open(edits_path, encoding="utf-8"))["edits"] if not only or e["file"] in only]
    by_file = {}
    for e in edits:
        by_file.setdefault(e["file"], []).append(e)
    done = skipped = 0
    results = []
    for f, es in by_file.items():
        src = open(f, encoding="utf-8").read()
        if f.endswith(".md"):
            lines = src.split("\n")
            for e in es:
                key = e.get("expect", e.get("find"))
                hits = [i for i, l in enumerate(lines) if key in l]
                if not hits and ("new_line" in e and e["new_line"] in lines or "replace" in e and any(e["replace"] in l for l in lines)):
                    skipped += 1
                    continue
                if len(hits) != 1:
                    raise Fail(f"{f}: {len(hits)} lines contain {key!r} (want exactly 1)")
                i = hits[0]
                lines[i] = e["new_line"] if "new_line" in e else lines[i].replace(e["find"], e["replace"])
                done += 1
            new = "\n".join(lines)
            # hand edits may add [[glossary]] links (copyright_lint checks that they resolve); nothing else may change
            if [x for i, x in enumerate(md_fingerprint(src)) if i != 3] != [x for i, x in enumerate(md_fingerprint(new)) if i != 3]:
                raise Fail(f"{f}: reader fingerprint changed by the hand edits")
        else:
            obj = json.loads(src)
            spans = {p: (a, b) for a, b, v, p in spans_of(src)}
            reps = {}
            for e in es:
                p, cur = resolve(obj, e["path"])
                if not text_key(p):
                    raise Fail(f"{f}: {e['path']} is not a text key")
                cur = reps.get(p, cur)
                nv = edit_value(f"{f} {e['path']}", cur, e)
                if nv is None:
                    skipped += 1
                    continue
                reps[p] = nv
                done += 1
            new = checked_json(f, src, splice(src, [(spans[p][0], spans[p][1], v) for p, v in reps.items()]))
        results.append((f, src, new))
    for f, src, new in results:
        if new != src:
            write_atomic(f, new)
    print(f"edits applied: {done}, already in place: {skipped}")


# ---------------------------------------------------------------- report and backlog
def report_rows(path, src):
    figs, eqs = page_refs(path)
    if path.endswith(".md"):
        texts = [(f"L{n}", re.sub(r"\{#[^}]+\}", "", line)) for n, line, prose in prose_lines(src) if prose]
    else:
        texts = [("/".join(map(str, p)), v) for a, b, v, p in spans_of(src) if text_key(p)]
    rows = []
    for where, t in texts:
        t = DELIBERATE.sub(" ", t)
        for cat, rx in REPORT:
            for m in rx.finditer(t):
                if cat == "fig" and all(x in figs for x in FIG_ONLY.search(m.group(0)).groups() if x):
                    continue
                if cat == "eq" and all(x in eqs for x in EQ_ONLY.search(m.group(0)).groups() if x):
                    continue
                rows.append((cat, where, m.group(0), t.replace("\n", " ")))
    return rows


def backlog(out, files):
    cats = [c for c, _ in REPORT]
    total = {c: 0 for c in cats}
    body, nfiles = [], 0
    for f in files:
        rows = report_rows(f, open(f, encoding="utf-8").read())
        if not rows:
            continue
        nfiles += 1
        cnt = {c: sum(1 for r in rows if r[0] == c) for c in cats}
        for c in cats:
            total[c] += cnt[c]
        body.append(f"\n### {f}\n\n" + " | ".join(f"{c} {cnt[c]}" for c in cats) + "\n")
        for cat, where, hit, t in rows:
            body.append(f"- `{where}` {cat} `{hit}`: {t[:140]}")
    head = ["# Backlog: book references left in course text", "",
            "Generated by `python3 tutorial/schema/tools/book_refs.py --backlog` (UX batch 4). Do not edit by hand;",
            "re-run the command after a content pass. Rewrite rules: docs/plans/ux-batch-4-lessons.md, section B.", "",
            f"{sum(total.values())} references in {nfiles} files. Figure and equation numbers shown on the same reader",
            "page are not counted (they resolve to a card or a numbered equation).", "",
            "| category | count |", "|---|---|"] + [f"| {c} | {total[c]} |" for c in cats]
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(head + body) + "\n")
    print(f"{out}: {sum(total.values())} references in {nfiles} files")


def verify(old_root, files):
    """Proof for the plan: every FILE has the same structural fingerprint as its copy under OLD_ROOT."""
    bad = 0
    for f in files:
        old = open(os.path.join(old_root, f), encoding="utf-8").read()
        new = open(f, encoding="utf-8").read()
        if f.endswith(".md"):
            a, b = md_fingerprint(old), md_fingerprint(new)
            same = [x for i, x in enumerate(a) if i != 3] == [x for i, x in enumerate(b) if i != 3] and set(a[3]) <= set(b[3])
        else:
            same = fingerprint(json.loads(old)) == fingerprint(json.loads(new))
        if not same:
            bad += 1
            print(f"FINGERPRINT CHANGED: {f}")
    print(f"verified {len(files)} files, {bad} changed structurally")
    return 1 if bad else 0


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    mode, args = argv[1], argv[2:]
    try:
        if mode == "--edit-files":
            print("\n".join(sorted({e["file"] for e in json.load(open(args[0], encoding="utf-8"))["edits"]})))
            return 0
        if mode == "--edits":
            apply_edits(args[0], set(args[1:]))
            return 0
        if mode == "--verify":
            return verify(args[0], args[1:])
        if mode == "--backlog":
            backlog(args[0], args[1:])
            return 0
        if mode == "--report":
            for f in args:
                for row in report_rows(f, open(f, encoding="utf-8").read()):
                    print(f + "\t" + "\t".join(row))
            return 0
        if mode not in ("--check", "--write"):
            print(__doc__)
            return 2
        any_change, results = False, []
        for f in args:
            src = open(f, encoding="utf-8").read()
            new, changes = (md_file if f.endswith(".md") else json_file)(f, src)
            results.append((f, src, new))
            for where, a, b in changes:
                any_change = True
                print(f"{f} {where}\n  - {a}\n  + {b}")
        if mode == "--write":
            for f, src, new in results:
                if new != src:
                    write_atomic(f, new)
        return 1 if (mode == "--check" and any_change) else 0
    except Fail as e:
        print(f"book_refs: {e}; nothing was written", file=sys.stderr)
        return 2


if __name__ == "__main__":
    code = main(sys.argv)
    sys.stdout.flush()
    sys.stderr.flush()
    os._exit(code)  # skip interpreter teardown (intermittent crashes were seen with Python 3.14 on WSL)
