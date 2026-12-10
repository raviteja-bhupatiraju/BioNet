import json
W=lambda a,b:{"t_start_ms":a,"t_end_ms":b}
def q(m,pop,a,b,state=None,neurons=None):
    d={"metric":m,"pop":pop,"window":W(a,b)}
    if state: d["state"]=state
    if neurons is not None: d["neurons"]=neurons
    return d
ctrl_i=lambda lo,hi:{"visible":[{"pop":"axon","name":"i_e"}],"changeable":[{"pop":"axon","name":"i_e","min":lo,"max":hi,"step":10.0}]}
L={
 "schema":1,"id":"bionet.lesson.12_book_ch4_hh","version":"0.1.0",
 "title":"The squid axon: why firing starts at 52 Hz, never lower",
 "summary":"Build the Hodgkin-Huxley neuron from its batteries (Nernst potentials) and its gates. Then inject constant current and find the rheobase, the smallest current that fires once, and the lowest current that fires steadily. You will find that steady firing cannot start slowly.",
 "misconception":{
  "statement":"If you lower the input current towards threshold, a neuron fires slower and slower, down to a very low rate.",
  "why_plausible":"Many everyday systems and the integrate-and-fire neuron of chapter 2 behave this way: the time to reach threshold grows smoothly as the input shrinks, so the rate goes smoothly towards zero.",
  "correct_view":"The Hodgkin-Huxley axon is a type II neuron. Below 2.3 uA/cm2 it is silent, up to 6.2 uA/cm2 it gives only a few spikes at the start and then stops, and at 6.3 uA/cm2 it jumps to steady firing at about 52 Hz (the book rounds to 60 Hz). Honest caveat: this is the squid axon at 6.3 degrees C; many other neurons are type I and can fire slowly.",
  "how_attacked":"predict_rheobase and rheobase_check show that 230 pA gives exactly one spike. predict_steady and steady_check show that 630 pA gives six spikes in 100 ms at once. The challenge two_spikes asks for exactly two spikes in 100 ms, which only a transient at about 600 pA gives."},
 "learning_goals":[
  "Compute a reversal potential from ion concentrations with the Nernst equation and find about +55 mV for sodium and -76 mV for potassium.",
  "Describe the parallel-conductance circuit: a capacitor, a sodium branch, a potassium branch and a leak.",
  "Convert between specific units and the patch used here: 1 uA/cm2 equals 100 pA on a 100 pF patch.",
  "Find the rheobase of the squid axon (2.3 uA/cm2, one spike) and the lowest current for steady firing (6.3 uA/cm2, about 52 Hz).",
  "Explain why a type II neuron cannot fire at a low rate."],
 "components":["book.hh_book","book.nernst"],
 "references":[
  "Maida AS (2025 draft) Brain Simulation: Essential Modeling Techniques for Computational Neuroscience. Chapter 4, pp. 119-143.",
  "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544.",
  "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.",
  "Johnston D, Wu SM (1995) Foundations of Cellular Neurophysiology. MIT Press, p. 17."],
 "network":{"dt_ms":0.02,"seed":1,"pops":[
   {"id":"axon","size":1,"component":"book.hh_book","params":[["i_e",0.0],["phi",1.0]]},
   {"id":"na","size":1,"component":"book.nernst","params":[["temp",293.0],["z",1.0],["c_out",440.0],["c_in",50.0]]},
   {"id":"k","size":1,"component":"book.nernst","params":[["temp",293.0],["z",1.0],["c_out",20.0],["c_in",400.0]]}],"projs":[]},
 "record":{"duration_ms":100.0,"probes":[{"pop":"axon","state":"v","neurons":[0]},{"pop":"na","state":"e_ion","neurons":[0]},{"pop":"k","state":"e_ion","neurons":[0]}]},
 "steps":[
  {"id":"intro","title":"A membrane with three batteries","body":{"type":"narrative","text":"A patch of nerve membrane is an electrical circuit. It has a capacitor (the lipid sheet) and three branches in parallel: sodium channels, potassium channels and a small leak. Each branch is a conductance in series with a battery. The battery is the reversal potential of the ion: the voltage at which diffusion pushing the ion across the membrane exactly cancels the electric force pulling it back.\n\nThe sodium and potassium conductances change with voltage and time. Each channel is built of gates that swing open and closed. Sodium has three m gates and one h gate, potassium has four n gates. This is the Hodgkin-Huxley model, for which Hodgkin and Huxley received the Nobel Prize in 1963.\n\nUnits in BioNet: mV, ms, pA, nS, pF. The book uses specific units per cm2. We model a patch of 100 pF, so 1 uA/cm2 is 100 pA and 120 mS/cm2 is 12000 nS.\n\nHonesty check: this is a model of the squid giant axon at 6.3 degrees C, not of a human neuron."}},
  {"id":"predict_nernst","title":"Predict: the sodium battery","body":{"type":"prediction","prompt":"Sodium is about nine times more concentrated outside the cell (440 mM) than inside (50 mM). At 293 K, RT/F is 25.4 mV. Use E = (RT/F) ln(c_out/c_in), with ln(8.8) = 2.17. What is E_Na in mV?","answer":{"kind":"numeric","value":55.2,"tol":1.0,"unit":"mV"},"observe":[{"metric":"v_max","pop":"na","neurons":[0],"window":W(0.0,10.0),"state":"e_ion"}],"explanation":"E_Na = 25.4 mV x 2.17 = 55 mV, positive because sodium is crowded outside. Potassium (20 mM outside, 400 mM inside) gives 25.4 x ln(0.05) = -76 mV. The book says 'about -80' in the text but its own formula gives -75.9."},
  "run_ms":10.0},
  {"id":"nernst_check","title":"Check: both batteries","run_ms":10.0,"body":{"type":"checkpoint","conditions":[
     {"query":q("v_max","na",0.0,10.0,"e_ion",[0]),"test":{"op":"approx","value":55.2,"tol":0.1}},
     {"query":q("v_max","k",0.0,10.0,"e_ion",[0]),"test":{"op":"approx","value":-76.0,"tol":0.2}}],
   "on_fail":"The two Nernst populations should read +55.2 mV (sodium) and -76.0 mV (potassium). Reload the lesson to restore the concentrations.",
   "explanation":"The two batteries are far apart: 131 mV. The resting potential of -65 mV lies between them, much closer to potassium."}},
  {"id":"predict_rheobase","title":"Predict: a current of 2.3 uA/cm2","controls":ctrl_i(100.0,700.0),"setup":[{"pop":"axon","name":"i_e","value":230.0}],
   "body":{"type":"prediction","prompt":"A constant current of 230 pA (2.3 uA/cm2) is switched on at time zero and stays on for 100 ms. How many action potentials will the axon fire?","answer":{"kind":"choice","options":["None","Exactly one","About five, regularly","It fires steadily until the end"],"correct":1},
    "observe":[{"metric":"spike_count","pop":"axon","window":W(0.0,100.0)}],
    "explanation":"Exactly one, at about 7 ms. This current is the rheobase: the smallest that can fire the axon at all. After the spike the gates recover but the current is not strong enough to fire again."}},
  {"id":"rheobase_check","title":"Check: the rheobase","controls":{"visible":[{"pop":"axon","name":"i_e"}]},"setup":[{"pop":"axon","name":"i_e","value":230.0}],
   "body":{"type":"checkpoint","conditions":[
     {"query":q("spike_count","axon",0.0,100.0),"test":{"op":"approx","value":1.0,"tol":0.0}},
     {"query":q("first_spike_time","axon",0.0,100.0),"test":{"op":"between","lo":6.5,"hi":8.0}}],
    "on_fail":"With i_e = 230 pA you should see exactly one spike at about 7 ms.","explanation":"One spike at 7.2 ms: the book's Fig 4.10(a)."}},
  {"id":"below_rheobase","title":"Try: just below the rheobase","controls":ctrl_i(100.0,700.0),"setup":[{"pop":"axon","name":"i_e","value":230.0}],
   "body":{"type":"manipulation","instruction":"Set i_e to 220 pA (2.2 uA/cm2) and press Run. Look at the voltage: it rises a little and settles.","expect_params":[{"pop":"axon","name":"i_e","value":220.0,"tol":5.0}],
    "conditions":[{"query":q("spike_count","axon",0.0,100.0),"test":{"op":"le","value":0.0}}],
    "explanation":"Ten picoamps less and nothing happens. Below the rheobase the membrane charges to a new steady voltage and stays there."},
   "solution":[{"pop":"axon","name":"i_e","value":220.0}]},
  {"id":"predict_steady","title":"Predict: the smallest steady firing","controls":ctrl_i(100.0,700.0),"setup":[{"pop":"axon","name":"i_e","value":630.0}],
   "body":{"type":"prediction","prompt":"Now 630 pA (6.3 uA/cm2), the smallest current that fires steadily. A neuron near threshold usually fires slowly. How many spikes do you expect in 100 ms?","answer":{"kind":"numeric","value":6.0,"tol":1.0,"unit":"spikes"},
    "observe":[{"metric":"spike_count","pop":"axon","window":W(0.0,100.0)},{"metric":"mean_rate","pop":"axon","window":W(0.0,100.0)}],
    "explanation":"Six spikes, about 19 ms apart: roughly 52 Hz in steady state (the book says about 60 Hz). The rate does not start near zero. This is type II excitability."}},
  {"id":"steady_check","title":"Check: steady firing from 6.3 uA/cm2","controls":{"visible":[{"pop":"axon","name":"i_e"}]},"setup":[{"pop":"axon","name":"i_e","value":630.0}],
   "body":{"type":"checkpoint","conditions":[
     {"query":q("spike_count","axon",0.0,100.0),"test":{"op":"approx","value":6.0,"tol":0.0}},
     {"query":q("mean_rate","axon",0.0,100.0),"test":{"op":"between","lo":50.0,"hi":70.0}}],
    "on_fail":"With i_e = 630 pA the axon should fire 6 spikes in 100 ms.","explanation":"Six spikes at once. Now try to find a current that gives a slow rhythm."}},
  {"id":"two_spikes","title":"Challenge: exactly two spikes","controls":ctrl_i(200.0,700.0),"setup":[{"pop":"axon","name":"i_e","value":630.0}],
   "body":{"type":"challenge","goal":"Find a current between 230 and 630 pA that gives exactly two spikes in 100 ms. Change i_e in steps of 10 pA and run each time.",
    "conditions":[{"query":q("spike_count","axon",0.0,100.0),"test":{"op":"approx","value":2.0,"tol":0.0}}],
    "hints":["The answer lies close to 6 uA/cm2, just below the current for steady firing.","Try 600 pA."],
    "explanation":"Around 600 pA the axon fires two spikes and then stops: a transient, not a rhythm. In 100 ms you never see a steady slow rate, which is the difference between type II and type I neurons."},
   "solution":[{"pop":"axon","name":"i_e","value":600.0}]},
  {"id":"wrap_up","title":"Reflect: why can it not fire slowly?","body":{"type":"reflection","prompt":"In an integrate-and-fire neuron the rate rises smoothly from zero. In the squid axon it starts at 52 Hz. Using the gates, why might the axon be unable to fire slowly?","model_answer":"After a spike, the sodium inactivation gates h and the potassium gates n recover over several milliseconds. When the current is only just enough to fire, it does so as soon as the recovery lets it, so the rhythm is set by the recovery time of the gates and not by how long the voltage takes to climb. That recovery time sets the minimum rate."}}],
 "recap":["Reversal potentials come from the Nernst equation: +55 mV for sodium, -76 mV for potassium.","1 uA/cm2 equals 100 pA on the 100 pF patch.","Rheobase is 2.3 uA/cm2 (230 pA) and gives one spike.","Steady firing starts at 6.3 uA/cm2 with about 52 Hz: the squid axon is type II."],
 "quiz":[{"question":"Which current makes the squid axon fire steadily at the lowest rate?","options":["230 pA","450 pA","630 pA","1890 pA"],"correct":2,"why":"630 pA is the smallest current with steady firing, about 52 Hz. 230 pA gives one spike, 450 pA one spike, and 1890 pA fires faster (about 85 Hz)."},
        {"question":"Why is E_K negative while E_Na is positive?","options":["Potassium is more concentrated inside the cell, sodium outside","Potassium is heavier","Sodium channels are larger","The leak current is negative"],"correct":0,"why":"The sign of the Nernst potential follows the concentration ratio: ln(c_out/c_in) is positive for sodium and negative for potassium."}]
}
json.dump(L,open('/mnt/c/code/BioNet-book-ch4/lessons/12_book_ch4_hh/lesson.json','w'),indent=2,ensure_ascii=True)
