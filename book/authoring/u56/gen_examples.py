import json, sys, copy
sys.path.insert(0,'.')
from lib import *
HH="book.hh_book"; VC="book.hh_vclamp"; NE="book.nernst"
DT=0.02
def hh(label, **kw): return pop(label, HH, kw, stem="hh_book")
def silent(label="Silent trigger"): return pop(label,"bionet.single_spike",{"t_spike":10000000.0},stem="single_spike")
def elec(pre,post,syn,w,**params):
    return {"label":f"Electrode: {syn.split('.')[-1]} to {post}","pre":{"node":pre,"port":"spikes"},"post":{"node":post,"port":"i_syn"},
            "synapse":syn,"conn":{"type":"one_to_one"},"weight":float(w),"delay_ms":DT,"params":{k:float(v) for k,v in params.items()}}
def vprobe(t,s="v",n=None): return (f"probe_{t}_{s}", probe(t,s,label=n or f"Probe: {t} {s}"))
def rast(t,l): return (f"raster_{t}", raster(t,l))
def instr(*items): return {k:v for k,v in items}
TAGS=[]
OUT={}

# ---------- 1 nernst
pops={"na":pop("Sodium (squid axon)",NE,{"temp":293.0,"z":1.0,"c_out":440.0,"c_in":50.0},stem="nernst"),
      "k":pop("Potassium (squid axon)",NE,{"temp":293.0,"z":1.0,"c_out":20.0,"c_in":400.0},stem="nernst")}
d=doc("Nernst potentials of the squid axon",
      "Two ions with different concentration ratios give two batteries: sodium near +55 mV and potassium near -76 mV.",
      0.5,10.0,pops,instruments=instr(vprobe("na","e_ion","Probe: Sodium E"),vprobe("k","e_ion","Probe: Potassium E")))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":1,"tags":TAGS+["biophysics","ion_channels"],
   "what_to_watch":"Each population is one ion. The probe shows its reversal potential, the voltage at which diffusion and the electric force cancel. Sodium is more crowded outside, so its battery is positive. Potassium is more crowded inside, so its battery is negative.",
   "try_this":["Change c_out of the sodium population from 440 to 220 and see how much the sodium battery drops: about 17 mV for every halving.",
               "Raise the temperature from 293 to 310 kelvin (body temperature) and see that both batteries grow a little.",
               "Set z to -1 on a copy of the sodium population and see that the sign of the battery flips."],
   "expected":{"duration_ms":10.0,"engines":"julia","pops":[{"pop":"k","count_min":0,"count_max":0},{"pop":"na","count_min":0,"count_max":0}]},
   "book":{"items":["4.2"],"figures":["Table 4.1"],"pages":[123,124],"engine":"julia"},
   "book_runs":[{"dt_ms":0.5}],
   "book_checks":[{"metric":"probe_at","probe":"na.e_ion","t_ms":5.0,"approx":55.2,"tol":0.1},
                  {"metric":"probe_at","probe":"k.e_ion","t_ms":5.0,"approx":-75.9,"tol":0.1}]}
OUT["nernst"]=(d,m)

# ---------- 2 current_steps (Fig 4.3)
amps=[50,100,150,200,250,300]
pops={"cell":hh("Squid axon patch"),"electrode":silent("Electrode source")}
projs={}
for i,a in enumerate(amps,1):
    t_on=10.0+40.0*(i-1)
    projs[f"step_{i}"]=elec("electrode","cell","book.stim_step",a,t_on=t_on,t_off=t_on+20.0)
    projs[f"step_{i}"]["label"]=f"Step {i}: {a} pA for 20 ms"
d=doc("Increasing current steps: the threshold",
      "Six current steps of growing size charge the membrane like a capacitor until the fifth one reaches threshold.",
      DT,250.0,pops,projs,instr(vprobe("cell","v"),vprobe("cell","i_inj","Probe: injected current"),rast("cell","Raster: Squid axon patch")))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":1,"tags":TAGS+["biophysics","single_neuron"],
   "what_to_watch":"The lower graph shows the injected current in six steps, each 50 pA larger than the last. The first four only move the voltage up and back like a charging capacitor. The fifth step, 250 pA, is above threshold and triggers a full action potential. The sixth does the same.",
   "try_this":["Change the weight of step 5 to 200 pA and see that the spike disappears: the threshold is between 200 and 250 pA.",
               "Stretch step 4 (200 pA) to 100 ms by changing its t_off. It never fires: below the rheobase, more time does not help.",
               "Compare the two spikes. Both reach about the same height even though the second current is larger: spikes are all or none."],
   "expected":{"duration_ms":250.0,"engines":"julia","pops":[{"pop":"cell","count_min":2,"count_max":2},{"pop":"electrode","count_min":0,"count_max":0}]},
   "book":{"items":["4.3"],"figures":["4.3"],"pages":[124,125,126],"engine":"julia"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"spike_count","pop":"cell","window_ms":[0,250],"between":[2,2]},
                  {"metric":"spike_count","pop":"cell","window_ms":[0,170],"between":[0,0]},
                  {"metric":"first_spike_ms","pop":"cell","neuron":0,"approx":176.02,"tol":0.15}]}
OUT["current_steps"]=(d,m)

# ---------- 3 ap_conductances (Fig 4.4)
pops={"cell":hh("Squid axon patch"),"electrode":silent("Electrode source")}
projs={"pulse":elec("electrode","cell","book.stim_step",10000.0,t_on=0.5,t_off=0.6)}
projs["pulse"]["label"]="Pulse: 10 nA for 0.1 ms at 0.5 ms"
d=doc("One action potential and its conductances",
      "A 0.1 ms pulse of 10 nA starts one action potential; sodium conductance opens first, potassium follows.",
      DT,10.0,pops,projs,instr(vprobe("cell","v"),vprobe("cell","g_na_t","Probe: sodium conductance"),vprobe("cell","g_k_t","Probe: potassium conductance"),
          vprobe("cell","m"),vprobe("cell","h"),vprobe("cell","n"),rast("cell","Raster: Squid axon patch")))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":2,"tags":TAGS+["biophysics","single_neuron"],
   "what_to_watch":"A very short, strong pulse (100 uA/cm2, which is 10 nA on this patch) pushes the voltage past threshold at 0.5 ms. The voltage rises to about +39 mV and falls below rest. Sodium conductance peaks first and is gone within about a millisecond. Potassium conductance peaks later and lasts longer, which causes the dip below rest.",
   "try_this":["Probe the gates m, h and n and put them in order: which gate moves first, and which one is slowest to recover?",
               "Lower the pulse to 5000 pA and see that the neuron does not fire. Find the smallest pulse that still fires, between 6000 and 8000 pA.",
               "Set g_k of the cell to 0 and look at what happens to the end of the spike."],
   "expected":{"duration_ms":10.0,"engines":"julia","pops":[{"pop":"cell","count_min":1,"count_max":1},{"pop":"electrode","count_min":0,"count_max":0}]},
   "book":{"items":["4.4","4.9"],"figures":["4.4"],"pages":[127,140],"engine":"julia"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"spike_count","pop":"cell","window_ms":[0,10],"between":[1,1]},
                  {"metric":"probe_max","probe":"cell.v","window_ms":[0,10],"between":[38.0,41.0]},
                  {"metric":"probe_max","probe":"cell.g_na_t","window_ms":[0,10],"between":[3000.0,3400.0]},
                  {"metric":"probe_max","probe":"cell.g_k_t","window_ms":[0,10],"between":[1150.0,1350.0]}]}
OUT["ap_conductances"]=(d,m)

# ---------- 4 rheobase (Fig 4.10)
levels=[("i_2_2","2.2",220.0),("i_2_3","2.3",230.0),("i_6_2","6.2",620.0),("i_6_3","6.3",630.0),("i_18_9","18.9",1890.0)]
pops={k:hh(f"{u} uA/cm2 ({int(a)} pA)",i_e=a) for k,u,a in levels}
ins=[]
for k,u,a in levels: ins+= [vprobe(k,"v",f"Probe: {u} uA/cm2 voltage"), rast(k,f"Raster: {u} uA/cm2")]
d=doc("Rheobase and the lowest sustained firing rate",
      "At 2.3 uA/cm2 the squid axon fires one spike; from 6.3 uA/cm2 it fires steadily, never slower than about 52 Hz.",
      DT,100.0,pops,instruments=instr(*ins))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":2,"tags":TAGS+["biophysics","single_neuron","f_i_curve"],
   "what_to_watch":"Five neurons receive constant currents of 2.2, 2.3, 6.2, 6.3 and 18.9 uA/cm2 (220 to 1890 pA). 2.2 gives nothing. 2.3 is the rheobase and gives one spike. 6.2 gives three spikes and then stops. 6.3 is the smallest current that fires steadily: six spikes in 100 ms.",
   "try_this":["Run the 2.3 neuron for 100 ms and see that one spike is all it ever gives. Then run the 6.3 neuron and measure the time between spikes.",
               "Compare 6.3 and 18.9 uA/cm2. The current is three times larger. By how much does the firing rate increase?",
               "Find the current between 2.3 and 6.3 uA/cm2 that gives exactly two spikes in 100 ms."],
   "expected":{"duration_ms":100.0,"engines":"julia","pops":[{"pop":"i_18_9","count_min":8,"count_max":10},{"pop":"i_2_2","count_min":0,"count_max":0},{"pop":"i_2_3","count_min":1,"count_max":1},{"pop":"i_6_2","count_min":3,"count_max":3},{"pop":"i_6_3","count_min":6,"count_max":6}]},
   "book":{"items":["4.11","4.10"],"figures":["4.10","4.11"],"pages":[140,141,142],"engine":"julia","overlay":"book/reference/out/fig4_11.csv"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"spike_count","pop":"i_2_2","window_ms":[0,100],"between":[0,0]},
                  {"metric":"spike_count","pop":"i_2_3","window_ms":[0,100],"between":[1,1]},
                  {"metric":"first_spike_ms","pop":"i_2_3","neuron":0,"approx":7.24,"tol":0.1},
                  {"metric":"spike_count","pop":"i_6_2","window_ms":[0,100],"between":[3,3]},
                  {"metric":"spike_times","pop":"i_6_3","neuron":0,"window_ms":[0,100],"expect":[2.56,21.14,40.06,59.12,78.2,97.3],"tol_ms":0.05},
                  {"metric":"rate_hz","pop":"i_6_3","window_ms":[20,100],"between":[48.0,56.0]},
                  {"metric":"spike_count","pop":"i_18_9","window_ms":[0,100],"between":[8,10]},
                  {"metric":"reference_trace","probe":"i_2_3.v","csv":"book/reference/out/fig4_11.csv","max_abs":0.0001}]}
OUT["rheobase"]=(d,m)

# ---------- 5 typeII_fI
cur=[("i_2",2.0),("i_4",4.0),("i_6",6.0),("i_6_3",6.3),("i_8",8.0),("i_10",10.0),("i_15",15.0),("i_20",20.0),("i_30",30.0),("i_50",50.0)]
TC={"i_2":0,"i_4":1,"i_6":2,"i_6_3":27,"i_8":32,"i_10":35,"i_15":40,"i_20":44,"i_30":50,"i_50":59}
pops={k:hh(f"{u:g} uA/cm2",i_e=round(u*100,6)) for k,u in cur}
ins=[rast(k,f"Raster: {u:g} uA/cm2") for k,u in cur]+[vprobe("i_6_3","v","Probe: 6.3 uA/cm2 voltage"),vprobe("i_50","v","Probe: 50 uA/cm2 voltage")]
d=doc("Type II excitability: the firing-rate curve",
      "Ten constant currents show that Hodgkin-Huxley neurons start firing at about 52 Hz and cannot fire more slowly.",
      DT,500.0,pops,instruments=instr(*ins))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":2,"tags":TAGS+["biophysics","f_i_curve","single_neuron"],
   "what_to_watch":"Each neuron gets a different constant current, from 2 to 50 uA/cm2. Below 6.3 uA/cm2 the neuron fires only a few spikes at the start and then falls silent. At 6.3 it jumps straight to about 52 Hz. At 50 it fires near 117 Hz. There is no slow firing in between.",
   "try_this":["Read the firing rate of each neuron in the last 300 ms and plot rate against current. Where does the curve start?",
               "Compare with the integrate-and-fire neuron of chapter 2, whose rate starts at zero and rises smoothly with the current.",
               "Add a neuron with 80 uA/cm2 (8000 pA). It fires only one spike: the voltage stays high and the sodium channels stay inactivated."],
   "expected":{"duration_ms":500.0,"engines":"julia","pops":[{"pop":k,"count_min":max(TC[k]-1,0),"count_max":TC[k]+(1 if TC[k] else 0)} for k,_ in sorted(cur)]},
   "book":{"items":["4.12","4.11"],"figures":["4.10"],"pages":[141],"engine":"julia"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"spike_count","pop":"i_2","window_ms":[0,500],"between":[0,0]},
                  {"metric":"spike_count","pop":"i_6","window_ms":[200,500],"between":[0,0]},
                  {"metric":"rate_hz","pop":"i_6_3","window_ms":[200,500],"between":[45.0,56.0]},
                  {"metric":"rate_hz","pop":"i_10","window_ms":[200,500],"between":[62.0,74.0]},
                  {"metric":"rate_hz","pop":"i_50","window_ms":[200,500],"between":[110.0,125.0]}]}
OUT["typeII_fI"]=(d,m)

# ---------- 6 refractory_pairs
cases=[("p_abs_4","Gap 4 ms, 100 uA/cm2 second pulse",4.0,10000.0),
       ("p_rel_8_weak","Gap 8 ms, 50 uA/cm2 second pulse",8.0,5000.0),
       ("p_rel_8_strong","Gap 8 ms, 100 uA/cm2 second pulse",8.0,10000.0),
       ("p_rel_12_same","Gap 12 ms, 10 uA/cm2 second pulse",12.0,1000.0),
       ("p_rel_20_same","Gap 20 ms, 10 uA/cm2 second pulse",20.0,1000.0)]
RP={"p_abs_4":1,"p_rel_8_weak":1,"p_rel_8_strong":2,"p_rel_12_same":1,"p_rel_20_same":2,"trigger":0}
pops={k:hh(l) for k,l,_,_ in cases}; pops["trigger"]=silent("Electrode source")
projs={}
for k,l,g,a in cases:
    projs[f"{k}_first"]=elec("trigger",k,"book.stim_step",1000.0,t_on=5.0,t_off=6.0); projs[f"{k}_first"]["label"]=f"First pulse for {k}"
    projs[f"{k}_second"]=elec("trigger",k,"book.stim_step",a,t_on=5.0+g,t_off=6.0+g); projs[f"{k}_second"]["label"]=f"Second pulse for {k}"
ins=[]
for k,l,_,_ in cases: ins+=[vprobe(k,"v",f"Probe: {l}"),rast(k,f"Raster: {l}")]
d=doc("Refractory periods: two pulses in a row",
      "A second pulse right after a spike fails, even if it is very strong; later it works if it is big, and even later a normal pulse works.",
      DT,60.0,pops,projs,instr(*ins))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":2,"tags":TAGS+["biophysics","refractoriness","single_neuron"],
   "what_to_watch":"Every neuron gets a 1 ms pulse of 10 uA/cm2 at 5 ms, which makes it fire. Then a second pulse starts after a gap, measured from the start of the first. At a gap of 4 ms even a 100 uA/cm2 pulse fails: this is the absolute refractory period. At 8 ms only a very strong pulse works: this is the relative period.",
   "try_this":["Change the second pulse of the 4 ms neuron to 10000 pA (its largest value). It cannot fire. Then shift its pulse to 6 ms after the first.",
               "Find the smallest second pulse that works at a gap of 12 ms. It should be near 18 uA/cm2, which is 1800 pA.",
               "Look at the voltage of the neuron with the 4 ms gap. What is the sodium inactivation gate h doing while the second pulse fails?"],
   "expected":{"duration_ms":60.0,"engines":"julia","pops":[{"pop":k,"count_min":c,"count_max":c} for k,c in sorted(RP.items())]},
   "book":{"items":["4.13"],"figures":[],"pages":[124,127],"engine":"julia"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"spike_count","pop":k,"window_ms":[0,60],"between":[c,c]} for k,c in sorted(RP.items()) if k!="trigger"]+[{"metric":"first_spike_ms","pop":"p_abs_4","neuron":0,"approx":7.28,"tol":0.15}]}
OUT["refractory_pairs"]=(d,m)

# ---------- 7 temperature
pops={"cold":hh("6.3 C (phi = 1)",phi=1.0),"warm":hh("18.5 C (phi = 3.82)",phi=3.82),"electrode":silent("Electrode source")}
projs={"pulse_cold":elec("electrode","cold","book.stim_step",10000.0,t_on=0.5,t_off=0.6),
       "pulse_warm":elec("electrode","warm","book.stim_step",10000.0,t_on=0.5,t_off=0.6)}
projs["pulse_cold"]["label"]="Pulse for the cold axon"; projs["pulse_warm"]["label"]="Pulse for the warm axon"
d=doc("Temperature: a warm spike is a narrow spike",
      "The same pulse gives a spike about 2.3 ms wide at 6.3 C and about 0.65 ms wide at 18.5 C.",
      DT,10.0,pops,projs,instr(vprobe("cold","v","Probe: 6.3 C voltage"),vprobe("warm","v","Probe: 18.5 C voltage"),
        vprobe("cold","g_na_t","Probe: 6.3 C sodium conductance"),vprobe("warm","g_na_t","Probe: 18.5 C sodium conductance")))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":2,"tags":TAGS+["biophysics","single_neuron"],
   "what_to_watch":"Both neurons get the same 10 nA pulse. The warm one has all gate rates multiplied by 3.82 (phi). Its spike is about three times narrower and slightly smaller, because the potassium channels open before sodium reaches its maximum.",
   "try_this":["Measure the width of each spike where the voltage crosses -40 mV. You should find about 2.3 ms and 0.65 ms.",
               "Set phi of the warm neuron to 1.9 and see that the width falls between the two spikes.",
               "Probe the sodium conductance of both neurons. Which one is larger at its peak, and why?"],
   "expected":{"duration_ms":10.0,"engines":"julia","pops":[{"pop":"cold","count_min":1,"count_max":1},{"pop":"electrode","count_min":0,"count_max":0},{"pop":"warm","count_min":1,"count_max":1}]},
   "book":{"items":["4.6","4.4"],"figures":["4.4"],"pages":[127,132],"engine":"julia"},
   "book_runs":[{"dt_ms":0.02}],
   "book_checks":[{"metric":"probe_max","probe":"cold.v","window_ms":[0,10],"between":[38.0,41.0]},
                  {"metric":"probe_max","probe":"warm.v","window_ms":[0,10],"between":[26.0,30.0]},
                  {"metric":"crossing_time","probe":"cold.v","level":-40.0,"approx":1.82,"tol":0.1},
                  {"metric":"crossing_time","probe":"warm.v","level":-40.0,"approx":1.13,"tol":0.1},
                  {"metric":"probe_at","probe":"cold.v","t_ms":2.5,"approx":36.0,"tol":3.0},
                  {"metric":"probe_at","probe":"warm.v","t_ms":2.5,"approx":-75.4,"tol":1.5}]}
OUT["temperature"]=(d,m)

# ---------- 8 vclamp_gating
vps=[("vp_m20",-20.0),("vp_0",0.0),("vp_20",20.0),("vp_40",40.0),("vp_60",60.0)]
pops={k:pop(f"V' = {int(v)} mV",VC,{"v_cmd":-65.0+v},stem="hh_vclamp") for k,v in vps}
ins=[]
for k,v in vps:
    for s in ("m_inf","h_inf","n_inf","tau_m","tau_h","tau_n"): ins.append(vprobe(k,s,f"Probe: V' = {int(v)} mV {s}"))
for s in ("m","h","n"): ins.append(vprobe("vp_40",s,f"Probe: V' = 40 mV {s}"))
d=doc("Voltage clamp: gating curves",
      "Holding the voltage at five levels shows how fast and how far the sodium and potassium gates move.",
      0.05,50.0,pops,instruments=instr(*ins))
m={"schema":1,"title":d["meta"]["title"],"one_line":d["meta"]["description"],"difficulty":3,"tags":TAGS+["biophysics","single_neuron"],
   "what_to_watch":"A voltage clamp holds the membrane at a fixed voltage, so the gates move alone. Five populations are clamped at V' = -20, 0, 20, 40 and 60 mV above rest. Read the steady states and time constants: the m gates are fast, the h and n gates are slower. At 40 mV the gates m, h, n are also shown moving.",
   "try_this":["Compare the values at V' = 40 mV with Fig 4.6: m is near 0.8, h near 0.01 and n near 0.8.",
               "Change v_cmd of one population to -65 mV (V' = 0). The gates should not move at all. Why?",
               "Find the voltage at which the time constant of the n gates is largest, and compare with Fig 4.6(b)."],
   "expected":{"duration_ms":50.0,"engines":"julia","pops":[{"pop":k,"count_min":0,"count_max":0} for k in sorted(k for k,_ in vps)]},
   "book":{"items":["4.7"],"figures":["4.6"],"pages":[134,135,136],"engine":"julia"},
   "book_runs":[{"dt_ms":0.05}],
   "book_checks":[{"metric":"probe_at","probe":f"{k}.{st}","t_ms":50.0,"approx":x,"tol":t}
                  for k,vals in {"vp_0":{"m_inf":0.0529,"h_inf":0.5961,"n_inf":0.3177},
                                 "vp_40":{"m_inf":0.8167,"h_inf":0.0128,"n_inf":0.8064,"tau_m":0.423,"tau_h":1.350,"tau_n":2.554}}.items()
                  for st,x in vals.items() for t in [0.01 if st.startswith("tau") else 0.001]]}
OUT["vclamp_gating"]=(d,m)

for _slug,(_d,_m) in OUT.items():
    _m["book"]["runs"]=[dict(label="book step",**r) for r in _m.pop("book_runs")]
if __name__=="__main__":
    only=sys.argv[1:] 
    for slug,(d,m) in OUT.items():
        if only and slug not in only: continue
        write("book_ch04_"+slug,d,m)
        print("wrote",slug)
