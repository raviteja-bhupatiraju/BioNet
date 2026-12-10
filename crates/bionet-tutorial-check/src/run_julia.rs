//! Julia-engine runner: bionet-book-check's `Session` (component loading, chunked stepping cut at
//! protocol times, frame collection with the plan's probe decimation (PF6), restart retry) driven
//! with plans from `Lesson::run_plan`.
//! bionet-book-check's own lesson runner still uses `network_for_step` (NEEDS LF1), which would
//! ignore protocols, sweeps and projection parameters.
use crate::run_ref::Executor;
use bionet_book_check::plan::{ProbeReq, RunPlan as BcPlan, Scheduled};
use bionet_book_check::session::Session;
use bionet_core::ir::ComponentIr;
use bionet_host::{EngineClient, EngineCommand, HostConfig, ProcessClient, CODEGEN_ENV};
use bionet_lesson::{Lesson, ProbeTrace, RunPlan, SimResults};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The Julia program: `$BIONET_JULIA`, else `julia` if it is on PATH.
pub fn julia_program() -> Option<String> {
    if let Ok(j) = std::env::var("BIONET_JULIA") {
        if !j.is_empty() {
            return Some(j);
        }
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join("julia")).find(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned())
}

/// The codegen CLI: `$BIONET_CODEGEN_JULIA`, else `target/<profile>/bionet-codegen-julia` next to
/// the test binary's `deps/` directory.
pub fn codegen_program() -> Option<PathBuf> {
    if let Ok(c) = std::env::var(CODEGEN_ENV) {
        if !c.is_empty() {
            return Some(PathBuf::from(c));
        }
    }
    let exe = std::env::current_exe().ok()?;
    let name = format!("bionet-codegen-julia{}", std::env::consts::EXE_SUFFIX);
    let dir = exe.parent()?;
    [dir.join(&name), dir.parent()?.join(&name)].into_iter().find(|p| p.is_file())
}

/// Why the engine cannot be used, or None if it can.
pub fn unavailable() -> Option<String> {
    if julia_program().is_none() {
        return Some("Julia engine unavailable: BIONET_JULIA is not set and julia is not on PATH".into());
    }
    if codegen_program().is_none() {
        return Some("Julia engine unavailable: bionet-codegen-julia not found (cargo build -p bionet-codegen-julia, or set BIONET_CODEGEN_JULIA)".into());
    }
    None
}

/// Start the engine (same command and timeouts as bionet-book-check's CLI).
pub fn spawn(root: &Path) -> Result<ProcessClient, String> {
    let program = julia_program().ok_or("no julia")?;
    let mut engine = EngineCommand {
        program,
        args: vec!["--startup-file=no".into(), "--project=engine-julia".into(), "engine-julia/src/main.jl".into()],
        cwd: Some(root.to_path_buf()),
        env: vec![],
    };
    if let Some(c) = codegen_program() {
        engine = engine.with_codegen(c);
    }
    let mut cfg = HostConfig::new(engine);
    cfg.startup_timeout = Duration::from_secs(300);
    cfg.load_component_timeout = Duration::from_secs(300);
    let wait = cfg.startup_timeout + cfg.connect_timeout + cfg.handshake_timeout + Duration::from_secs(5);
    let mut c = ProcessClient::spawn(cfg);
    match c.wait_ready(wait) {
        Ok(_) => Ok(c),
        Err(e) => {
            let _ = c.shutdown();
            Err(format!("engine startup failed: {e}"))
        }
    }
}

pub struct JuliaExecutor<'a> {
    pub session: Session<'a>,
    pub irs: BTreeMap<String, ComponentIr>,
}

impl<'a> JuliaExecutor<'a> {
    pub fn new(client: &'a mut dyn EngineClient, irs: &[ComponentIr]) -> JuliaExecutor<'a> {
        JuliaExecutor { session: Session::new(client, 1000), irs: irs.iter().map(|c| (c.id.clone(), c.clone())).collect() }
    }
}

impl Executor for JuliaExecutor<'_> {
    fn run(&mut self, lesson: &Lesson, plan: &RunPlan) -> Result<SimResults, String> {
        let mut components = Vec::new();
        for c in &lesson.components {
            components.push(self.irs.get(c).cloned().ok_or_else(|| format!("component {c} not loaded"))?);
        }
        let specs = lesson.probe_specs();
        let schedule = plan
            .segments
            .iter()
            .flat_map(|seg| seg.then.iter())
            .map(|s| Scheduled { after_steps: s.at_step, target: s.target().to_string(), name: s.name.clone(), value: s.value })
            .collect();
        let bc = BcPlan {
            label: lesson.id.clone(),
            spec: plan.network.clone(),
            components,
            probes: specs
                .iter()
                .map(|p| ProbeReq {
                    pop: p.pop.clone(),
                    state: p.state.clone(),
                    neurons: p.neurons.clone(),
                    every: plan.every(&format!("{}.{}", p.pop, p.state)),
                })
                .collect(),
            schedule,
            steps: plan.total_steps,
            duration_ms: plan.duration_ms,
            sweep: None,
        };
        for n in &plan.notes {
            eprintln!("{}: {n}", lesson.id);
        }
        let mut d = self.session.run(&bc)?;
        if let Some((code, msg)) = &d.error {
            return Err(format!("engine error {code}: {msg}"));
        }
        let mut r = SimResults { duration_ms: plan.duration_ms, ..Default::default() };
        r.spikes = std::mem::take(&mut d.spikes);
        for p in &specs {
            for &n in &p.neurons {
                let samples = d.samples(&format!("{}.{}", p.pop, p.state), n)?;
                r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron: n, samples });
            }
        }
        plan.stamp(&mut r);
        Ok(r)
    }
}
