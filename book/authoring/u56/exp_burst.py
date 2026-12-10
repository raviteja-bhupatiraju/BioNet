from u02 import IB, stim
pops=[pop("trigger", "bionet.single_spike", t_spike=1e7)]; projs=[]; obs=[]
for c in [-75, -65, -56, -50]:
    for d in [50, 130, 250]:
        pid=f"p_{-c}_{d}"
        P=dict(IB); P["c"]=c; P["d"]=d
        pops.append(pop(pid, "book.izhikevich2007", **P)); projs.append(stim("s_"+pid, pid, 550.0, 30.0))
        obs += [xq("spike_count", pid, 0, 300)] + [xq("spike_time", pid, 0, 300, index=i) for i in range(4)] + [xq("isi_mean", pid, 100, 300)]
network=net(pops, projs)
record={"duration_ms":300.0,"probes":[]}
spec=dict(network=network, record=record, observe=[q("spike_count","trigger",0,300)], components=["bionet.single_spike","book.izhikevich2007","book.stim_step"], engine="julia", kw={"extra_observe":obs})
