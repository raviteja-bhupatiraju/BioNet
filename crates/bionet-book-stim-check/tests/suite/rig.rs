//! Shared helpers: component loading and a Julia-engine rig that records the current an electrode
//! delivers. The probe is a "current meter" neuron whose state follows i_syn with a time constant
//! of 10 nanoseconds, so after each step it equals the current the electrode held during that step
//! (exact_linear zero-order hold: x_next = I exactly).
use bionet_core::ir::ComponentIr;
use bionet_host::{EngineClient, EngineCommand, HostConfig, HostEvent, ProcessClient};
use bionet_proto::{Command, Connectivity, Event, NetworkSpec, PopSpec, ProjSpec};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const STEMS: &[&str] = &["stim_dc", "stim_step", "stim_pulse_train", "stim_ramp", "stim_alpha", "stim_sine"];

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repo root")
}

pub fn components_dir() -> PathBuf {
    repo_root().join("components")
}

pub fn read_component(stem: &str) -> ComponentIr {
    let src = std::fs::read_to_string(components_dir().join(format!("{stem}.bn"))).unwrap_or_else(|e| panic!("{stem}.bn: {e}"));
    bionet_dsl::compile(&src).unwrap_or_else(|d| panic!("{stem}: {}", bionet_dsl::render_diagnostics(&src, "stim", &d))).ir
}

pub fn component(stem: &str) -> ComponentIr {
    read_component(stem)
}

const METER_SRC: &str = r#"
component current_meter : neuron {
  id "test.current_meter"; version "0.1.0"; rung 1; differentiable none;
  state x : pA = 0 pA "Current seen in the last step.";
  port in  i_syn  : Current;
  port out spikes : Spikes;
  solver exact_linear; max_dt 1 ms;
  dynamics { d(x)/dt = (i_syn - x)/(0.00001 ms); }
}
"#;

pub fn meter() -> ComponentIr {
    bionet_dsl::compile_with(METER_SRC, bionet_dsl::Options { require_complete: false })
        .unwrap_or_else(|d| panic!("meter: {}", bionet_dsl::render_diagnostics(METER_SRC, "meter", &d)))
        .ir
}

pub struct Engine {
    client: ProcessClient,
}

/// One engine process for the whole test binary (Julia start-up and compilation dominate); tests
/// take the lock, rebuild the network and step it.
pub fn engine() -> Option<std::sync::MutexGuard<'static, Engine>> {
    static E: OnceLock<Option<Mutex<Engine>>> = OnceLock::new();
    E.get_or_init(|| {
        if std::env::var("BIONET_CODEGEN_JULIA").map(|v| v.is_empty()).unwrap_or(true) {
            eprintln!("SKIP: BIONET_CODEGEN_JULIA is not set; engine tests need the bionet-codegen-julia binary");
            return None;
        }
        let mut cfg = HostConfig::new(EngineCommand::julia_default(repo_root()));
        cfg.startup_timeout = Duration::from_secs(600);
        cfg.load_component_timeout = Duration::from_secs(300);
        cfg.step_base_timeout = Duration::from_secs(120);
        cfg.per_step_timeout = Duration::from_millis(1);
        cfg.heartbeat_timeout = Duration::from_secs(120);
        let mut client = ProcessClient::spawn(cfg);
        client.wait_ready(Duration::from_secs(600)).expect("engine ready");
        Some(Mutex::new(Engine { client }))
    })
    .as_ref()
    .map(|m| m.lock().unwrap_or_else(|p| p.into_inner()))
}

/// A further electrode onto the same meter: (component stem, weight, params).
pub type Extra<'a> = (&'a str, f64, Vec<(&'a str, f64)>);

/// One electrode scenario.
pub struct Case<'a> {
    pub stem: &'a str,
    pub weight: f64,
    pub params: Vec<(&'a str, f64)>,
    pub dt: f64,
    pub steps: u32,
    /// Neurons in the source and in the meter population; connectivity as given.
    pub n_src: u32,
    pub n_meter: u32,
    pub conn: Connectivity,
    /// Further electrodes onto the same meter: (component stem, weight, params).
    pub extra: Vec<Extra<'a>>,
}

impl<'a> Case<'a> {
    pub fn new(stem: &'a str, weight: f64, params: &[(&'a str, f64)], dt: f64, steps: u32) -> Case<'a> {
        Case { stem, weight, params: params.to_vec(), dt, steps, n_src: 1, n_meter: 1, conn: Connectivity::AllToAll, extra: Vec::new() }
    }
}

fn pop(id: &str, size: u32, component: &str, params: Vec<(String, f64)>) -> PopSpec {
    PopSpec { id: id.into(), size, component: component.into(), params }
}

impl Engine {
    fn request(&mut self, c: Command) -> Option<Event> {
        self.client.request(c).unwrap_or_else(|e| panic!("engine request failed: {e:?}"))
    }

    fn load(&mut self, ir: ComponentIr) {
        self.request(Command::LoadComponent(ir));
    }

    fn drain_frames(&mut self, probe_cols: usize) -> Vec<Vec<f64>> {
        let mut out: Vec<Vec<f64>> = Vec::new();
        while let Some(ev) = self.client.try_recv() {
            match ev {
                HostEvent::Engine(Event::Frame { probes, .. }) => {
                    let (_, vals) = probes.first().expect("a probe in the frame");
                    assert_eq!(vals.len(), probe_cols);
                    out.push(vals.iter().map(|v| *v as f64).collect());
                }
                HostEvent::Engine(Event::Error { code, message }) => panic!("engine error {code}: {message}"),
                _ => {}
            }
        }
        out
    }

    /// Delivered current: `result[n][j]` is the current meter neuron j saw during step n, which began
    /// at t = n*dt. Probe frames are written after a step, so frame n+1 holds step n.
    pub fn delivered(&mut self, c: &Case) -> Vec<Vec<f64>> {
        self.load(read_component("single_spike"));
        self.load(read_component(c.stem));
        self.load(meter());
        for (stem, _, _) in &c.extra {
            self.load(read_component(stem));
        }
        let mut spec = NetworkSpec {
            dt_ms: c.dt,
            seed: 1,
            pops: vec![
                pop("src", c.n_src, "bionet.single_spike", vec![("t_spike".into(), 1e7)]),
                pop("meter", c.n_meter, "test.current_meter", vec![]),
            ],
            projs: vec![ProjSpec {
                id: "stim".into(),
                pre: "src".into(),
                post: "meter".into(),
                synapse: format!("book.{}", c.stem),
                conn: c.conn.clone(),
                weight: c.weight,
                delay_ms: c.dt,
                params: c.params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            }],
        };
        for (k, (stem, weight, params)) in c.extra.iter().enumerate() {
            spec.projs.push(ProjSpec {
                id: format!("extra{k}"),
                pre: "src".into(),
                post: "meter".into(),
                synapse: format!("book.{stem}"),
                conn: c.conn.clone(),
                weight: *weight,
                delay_ms: c.dt,
                params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            });
        }
        self.request(Command::Build(spec));
        let neurons: Vec<u32> = (0..c.n_meter).collect();
        self.request(Command::Probe { pop: "meter".into(), state: "x".into(), neurons });
        while self.client.try_recv().is_some() {}
        let mut out = Vec::new();
        let mut left = c.steps;
        while left > 0 {
            let n = left.min(20_000);
            self.request(Command::Step { steps: n });
            out.extend(self.drain_frames(c.n_meter as usize));
            left -= n;
        }
        assert_eq!(out.len(), c.steps as usize);
        out
    }

    /// Voltage of neuron 0 of a lif_curr driven by an electrode; frame n+1 holds v after step n,
    /// i.e. at t = (n+1) dt.
    pub fn lif_voltage(&mut self, stem: &str, weight: f64, params: &[(&str, f64)], lif_params: &[(&str, f64)], dt: f64, steps: u32) -> Vec<f64> {
        self.load(read_component("single_spike"));
        self.load(read_component(stem));
        self.load(read_component("lif_curr"));
        let spec = NetworkSpec {
            dt_ms: dt,
            seed: 1,
            pops: vec![
                pop("src", 1, "bionet.single_spike", vec![("t_spike".into(), 1e7)]),
                pop("cell", 1, "bionet.lif_curr", lif_params.iter().map(|(k, v)| (k.to_string(), *v)).collect()),
            ],
            projs: vec![ProjSpec {
                id: "stim".into(),
                pre: "src".into(),
                post: "cell".into(),
                synapse: format!("book.{stem}"),
                conn: Connectivity::AllToAll,
                weight,
                delay_ms: dt,
                params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            }],
        };
        self.request(Command::Build(spec));
        self.request(Command::Probe { pop: "cell".into(), state: "v".into(), neurons: vec![0] });
        while self.client.try_recv().is_some() {}
        self.request(Command::Step { steps });
        let v: Vec<f64> = self.drain_frames(1).into_iter().map(|r| r[0]).collect();
        assert_eq!(v.len(), steps as usize);
        v
    }
}
