//! Shared fixtures.
#![allow(dead_code)]
use bionet_core::{
    ir::*,
    ports::{PortDir, PortType},
    units::Dim,
};
use bionet_doc::*;
use std::collections::{BTreeMap, BTreeSet};

pub type ParamSpec<'a> = (&'a str, Dim, &'a str, f64, Option<f64>, Option<f64>);

pub fn comp(
    id: &str,
    kind: Kind,
    params: &[ParamSpec],
    states: &[(&str, Dim, &str)],
    ports: &[(&str, PortDir, PortType)],
    max_dt_ms: f64,
) -> ComponentIr {
    ComponentIr {
        id: id.to_string(),
        name: id.to_string(),
        kind,
        version: "0.1.0".to_string(),
        rung: 1,
        params: params
            .iter()
            .map(|(n, d, u, def, min, max)| ParamDecl {
                name: n.to_string(),
                dim: *d,
                unit_label: u.to_string(),
                default: *def,
                min: *min,
                max: *max,
                live: true,
                doc: String::new(),
            })
            .collect(),
        states: states
            .iter()
            .map(|(n, d, u)| StateDecl {
                name: n.to_string(),
                dim: *d,
                unit_label: u.to_string(),
                init: Expr::Num(0.0),
                doc: String::new(),
            })
            .collect(),
        ports: ports
            .iter()
            .map(|(n, d, t)| PortDecl { name: n.to_string(), dir: *d, ty: *t })
            .collect(),
        odes: vec![],
        solver: Solver::ExpEuler,
        max_dt_ms,
        events: vec![],
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}

pub fn catalog() -> Catalog {
    use PortDir::{In, Out};
    use PortType::*;
    let mut c = Catalog::new();
    c.insert(comp(
        "test.lif",
        Kind::Neuron,
        &[
            ("tau_m", Dim::TIME, "ms", 20.0, Some(1.0), Some(200.0)),
            ("v_rest", Dim::VOLTAGE, "mV", -65.0, None, None),
            ("v_reset", Dim::VOLTAGE, "mV", -65.0, None, None),
            ("v_th", Dim::VOLTAGE, "mV", -50.0, None, None),
            ("c_m", Dim::CAPACITANCE, "pF", 250.0, Some(1.0), Some(10000.0)),
            ("t_ref", Dim::TIME, "ms", 2.0, Some(0.0), Some(50.0)),
        ],
        &[("v", Dim::VOLTAGE, "mV")],
        &[("i_syn", In, Current), ("spikes", Out, Spikes)],
        0.5,
    ));
    c.insert(comp(
        "test.poisson",
        Kind::Input,
        &[("rate", Dim::RATE, "1/ms", 0.01, Some(0.0), Some(1.0))],
        &[],
        &[("spikes", Out, Spikes)],
        1.0,
    ));
    c.insert(comp(
        "test.rate_unit",
        Kind::Neuron,
        &[("tau", Dim::TIME, "ms", 10.0, Some(0.1), Some(1000.0))],
        &[("r", Dim::RATE, "1/ms")],
        &[("i_syn", In, Current), ("r", Out, Rate)],
        1.0,
    ));
    c.insert(comp(
        "test.exp_syn",
        Kind::Synapse,
        &[("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0))],
        &[("i", Dim::CURRENT, "pA")],
        &[("pre", In, Spikes), ("i_out", Out, Current)],
        0.5,
    ));
    c.insert(comp(
        "test.cond_syn",
        Kind::Synapse,
        &[
            ("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0)),
            ("e_rev", Dim::VOLTAGE, "mV", 0.0, None, None),
        ],
        &[("g", Dim::CONDUCTANCE, "nS")],
        &[("pre", In, Spikes), ("v_post", In, Voltage), ("g_out", Out, Conductance)],
        0.5,
    ));
    let mut bad = comp(
        "test.bad_syn",
        Kind::Synapse,
        &[],
        &[],
        &[("a", Out, Current), ("b", Out, Current)],
        0.5,
    );
    bad.events = vec![EventRule { trigger: Trigger::OnPre, effects: vec![] }];
    c.insert(bad);
    let mut cg = comp(
        "test.codegen_syn",
        Kind::Synapse,
        &[("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0))],
        &[("g", Dim::CURRENT, "pA")],
        &[("g", Out, Current)],
        0.5,
    );
    cg.events = vec![EventRule { trigger: Trigger::OnPre, effects: vec![] }];
    c.insert(cg);
    c.insert(comp(
        "test.no_pre_syn",
        Kind::Synapse,
        &[],
        &[("g", Dim::CURRENT, "pA")],
        &[("g", Out, Current)],
        0.5,
    ));
    let mut ec = comp(
        "bionet.exp_cond",
        Kind::Synapse,
        &[
            ("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0)),
            ("e_rev", Dim::VOLTAGE, "mV", 0.0, Some(-100.0), Some(50.0)),
        ],
        &[("g", Dim::CONDUCTANCE, "nS"), ("w", Dim::CONDUCTANCE, "nS")],
        &[("pre", In, Spikes), ("v_post", In, Voltage), ("i_syn", Out, Current)],
        0.5,
    );
    ec.events = vec![EventRule { trigger: Trigger::OnPre, effects: vec![] }];
    c.insert(ec);
    let mut es = comp(
        "bionet.exp_cond_stdp",
        Kind::Synapse,
        &[
            ("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0)),
            ("e_rev", Dim::VOLTAGE, "mV", 0.0, Some(-100.0), Some(50.0)),
            ("tau_plus", Dim::TIME, "ms", 20.0, Some(1.0), Some(200.0)),
            ("tau_minus", Dim::TIME, "ms", 20.0, Some(1.0), Some(200.0)),
            ("a_plus", Dim::CONDUCTANCE, "nS", 0.01, Some(0.0), Some(1.0)),
            ("a_minus", Dim::CONDUCTANCE, "nS", 0.012, Some(0.0), Some(1.0)),
            ("w_min", Dim::CONDUCTANCE, "nS", 0.0, Some(0.0), Some(100.0)),
            ("w_max", Dim::CONDUCTANCE, "nS", 5.0, Some(0.0), Some(100.0)),
        ],
        &[
            ("g", Dim::CONDUCTANCE, "nS"),
            ("w", Dim::CONDUCTANCE, "nS"),
            ("x_pre", Dim::NONE, "1"),
            ("y_post", Dim::NONE, "1"),
        ],
        &[("pre", In, Spikes), ("v_post", In, Voltage), ("i_syn", Out, Current)],
        0.5,
    );
    es.events = vec![
        EventRule { trigger: Trigger::OnPre, effects: vec![] },
        EventRule { trigger: Trigger::OnPost, effects: vec![] },
    ];
    c.insert(es);
    c
}

pub fn ep(node: &str, port: &str) -> Endpoint {
    Endpoint { node: node.to_string(), port: port.to_string() }
}

pub fn pop(label: &str, component: &str, size: u32, params: &[(&str, f64)]) -> Population {
    Population {
        label: label.to_string(),
        component: component.to_string(),
        size,
        params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
    }
}

pub fn proj(pre: Endpoint, post: Endpoint, synapse: &str) -> Projection {
    Projection {
        label: "P".to_string(),
        pre,
        post,
        synapse: synapse.to_string(),
        conn: Connectivity::FixedProb { p: 0.5 },
        weight: 1.0,
        delay_ms: 1.0,
        params: BTreeMap::new(),
    }
}

pub fn sample_document() -> Document {
    let mut d = Document::new("LIF population driven by Poisson input");
    d.sim = SimSettings { dt_ms: 0.1, seed: 42 };
    d.populations.insert("exc".into(), pop("Excitatory", "test.lif", 100, &[("tau_m", 15.0)]));
    d.populations
        .insert("poisson_in".into(), pop("Poisson input", "test.poisson", 50, &[("rate", 0.02)]));
    d.projections.insert(
        "in_to_exc".into(),
        Projection {
            label: "Input to excitatory".into(),
            pre: ep("poisson_in", "spikes"),
            post: ep("exc", "i_syn"),
            synapse: "test.exp_syn".into(),
            conn: Connectivity::FixedProb { p: 0.1 },
            weight: 50.0,
            delay_ms: 1.5,
            params: [("tau_syn".to_string(), 5.0)].into_iter().collect(),
        },
    );
    d.instruments.insert(
        "raster_exc".into(),
        Instrument {
            label: "Raster: excitatory".into(),
            kind: InstrumentKind::SpikeRaster { target: ep("exc", "spikes") },
        },
    );
    d.instruments.insert(
        "vprobe_exc".into(),
        Instrument {
            label: "Voltage probe: excitatory".into(),
            kind: InstrumentKind::StateProbe {
                target: "exc".into(),
                state: "v".into(),
                neurons: [0u32, 1, 2].into_iter().collect(),
            },
        },
    );
    d
}

pub fn core_group() -> Group {
    Group {
        label: "Core circuit".into(),
        members: ["exc".to_string()].into_iter().collect(),
        ports: [
            (
                "drive".to_string(),
                GroupPort { dir: PortDir::In, ty: PortType::Current, inner: ep("exc", "i_syn") },
            ),
            (
                "out".to_string(),
                GroupPort { dir: PortDir::Out, ty: PortType::Spikes, inner: ep("exc", "spikes") },
            ),
        ]
        .into_iter()
        .collect(),
        params: [(
            "tau".to_string(),
            GroupParam {
                dim: Dim::TIME,
                unit_label: "ms".into(),
                value: 30.0,
                bindings: [ParamRef { node: "exc".into(), param: "tau_m".into() }]
                    .into_iter()
                    .collect::<BTreeSet<_>>(),
            },
        )]
        .into_iter()
        .collect(),
    }
}

pub fn group_document() -> Document {
    let mut d = sample_document();
    d.groups.insert("core".into(), core_group());
    d
}

pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn chance(&mut self, pct: u64) -> bool {
        self.below(100) < pct
    }
    pub fn pick<T: Clone>(&mut self, v: &[T]) -> Option<T> {
        if v.is_empty() {
            None
        } else {
            Some(v[self.below(v.len() as u64) as usize].clone())
        }
    }
}

pub fn fixture() -> String {
    include_str!("../fixtures/sample_v1.json").replace("\r\n", "\n")
}
