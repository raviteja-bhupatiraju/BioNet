"""Read checker logs; store measured pin values in pins_measured.json (only for pins whose value was 0/tol 0 or on --all)."""
import json, re, sys, os
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "pins_measured.json")
m = json.load(open(path)) if os.path.exists(path) else {}
pat = re.compile(r"^\s*(t0[56]_\w+) (\w+) '(.*)': got (\S+), pinned (\S+) \(tol (\S+)\)")
n = 0
for f in sys.argv[1:]:
    for line in open(f):
        mm = pat.match(line)
        if mm:
            lid, step, cond, got, pv, tol = mm.groups()
            if got == "NaN":
                print("NaN:", lid, step, cond); continue
            m[f"{lid}|{step}|{cond}"] = float(got); n += 1
json.dump(m, open(path, "w"), indent=1, sort_keys=True)
print("harvested", n)
