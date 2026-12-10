import re, json, sys
pins = json.load(open('measured_pins.json')); slug = step = None
for line in open(sys.argv[1]):
    m = re.match(r'^== .*/(t0\d_\d\d_[a-z0-9_]+)', line)
    if m: slug = m.group(1); pins[slug] = []; seen = set(); step = None; continue
    m = re.match(r'^  (\S+) \[\w+\] ', line)
    if m: step = m.group(1); continue
    m = re.match(r'^    ok  (.*) measured=(\S+)', line)
    if m and slug and step:
        desc, val = m.group(1), m.group(2)
        if val == '-' or desc.startswith(('set ', 'control ', 'sweep:')) or (step, desc) in seen: continue
        seen.add((step, desc)); pins[slug].append({"step": step, "condition": desc, "value": float(val)})
json.dump(pins, open('measured_pins.json', 'w'), indent=1)
print({k: len(v) for k, v in pins.items()})
