//! Fixtures shared with the app lane and the tests.
use crate::record::{step_at, PopSpikes, RunInput};
use crate::synth::synth_spikes;
use bionet_core::ir::{ComponentIr, Didactic, Differentiable, Kind, Solver};
use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};

/// All Vec fields empty, name = id, version "0.1.0", rung 1, solver ExpEuler, max_dt_ms 0.5,
/// differentiable None, didactic Default.
pub fn minimal_component(id: &str, kind: Kind) -> ComponentIr {
    ComponentIr {
        id: id.to_string(),
        name: id.to_string(),
        kind,
        version: "0.1.0".to_string(),
        rung: 1,
        params: Vec::new(),
        states: Vec::new(),
        ports: Vec::new(),
        odes: Vec::new(),
        solver: Solver::ExpEuler,
        max_dt_ms: 0.5,
        events: Vec::new(),
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}

/// dt_ms 1.0, two populations (exc 80, inh 20) and one FixedProb projection exc -> inh.
pub fn sample_network(seed: u64) -> NetworkSpec {
    NetworkSpec {
        dt_ms: 1.0,
        seed,
        pops: vec![
            PopSpec { id: "exc".into(), size: 80, component: "test.lif".into(), params: Vec::new() },
            PopSpec { id: "inh".into(), size: 20, component: "test.lif".into(), params: Vec::new() },
        ],
        projs: vec![ProjSpec {
            id: "e2i".into(),
            pre: "exc".into(),
            post: "inh".into(),
            synapse: "test.syn".into(),
            conn: Connectivity::FixedProb(0.1),
            weight: 0.5,
            delay_ms: 1.0,
            params: Vec::new(),
        }],
    }
}

pub fn sample_run_input(seed: u64) -> RunInput {
    RunInput {
        format: "bionet-run/1".to_string(),
        components: vec![minimal_component("test.lif", Kind::Neuron), minimal_component("test.syn", Kind::Synapse)],
        network: sample_network(seed),
        protocol: Vec::new(),
        probes: Vec::new(),
    }
}

/// What a correct run of `steps` steps must record with the synthetic engine (pops in network order,
/// (step, neuron) ascending; pops with no spikes still appear with empty vectors).
pub fn expected_spikes(input: &RunInput, steps: u64, rate_hz: f64) -> Vec<PopSpikes> {
    let net = &input.network;
    net.pops
        .iter()
        .enumerate()
        .map(|(j, pop)| {
            let mut out = PopSpikes { pop: pop.id.clone(), size: pop.size, steps: Vec::new(), neurons: Vec::new() };
            for k in 1..=steps {
                for n in synth_spikes(net.seed, j as u32, pop.size, k, rate_hz, net.dt_ms) {
                    out.steps.push(k);
                    out.neurons.push(n);
                }
            }
            out
        })
        .collect()
}

/// Like `expected_spikes`, with per-population synthetic rates: the rate driving frame `k` of population `p` is the
/// value of the last `protocol` step with target `p`, name `"rate_hz"` and stamp `step_at(at_ms, dt) <= k - 1`
/// (stable order by stamp), else `PopSpec.params["rate_hz"]`, else `default_rate_hz`.
/// Independent oracle of the host protocol timing rule (frame of the stamp unaffected, next frame affected).
pub fn expected_spikes_with_rates(input: &RunInput, steps: u64, default_rate_hz: f64) -> Vec<PopSpikes> {
    let net = &input.network;
    let mut changes: Vec<(u64, usize, &str, f64)> = input
        .protocol
        .iter()
        .enumerate()
        .map(|(i, s)| (step_at(s.at_ms, net.dt_ms), i, s.target.as_str(), s.value))
        .filter(|c| input.protocol[c.1].name == "rate_hz")
        .collect();
    changes.sort_by_key(|c| (c.0, c.1));
    net.pops
        .iter()
        .enumerate()
        .map(|(j, pop)| {
            let base = pop.params.iter().find(|(n, _)| n == "rate_hz").map(|(_, v)| *v).unwrap_or(default_rate_hz);
            let mut out = PopSpikes { pop: pop.id.clone(), size: pop.size, steps: Vec::new(), neurons: Vec::new() };
            for k in 1..=steps {
                let rate = changes.iter().rev().find(|c| c.2 == pop.id && c.0 < k).map(|c| c.3).unwrap_or(base);
                for n in synth_spikes(net.seed, j as u32, pop.size, k, rate, net.dt_ms) {
                    out.steps.push(k);
                    out.neurons.push(n);
                }
            }
            out
        })
        .collect()
}
