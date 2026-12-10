//! Six short concept pages shown in the Docs tab.

pub struct Concept {
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static [&'static str],
    pub related: &'static [&'static str],
}

pub const CONCEPTS: &[Concept] = &[
    Concept {
        id: "spike",
        title: "What is a spike?",
        body: &[
            "A spike is a tiny electrical pulse that a neuron sends to other neurons. It is very short: about one thousandth of a second.",
            "Spikes are all-or-none. A neuron either fires a whole spike or nothing at all. Every spike of a neuron looks the same, so a spike cannot be \"big\" or \"small\".",
            "So how does a neuron say \"I am pushed a lot\"? It fires more often. Many spikes per second means a strong push; few spikes means a weak one.",
            "In BioNet a spike shows up as a white flash on the canvas and as a dot in the raster plot.",
        ],
        related: &["bionet.lif"],
    },
    Concept {
        id: "membrane_potential",
        title: "Membrane potential (the voltage)",
        body: &[
            "Every neuron has a voltage across its skin, the membrane. At rest it is about -65 millivolts (mV): the inside is a bit negative.",
            "Input pushes the voltage up. A leak slowly pulls it back to rest, like water leaking out of a bucket with a hole.",
            "When the voltage climbs to the threshold (about -50 mV), the neuron fires a spike. Then the voltage drops back down and the climb starts again.",
            "Click one neuron on the canvas to see its voltage in the plot at the bottom right.",
        ],
        related: &["bionet.lif"],
    },
    Concept {
        id: "synapse",
        title: "Synapses: how neurons talk",
        body: &[
            "A synapse is the contact point where one neuron passes a spike on to another. In BioNet the arrows between groups are synapses.",
            "When a spike arrives, the synapse opens little channels for a short time. The weight says how many channels open.",
            "Excitatory synapses push the next neuron's voltage up. Inhibitory synapses hold it down. What decides this is e_rev, the voltage the channels pull towards: 0 mV pulls up (excitatory), -80 mV pulls down (inhibitory).",
            "A weight can never be negative. To make a link inhibitory, set its e_rev to -80 mV.",
        ],
        related: &["bionet.exp_cond", "bionet.exp_cond_stdp"],
    },
    Concept {
        id: "refractory_period",
        title: "Refractory period: a short rest",
        body: &[
            "Right after a spike, a neuron cannot fire again for a moment. This rest is called the refractory period.",
            "In BioNet it is the setting t_ref, 2 ms by default. During that time the voltage is held at the reset value.",
            "Because of this rest, a neuron can never fire more than about 1 / t_ref times per second, however hard you push it.",
        ],
        related: &["bionet.lif"],
    },
    Concept {
        id: "rate_vs_spikes",
        title: "Firing rate: counting spikes",
        body: &[
            "The firing rate is how many spikes a neuron fires per second. It is measured in hertz (Hz): 40 Hz means 40 spikes every second.",
            "A stronger push gives a higher rate, not bigger spikes.",
            "Healthy groups of neurons in the brain often fire a few to a few tens of spikes per second. Hundreds of spikes per second in a whole group usually means the network is out of control. A memory loop with nothing to hold it down can fire that fast here too. Real memory cells hold on at a calmer few tens a second, because brakes hold them down: a small brake group does the same in BioNet.",
        ],
        related: &["bionet.lif", "bionet.poisson"],
    },
    Concept {
        id: "time_step",
        title: "The time step (dt)",
        body: &[
            "A computer cannot follow time smoothly. BioNet moves time forward in tiny jumps called time steps. The size of one jump is dt, usually 0.1 ms.",
            "Smaller steps are more accurate but slower. A step should be much shorter than the fastest thing in the network, for example a tenth of the shortest time constant (the settings whose names start with tau).",
            "A spike sent along a link needs at least one time step to arrive, so a link's delay must be at least dt.",
        ],
        related: &[],
    },
];

pub fn concept(id: &str) -> Option<&'static Concept> {
    CONCEPTS.iter().find(|c| c.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn concepts_complete() {
        assert_eq!(CONCEPTS.len(), 6);
        let mut ids: Vec<&str> = CONCEPTS.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 6);
        let (lib, _) = crate::library::load_catalog();
        let builtin = Catalog::builtin();
        for c in CONCEPTS {
            assert!(!c.body.is_empty() && c.body.iter().all(|p| !p.is_empty()), "{}", c.id);
            for r in c.related {
                assert!(builtin.get(r).is_some() || lib.get(r).is_some(), "{r}");
            }
        }
        assert!(concept("spike").is_some() && concept("zzz").is_none());
    }
}
