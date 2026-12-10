import sys, json
from lib import *
import sys; sys.path.insert(0, ".")
# usage: explore.py name  -> writes tutorial/zz_explore/<name>/lesson.json from a python spec in exp_<name>.py
name = sys.argv[1]
ns = {}
exec(open(f"exp_{name}.py").read(), globals(), ns)
spec = ns["spec"]
obs = spec["observe"]
steps = [predict_num("p", "p", "p", 0, 1e9, "x", "e", observe=obs, setup=spec.get("setup", []), **spec.get("kw", {})),
         checkpoint("c", "c", [cond(obs[0], ge(-1e18))], "f", "e", setup=spec.get("setup", [])),
         reflection("r", "r", "p", "m")]
L = lesson("zz_" + name, "x", "x", ["a", "b", "c", "d"], ["g"], spec["components"], ["r"], spec["network"], spec["record"], steps, [], [],
           engine=spec.get("engine"))
write("zz_explore", name, L)
