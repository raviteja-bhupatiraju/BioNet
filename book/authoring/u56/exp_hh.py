network = net([pop("patch_a", "bionet.hh", i_e=700.0), pop("patch_b", "bionet.hh", i_e=1000.0), pop("patch_c", "bionet.hh", i_e=200.0)], dt=0.025)
record = {"duration_ms": 100.0, "probes": [probe("patch_a"), probe("patch_b"), probe("patch_c")]}
obs = []
for p in ["patch_a", "patch_b"]:
    for k in range(10):
        obs.append(xq("trace_max", p, 10*k, 10*k+10))
    for i in range(8):
        obs.append(xq("spike_time", p, 0, 100, index=i))
obs += [xq("trace_min", "patch_c", 20, 100), xq("trace_last", "patch_c", 20, 100), xq("trace_max", "patch_c", 0, 20)]
spec = dict(network=network, record=record, observe=[q("v_max","patch_a",0,100)], components=["bionet.hh"], engine="julia", kw={"extra_observe": obs})
