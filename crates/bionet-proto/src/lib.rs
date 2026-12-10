//! Versioned engine protocol. Control messages: JSON lines over loopback TCP (debuggable first).
//! Bulk snapshots: separate channel, layout in docs/CONTRACT.md. PROTOCOL_VERSION bumps on any change here.
use bionet_core::ir::ComponentIr;
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopSpec { pub id: String, pub size: u32, pub component: String /* ComponentIr.id */, pub params: Vec<(String, f64)> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Connectivity { AllToAll, FixedProb(f64), OneToOne, FixedInDegree(u32) }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjSpec { pub id: String, pub pre: String, pub post: String, pub synapse: String /* component id */, pub conn: Connectivity, pub weight: f64, pub delay_ms: f64, pub params: Vec<(String, f64)> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NetworkSpec { pub dt_ms: f64, pub seed: u64, pub pops: Vec<PopSpec>, pub projs: Vec<ProjSpec> }

/// UI/host -> engine.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Command {
    Hello { protocol: u32 },
    LoadComponent(ComponentIr),
    Build(NetworkSpec),
    Run { speed: f64 /* biological ms per wall ms; 0 = max */ },
    Pause,
    Step { steps: u32 },
    SetParam { pop: String, name: String, value: f64 },       // live-tunable params only
    Probe { pop: String, state: String, neurons: Vec<u32> },
    Checkpoint,
    Seek { step: u64 },                                       // rewind/scrub via checkpoint + replay
    Shutdown,
}
/// Engine -> host.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Event {
    Ready { protocol: u32, engine: String, engine_version: String },
    ComponentLoaded { id: String, hash: String, compile_ms: f64 },
    Built { neurons: u64, synapses: u64, bytes: u64 },
    Frame { step: u64, t_ms: f64, spikes: Vec<(String, Vec<u32>)>, probes: Vec<(String, Vec<f32>)> },
    Error { code: String, message: String },
    Stats { ns_per_neuron_step: f64, ns_per_syn_event: f64, realtime_factor: f64 },
}
