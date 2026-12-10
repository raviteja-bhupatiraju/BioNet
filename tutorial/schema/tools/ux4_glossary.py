#!/usr/bin/env python3
"""UX batch 4 (docs/plans/ux-batch-4-lessons.md, section 1.4): add the glossary terms of usability review E, section 3.

Run once from the repository root: python3 tutorial/schema/tools/ux4_glossary.py
Idempotent (terms already present are kept as they are). Keeps the file layout: json.dumps(indent=2) + newline, terms
sorted by lower-case term. Asserts unique names and short definitions of at most 25 words (glossary_valid).
"""
import json
P = "tutorial/glossary.json"
g = json.load(open(P, encoding="utf-8"))
NEW = [
 {"term": "Hopf bifurcation", "aliases": ["Hopf point"], "short": "The point where a steady rest state turns unstable and a small, steady rhythm starts.", "lessons": ["t07_08_fhn_hopf"], "see": ["bifurcation"]},
 {"term": "PSTH", "aliases": ["peri-stimulus time histogram", "population rate"], "short": "Spike counts in short time bins, averaged over neurons or trials. It shows the firing rate over time.", "see": ["firing rate"]},
 {"term": "eligibility trace", "short": "A fading memory, kept by a synapse, of recent spike pairings. A later reward signal turns it into a weight change."},
 {"term": "surrogate gradient", "short": "A smooth stand-in for the all-or-nothing slope of a spike. It is used only when a spiking network is trained by gradient descent."},
 {"term": "random seed", "aliases": ["seed"], "short": "The start number of the random-number generator. The same seed and network give exactly the same spikes."},
 {"term": "voltage trace", "aliases": ["recording", "traces"], "short": "A recorded curve of a value, such as the voltage, over time."},
 {"term": "adaptive exponential integrate-and-fire", "aliases": ["AdEx"], "short": "An integrate-and-fire neuron with an exponential spike upswing and a slow current that tires it out."},
 {"term": "quadratic integrate-and-fire", "aliases": ["QIF"], "short": "A neuron whose voltage follows a parabola, so above a soft threshold it runs away into a spike."},
 {"term": "resonate-and-fire", "short": "A neuron whose voltage rings after a kick. It fires best for inputs at its own rhythm."},
 {"term": "millivolt", "aliases": ["mV"], "short": "A thousandth of a volt. Neuron voltages are tens of millivolts.", "lessons": ["t00_01_welcome"]},
 {"term": "millisecond", "aliases": ["ms"], "short": "A thousandth of a second. A spike lasts about 1 ms.", "lessons": ["t00_01_welcome"]},
 {"term": "picoampere", "aliases": ["pA"], "short": "A trillionth of an ampere. Inputs to one model neuron are hundreds of picoamperes.", "lessons": ["t00_01_welcome"]},
 {"term": "nanoampere", "aliases": ["nA"], "short": "A thousand picoamperes, or a billionth of an ampere."},
 {"term": "nanosiemens", "aliases": ["nS"], "short": "A unit of conductance: how easily charge flows. In BioNet a conductance weight is in nS."},
 {"term": "picofarad", "aliases": ["pF"], "short": "A unit of capacitance: how much charge a membrane stores per volt. A small neuron has a few hundred pF."},
 {"term": "hertz", "aliases": ["Hz"], "short": "Events per second. A firing rate of 40 Hz is 40 spikes per second.", "lessons": ["t00_01_welcome"]},
 {"term": "full engine", "short": "BioNet's complete simulator. It runs on Julia, a scientific programming language, and has every component."},
 {"term": "built-in engine", "aliases": ["practice engine"], "short": "A small simulator built into BioNet. It runs only the simplest components, exactly like the full engine does."},
]
CHANGE_SHORT = {
 "conduction velocity": "How fast a spike travels along an axon. About 0.47 mm per ms on the course's 1 um squid-type axon.",
 "internode": "The myelin-wrapped stretch of axon between two nodes of Ranvier, about 2 mm in the course's model.",
 "trace": "Trace (of a matrix): the sum of its diagonal entries. For 2 × 2 systems it is written τ.",
 "synaptic efficacy": "How strongly one synapse affects the receiving cell. In BioNet a conductance weight is in nS.",
}
by = {t["term"]: t for t in g["terms"]}
b = by["bifurcation"]
b["aliases"] = [a for a in b.get("aliases", []) if a != "Hopf bifurcation"]
if not b["aliases"]:
    del b["aliases"]
for k, v in CHANGE_SHORT.items():
    by[k]["short"] = v
for t in NEW:
    if t["term"] not in by:
        g["terms"].append(t)
g["terms"].sort(key=lambda t: t["term"].lower())
names = {}
for t in g["terms"]:
    for n in [t["term"]] + t.get("aliases", []):
        assert n.lower() not in names, f"name {n} used twice"
        names[n.lower()] = t["term"]
    assert len(t["short"].split()) <= 25, t["term"]
open(P, "w", encoding="utf-8", newline="\n").write(json.dumps(g, indent=2, ensure_ascii=False) + "\n")
print(len(g["terms"]), "terms")
