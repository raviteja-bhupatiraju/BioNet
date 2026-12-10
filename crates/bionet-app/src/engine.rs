//! Engine access: the `EngineClient` seam, status tracking and command builders.
use crate::catalog::Catalog;
use crate::ids::PopId;
use crate::model::NetworkModel;
use crate::recording::WeightLayout;
use bionet_proto::{Command, Connectivity, Event, PROTOCOL_VERSION};
use std::collections::BTreeSet;

/// Non-blocking engine connection. `send` never blocks (implementations queue); failures surface later as
/// `Event::Error` from `try_recv`. `try_recv` returns immediately.
pub trait EngineClient {
    fn send(&mut self, cmd: Command);
    fn try_recv(&mut self) -> Option<Event>;
    /// true (default): the app sends `Hello` itself and waits for `Ready` (MockEngine).
    /// false: the client performs the handshake (host's ProcessClient); the app must never send `Hello`.
    fn wants_hello(&self) -> bool {
        true
    }
    /// True while this client can switch to the built-in engine on request (FallbackClient before it switched).
    fn can_fall_back(&self) -> bool {
        false
    }
    /// Switch to the built-in engine now (the "Use the built-in engine now" button; no-op for other clients).
    fn fall_back_now(&mut self) {}
    /// The full engine finished starting after the built-in one took over (FallbackClient).
    fn full_engine_waiting(&self) -> bool {
        false
    }
    /// Make the waiting full engine the engine; it announces itself with its `Ready`.
    fn switch_to_full(&mut self) {}
    /// Run the built-in engine while the ready full engine waits beside it, warm (FallbackClient); the built-in
    /// engine announces itself with its `Ready`. False when nothing changed.
    fn use_builtin(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EngineStatus {
    Disconnected,
    Handshaking,
    Ready,
    /// `prev`: None = was Ready; Some((neurons, synapses)) = was Built.
    Building { prev: Option<(u64, u64)> },
    Built { neurons: u64, synapses: u64 },
    Failed(String),
}

impl EngineStatus {
    pub fn label(&self) -> String {
        match self {
            EngineStatus::Disconnected => "disconnected".into(),
            EngineStatus::Handshaking => "connecting".into(),
            EngineStatus::Ready => "ready".into(),
            EngineStatus::Building { .. } => "building".into(),
            EngineStatus::Built { neurons, synapses } => format!("built: {neurons} neurons, {synapses} synapses"),
            EngineStatus::Failed(m) => format!("failed: {m}"),
        }
    }
    pub fn can_command(&self) -> bool {
        matches!(self, EngineStatus::Ready | EngineStatus::Building { .. } | EngineStatus::Built { .. })
    }
    pub fn is_built(&self) -> bool {
        matches!(self, EngineStatus::Built { .. })
    }
}

pub fn on_event(status: &EngineStatus, ev: &Event) -> EngineStatus {
    match ev {
        Event::Ready { protocol, .. } => {
            if *protocol == PROTOCOL_VERSION {
                EngineStatus::Ready
            } else {
                EngineStatus::Failed(format!("protocol mismatch: engine {protocol}, app {PROTOCOL_VERSION}"))
            }
        }
        Event::Built { neurons, synapses, .. } => EngineStatus::Built { neurons: *neurons, synapses: *synapses },
        Event::Error { code, message } if code == "fatal" => EngineStatus::Failed(message.clone()),
        // A failed Build leaves the engine's old network in place (julia-engine 3.3).
        Event::Error { .. } => match status {
            EngineStatus::Building { prev: None } => EngineStatus::Ready,
            EngineStatus::Building { prev: Some((neurons, synapses)) } => EngineStatus::Built { neurons: *neurons, synapses: *synapses },
            _ => status.clone(),
        },
        _ => status.clone(),
    }
}

pub fn on_command(status: &EngineStatus, cmd: &Command) -> EngineStatus {
    match (status, cmd) {
        (EngineStatus::Disconnected, Command::Hello { .. }) => EngineStatus::Handshaking,
        (EngineStatus::Ready, Command::Build(_)) => EngineStatus::Building { prev: None },
        (EngineStatus::Built { neurons, synapses }, Command::Build(_)) => EngineStatus::Building { prev: Some((*neurons, *synapses)) },
        _ => status.clone(),
    }
}

/// LoadComponent for each component used and not yet loaded (sorted by id), then Build.
pub fn build_commands(model: &NetworkModel, catalog: &Catalog, loaded: &BTreeSet<String>) -> Vec<Command> {
    let mut used: BTreeSet<&str> = BTreeSet::new();
    for p in model.pops.values() {
        used.insert(&p.component);
    }
    for j in model.projs.values() {
        used.insert(&j.synapse);
    }
    let mut cmds: Vec<Command> = used
        .into_iter()
        .filter(|id| !loaded.contains(*id))
        .filter_map(|id| catalog.get(id).map(|ir| Command::LoadComponent(ir.clone())))
        .collect();
    cmds.push(Command::Build(model.to_spec()));
    cmds
}

pub fn probe_commands(diff: &[(PopId, Vec<u32>)], model: &NetworkModel, catalog: &Catalog) -> Vec<Command> {
    diff.iter()
        .filter_map(|(pop, neurons)| {
            let p = model.pops.get(pop)?;
            let state = catalog.first_probe_state(&p.component)?;
            Some(Command::Probe { pop: pop.engine_id(), state: state.to_string(), neurons: neurons.clone() })
        })
        .collect()
}

/// Most synapses sampled for a Learn link's strength.
pub const WEIGHT_SAMPLES: u32 = 32;

/// The synapses sampled for a Learn link's strength: up to `WEIGHT_SAMPLES`, spread over the link. A random pattern's
/// synapse count is known only on average, so its sample stays within half of it.
pub fn weight_sample(conn: &Connectivity, pre: u32, post: u32) -> Vec<u32> {
    let n = match conn {
        Connectivity::FixedProb(_) => crate::links::synapse_estimate(conn, pre, post) / 2,
        c => crate::links::synapse_estimate(c, pre, post),
    }
    .min(u32::MAX as u64) as u32;
    let m = n.min(WEIGHT_SAMPLES);
    (0..m).map(|i| (i as u64 * n as u64 / m as u64) as u32).collect()
}

/// Strength probes of every Learn link (R2), with the layout that maps their frame keys back to the links.
pub fn weight_probe_commands(model: &NetworkModel) -> (Vec<Command>, WeightLayout) {
    let size = |id| model.pops.get(&id).map_or(0, |p| p.size);
    model
        .projs
        .values()
        .filter(|j| crate::defaults::is_learn_synapse(&j.synapse))
        .filter_map(|j| {
            let neurons = weight_sample(&j.conn, size(j.pre), size(j.post));
            (!neurons.is_empty()).then(|| {
                let key = format!("{}.w", j.id.engine_id());
                (Command::Probe { pop: j.id.engine_id(), state: "w".into(), neurons }, (key, j.id))
            })
        })
        .unzip()
}

pub fn probe_key(pop: PopId, state: &str) -> String {
    format!("{}.{}", pop.engine_id(), state)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(p: u32) -> Event {
        Event::Ready { protocol: p, engine: "t".into(), engine_version: "0".into() }
    }

    #[test]
    fn status_handshake() {
        let s = on_command(&EngineStatus::Disconnected, &Command::Hello { protocol: 1 });
        assert_eq!(s, EngineStatus::Handshaking);
        assert_eq!(on_event(&s, &ready(1)), EngineStatus::Ready);
        assert_eq!(on_event(&s, &ready(2)), EngineStatus::Failed("protocol mismatch: engine 2, app 1".into()));
    }

    #[test]
    fn status_build() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let s = on_command(&EngineStatus::Ready, &Command::Build(m.to_spec()));
        assert_eq!(s, EngineStatus::Building { prev: None });
        let s = on_event(&s, &Event::Built { neurons: 1450, synapses: 5, bytes: 0 });
        assert_eq!(s, EngineStatus::Built { neurons: 1450, synapses: 5 });
    }

    #[test]
    fn status_build_error() {
        let c = Catalog::builtin();
        let build = Command::Build(NetworkModel::demo(&c).to_spec());
        let err = |code: &str, m: &str| Event::Error { code: code.into(), message: m.into() };
        let s = on_command(&EngineStatus::Ready, &build);
        assert_eq!(on_event(&s, &err("build_failed", "x")), EngineStatus::Ready);
        let s = on_command(&EngineStatus::Built { neurons: 10, synapses: 2 }, &build);
        assert_eq!(s, EngineStatus::Building { prev: Some((10, 2)) });
        assert_eq!(on_event(&s, &err("unknown_component", "x")), EngineStatus::Built { neurons: 10, synapses: 2 });
        assert_eq!(on_event(&EngineStatus::Building { prev: None }, &err("fatal", "x")), EngineStatus::Failed("x".into()));
        assert_eq!(on_event(&EngineStatus::Ready, &err("unknown_pop", "x")), EngineStatus::Ready);
    }

    #[test]
    fn status_fatal() {
        let s = on_event(&EngineStatus::Ready, &Event::Error { code: "fatal".into(), message: "boom".into() });
        assert_eq!(s, EngineStatus::Failed("boom".into()));
        let s = on_event(&EngineStatus::Ready, &Event::Error { code: "not_live".into(), message: "x".into() });
        assert_eq!(s, EngineStatus::Ready);
    }

    #[test]
    fn build_commands_demo() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let cmds = build_commands(&m, &c, &BTreeSet::new());
        assert_eq!(cmds.len(), 4);
        let ids: Vec<String> = cmds
            .iter()
            .filter_map(|c| if let Command::LoadComponent(ir) = c { Some(ir.id.clone()) } else { None })
            .collect();
        assert_eq!(ids, vec!["bionet.exp_cond", "bionet.lif", "bionet.poisson"]);
        match &cmds[3] {
            Command::Build(spec) => assert_eq!(spec.pops.len(), 3),
            other => panic!("{other:?}"),
        }
        let loaded: BTreeSet<String> = ["bionet.lif".to_string()].into_iter().collect();
        assert_eq!(build_commands(&m, &c, &loaded).len(), 3);
    }

    #[test]
    fn learn_links_sample_their_synapses() {
        assert_eq!(weight_sample(&Connectivity::AllToAll, 10, 1), (0..10).collect::<Vec<_>>());
        assert_eq!(weight_sample(&Connectivity::AllToAll, 100, 100).len(), WEIGHT_SAMPLES as usize);
        assert!(weight_sample(&Connectivity::AllToAll, 100, 100).iter().all(|&i| i < 10_000));
        assert_eq!(weight_sample(&Connectivity::FixedProb(0.1), 10, 10), vec![0, 1, 2, 3, 4], "half the expected 10");
        assert!(weight_sample(&Connectivity::FixedProb(0.1), 1, 1).is_empty());
    }

    #[test]
    fn probe_key_format() {
        assert_eq!(probe_key(PopId(2), "v"), "p2.v");
    }
}
