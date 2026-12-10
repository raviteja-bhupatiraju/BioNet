//! Drives an `EngineClient` through one `RunPlan` and records everything the checks need.
//!
//! Probe decimation (PF6): a probe with `every > 1` keeps only the frames
//! `bionet_lesson::sampling::keeps` selects. With `every >= gate_min_every` the probe is also gated
//! at the engine: it is removed (`Probe` with no neurons, julia-engine D9) between kept steps and
//! re-added just before them, so the frames on the socket carry its values only at kept steps.
use crate::plan::RunPlan;
use bionet_analysis::Trace;
use bionet_lesson::sampling::keeps;
use bionet_host::{EngineClient, HostError, HostEvent};
use bionet_proto::{Command, Event};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// Samples of one probe key ("pop.state"): `values[k * neurons.len() + j]` is neuron `neurons[j]`
/// at `t[k]` (row-major, one row per kept frame).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProbeData {
    pub neurons: Vec<u32>,
    pub t: Vec<f64>,
    pub values: Vec<f32>,
    /// Decimation of the probe (`ProbeReq::every`, at least 1).
    pub every: u64,
}

/// Smallest `every` at which a decimated probe is gated at the engine (fewer extra commands than
/// frames saved: two `Probe` and one extra `Step` per kept stretch of three steps).
pub const GATE_MIN_EVERY: u64 = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunData {
    pub label: String,
    pub dt_ms: f64,
    pub steps_planned: u64,
    pub steps_done: u64,
    pub duration_ms: f64,
    pub pop_sizes: BTreeMap<String, u32>,
    /// pop id -> (neuron, t_ms)
    pub spikes: BTreeMap<String, Vec<(u32, f64)>>,
    pub probes: BTreeMap<String, ProbeData>,
    /// Engine error that stopped the run: (code, message).
    pub error: Option<(String, String)>,
    /// Asynchronous engine errors (rejected Probe/SetParam) and host warnings.
    pub warnings: Vec<String>,
    pub wall_ms: f64,
}

impl RunData {
    /// Trace of one neuron of a probe key.
    pub fn trace(&self, key: &str, neuron: u32) -> Result<Trace, String> {
        let (p, j) = self.column(key, neuron)?;
        let n = p.neurons.len();
        Ok(Trace { t: p.t.clone(), y: p.values.iter().skip(j).step_by(n).map(|&v| v as f64).collect() })
    }

    /// `(t_ms, value)` samples of one neuron of a probe key (what `SimResults` stores).
    pub fn samples(&self, key: &str, neuron: u32) -> Result<Vec<(f64, f32)>, String> {
        let (p, j) = self.column(key, neuron)?;
        let n = p.neurons.len();
        Ok(p.t.iter().copied().zip(p.values.iter().skip(j).step_by(n).copied()).collect())
    }

    fn column(&self, key: &str, neuron: u32) -> Result<(&ProbeData, usize), String> {
        let p = self.probes.get(key).ok_or_else(|| self.no_probe(key))?;
        let j = p.neurons.iter().position(|&n| n == neuron).ok_or_else(|| format!("probe {key} has no neuron {neuron}"))?;
        if p.t.is_empty() {
            return Err(self.no_probe(key));
        }
        Ok((p, j))
    }

    fn no_probe(&self, key: &str) -> String {
        let w = if self.warnings.is_empty() { String::new() } else { format!(" (engine: {})", self.warnings.join("; ")) };
        format!("no samples for probe {key}{w}")
    }
}

/// Keeps one engine process across runs; loads each component once.
pub struct Session<'a> {
    pub client: &'a mut dyn EngineClient,
    loaded: BTreeMap<String, String>,
    pub chunk: u32,
    /// Probes with `every >= gate_min_every` are gated at the engine (default `GATE_MIN_EVERY`).
    pub gate_min_every: u64,
}

fn ir_key(c: &bionet_core::ir::ComponentIr) -> String {
    serde_json::to_string(c).unwrap_or_default()
}

impl<'a> Session<'a> {
    pub fn new(client: &'a mut dyn EngineClient, chunk: u32) -> Session<'a> {
        Session { client, loaded: BTreeMap::new(), chunk: chunk.max(1), gate_min_every: GATE_MIN_EVERY }
    }

    fn drain(&mut self, d: &mut RunData, restarted: &mut bool) {
        while let Some(ev) = self.client.try_recv() {
            match ev {
                HostEvent::Engine(Event::Frame { step, t_ms, spikes, probes }) => {
                    d.steps_done = d.steps_done.max(step);
                    for (pop, idx) in spikes {
                        d.spikes.entry(pop).or_default().extend(idx.into_iter().map(|i| (i, t_ms)));
                    }
                    for (key, vals) in probes {
                        if let Some(p) = d.probes.get_mut(&key) {
                            if vals.len() == p.neurons.len() && keeps(step, p.every, d.steps_planned) {
                                p.t.push(t_ms);
                                p.values.extend_from_slice(&vals);
                            }
                        }
                    }
                }
                HostEvent::Engine(Event::Error { code, message }) => warn(d, format!("{code}: {message}")),
                HostEvent::Restarted { .. } | HostEvent::EngineLost(_) => *restarted = true,
                HostEvent::Warning(w) => warn(d, w),
                _ => {}
            }
        }
    }

    fn request(&mut self, cmd: Command, d: &mut RunData, restarted: &mut bool) -> Result<(), HostError> {
        let r = self.client.request(cmd).map(|_| ());
        self.drain(d, restarted);
        r
    }

    fn send(&mut self, cmd: Command, d: &mut RunData, restarted: &mut bool) -> Result<(), HostError> {
        let r = self.client.send(cmd);
        self.drain(d, restarted);
        r
    }

    /// Runs the plan once more if the engine restarted during it.
    pub fn run(&mut self, plan: &RunPlan) -> Result<RunData, String> {
        match self.run_once(plan) {
            Err(Retry) => {
                self.loaded.clear();
                self.run_once(plan).map_err(|_| "engine restarted twice during the run".to_string())?
            }
            Ok(r) => r,
        }
    }

    fn run_once(&mut self, plan: &RunPlan) -> Result<Result<RunData, String>, Retry> {
        let t0 = Instant::now();
        let mut d = RunData {
            label: plan.label.clone(),
            dt_ms: plan.spec.dt_ms,
            steps_planned: plan.steps,
            duration_ms: plan.duration_ms,
            pop_sizes: plan.spec.pops.iter().map(|p| (p.id.clone(), p.size)).collect(),
            ..Default::default()
        };
        let mut restarted = false;
        while self.client.try_recv().is_some() {}
        macro_rules! host {
            ($e:expr, $what:expr) => {
                match $e {
                    Ok(()) if restarted => return Err(Retry),
                    Ok(()) => {}
                    Err(e) if e.is_recoverable() || restarted => return Err(Retry),
                    Err(HostError::EngineError { code, message }) => {
                        d.error = Some((code, message));
                        d.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
                        return Ok(Ok(d));
                    }
                    Err(e) => return Ok(Err(format!("{}: {e}", $what))),
                }
            };
        }
        for c in &plan.components {
            let key = ir_key(c);
            if self.loaded.get(&c.id) != Some(&key) {
                host!(self.request(Command::LoadComponent(c.clone()), &mut d, &mut restarted), format!("LoadComponent {}", c.id));
                self.loaded.insert(c.id.clone(), key);
            }
        }
        host!(self.request(Command::Build(plan.spec.clone()), &mut d, &mut restarted), "Build");
        for p in &plan.probes {
            d.probes.insert(format!("{}.{}", p.pop, p.state), ProbeData { neurons: p.neurons.clone(), every: p.every.max(1), ..Default::default() });
            host!(self.send(Command::Probe { pop: p.pop.clone(), state: p.state.clone(), neurons: p.neurons.clone() }, &mut d, &mut restarted), "Probe");
        }
        // gated probes (PF6): (index, every, currently probed at the engine); step 1 is always kept
        let mut gated: Vec<(usize, u64, bool)> =
            plan.probes.iter().enumerate().filter(|(_, p)| p.every >= self.gate_min_every.max(4)).map(|(i, p)| (i, p.every, true)).collect();
        // step boundaries: protocol times and chunk ends
        let cuts: BTreeSet<u64> = plan.schedule.iter().map(|s| s.after_steps.min(plan.steps)).collect();
        let mut done = 0u64;
        loop {
            for s in plan.schedule.iter().filter(|s| s.after_steps.min(plan.steps) == done) {
                let cmd = Command::SetParam { pop: s.target.clone(), name: s.name.clone(), value: s.value };
                host!(self.send(cmd, &mut d, &mut restarted), "SetParam");
            }
            if done >= plan.steps {
                break;
            }
            let mut next_cut = cuts.range(done + 1..).next().copied().unwrap_or(plan.steps);
            for g in gated.iter_mut() {
                let want = keeps(done + 1, g.1, plan.steps);
                if want != g.2 {
                    let p = &plan.probes[g.0];
                    let neurons = if want { p.neurons.clone() } else { vec![] };
                    host!(self.send(Command::Probe { pop: p.pop.clone(), state: p.state.clone(), neurons }, &mut d, &mut restarted), "Probe");
                    g.2 = want;
                }
                if let Some(s) = next_change(done + 1, g.1, plan.steps) {
                    next_cut = next_cut.min(s - 1);
                }
            }
            let n = (next_cut - done).min(self.chunk as u64);
            host!(self.request(Command::Step { steps: n as u32 }, &mut d, &mut restarted), "Step");
            done += n;
        }
        d.wall_ms = t0.elapsed().as_secs_f64() * 1e3;
        Ok(Ok(d))
    }
}

struct Retry;

/// Record a warning once (a gated probe the engine rejects would repeat its error).
fn warn(d: &mut RunData, w: String) {
    if !d.warnings.contains(&w) {
        d.warnings.push(w);
    }
}

/// The first step after `from` whose keep decision differs from that of step `from`.
fn next_change(from: u64, every: u64, total: u64) -> Option<u64> {
    let on = keeps(from, every, total);
    (from + 1..=total).find(|&s| keeps(s, every, total) != on)
}
