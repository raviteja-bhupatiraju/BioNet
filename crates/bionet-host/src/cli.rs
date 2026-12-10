//! Logic of `bionet-cli` (unit-testable).
use crate::client::{EngineClient, HostEvent, LogStream};
use crate::config::{codegen_path, EngineCommand, HostConfig};
use crate::error::HostError;
use crate::mock::{MockConfig, MockEngine};
use crate::export::{probes_to_csv, spikes_to_csv};
use crate::record::{RunInput, RunResult};
use crate::runner::{run_headless, RunError, RunOptions};
use crate::supervisor::ProcessClient;
use crate::sweep::{expand, run_sweep, sweep_summary_csv, SweepOptions, SweepSpec};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
/// input read/parse/validate, output write
pub const EXIT_INPUT: i32 = 3;
/// HostError::is_startup()
pub const EXIT_STARTUP: i32 = 4;
/// any other HostError
pub const EXIT_RUNTIME: i32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct CliArgs {
    pub input: PathBuf,
    pub steps: u64,
    pub out: PathBuf,
    pub engine_program: Option<String>,
    pub engine_args: Vec<String>,
    pub engine_cwd: Option<PathBuf>,
    /// --codegen; None -> config::codegen_path()
    pub codegen: Option<PathBuf>,
    pub startup_timeout_s: u64,
    pub chunk: u32,
    pub checkpoint_every: u64,
    pub max_restarts: u32,
    pub max_rss_mb: Option<u64>,
    pub mock: bool,
    pub quiet: bool,
}

/// `bionet-cli sweep`: `args.input` is the sweep spec, `args.out` the summary JSON; `args.steps` is unused (0).
#[derive(Clone, Debug, PartialEq)]
pub struct SweepArgs {
    pub args: CliArgs,
    pub csv: Option<PathBuf>,
    pub results_dir: Option<PathBuf>,
    pub jobs: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportArgs {
    pub result: PathBuf,
    pub spikes: Option<PathBuf>,
    pub probes: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CliCommand {
    Run(CliArgs),
    Sweep(SweepArgs),
    Export(ExportArgs),
    Help,
    Version,
}

pub const USAGE: &str = "USAGE:
  bionet-cli run <input.json> --steps N --out <result.json> [options]
  bionet-cli sweep <sweep.json> --out <summary.json> [--csv F] [--results-dir D] [--jobs N] [options]
  bionet-cli export <result.json> [--spikes F] [--probes F]
  bionet-cli --help | --version
RUN: the input may carry \"protocol\" (timed SetParam steps) and \"probes\"; probes are recorded in the result.
SWEEP: runs every point of a bionet-sweep/1 spec; --csv writes the summary table, --results-dir writes
  point_NNNN.json per point, --jobs runs N engine processes in parallel (default 1). Exit 5 if any point failed.
EXPORT: writes spikes (pop,neuron,step,t_ms) and/or probes (step,t_ms,pop.state[n]...) of a result as CSV.
OPTIONS (run and sweep):
  --engine-program P      engine executable (default: $BIONET_JULIA or \"julia\")
  --engine-arg A          engine argument, repeatable; if given, replaces the default arguments
                          (default: --startup-file=no --project=engine-julia engine-julia/src/main.jl)
  --engine-cwd DIR        working directory of the engine (default: current directory)
  --codegen PATH          codegen CLI passed to the engine as BIONET_CODEGEN_JULIA
                          (default: $BIONET_CODEGEN_JULIA, else bionet-codegen-julia next to this executable)
  --startup-timeout-s S   default 120
  --chunk N               steps per Step command, default 1000
  --checkpoint-every N    default 10000
  --max-restarts N        default 3
  --max-rss-mb N          Linux only: kill the engine above this resident memory
  --mock                  use the in-process MockEngine instead of spawning an engine
  --quiet                 do not forward engine logs to stderr
EXIT CODES: 0 ok, 2 usage, 3 input/output, 4 engine startup/handshake, 5 engine runtime
";

fn value<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i).map(String::as_str).ok_or_else(|| format!("{flag} needs a value"))
}

fn num<T: std::str::FromStr>(s: &str, flag: &str) -> Result<T, String> {
    s.parse::<T>().map_err(|_| format!("invalid value {s:?} for {flag}"))
}

/// args excludes argv[0]. Err(message) for usage errors.
pub fn parse_args(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Err("missing command".into());
    }
    match args[0].as_str() {
        "--help" | "-h" => Ok(CliCommand::Help),
        "--version" | "-V" => Ok(CliCommand::Version),
        "run" => parse_run_like(args, false),
        "sweep" => parse_run_like(args, true),
        "export" => parse_export(args),
        other => Err(format!("unknown command {other}")),
    }
}

fn parse_export(args: &[String]) -> Result<CliCommand, String> {
    let mut result: Option<PathBuf> = None;
    let mut spikes = None;
    let mut probes = None;
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].clone();
        match arg.as_str() {
            "--help" | "-h" => return Ok(CliCommand::Help),
            "--spikes" => spikes = Some(PathBuf::from(value(args, &mut i, "--spikes")?)),
            "--probes" => probes = Some(PathBuf::from(value(args, &mut i, "--probes")?)),
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            _ => {
                if result.is_some() {
                    return Err(format!("unexpected extra argument {arg}"));
                }
                result = Some(PathBuf::from(&arg));
            }
        }
        i += 1;
    }
    let result = result.ok_or_else(|| "missing <result.json>".to_string())?;
    if spikes.is_none() && probes.is_none() {
        return Err("export needs --spikes and/or --probes".into());
    }
    Ok(CliCommand::Export(ExportArgs { result, spikes, probes }))
}

fn parse_run_like(args: &[String], sweep: bool) -> Result<CliCommand, String> {
    let mut csv: Option<PathBuf> = None;
    let mut results_dir: Option<PathBuf> = None;
    let mut jobs: usize = 1;
    let mut input: Option<PathBuf> = None;
    let mut steps: Option<u64> = None;
    let mut out: Option<PathBuf> = None;
    let mut a = CliArgs {
        input: PathBuf::new(),
        steps: 0,
        out: PathBuf::new(),
        engine_program: None,
        engine_args: Vec::new(),
        engine_cwd: None,
        codegen: None,
        startup_timeout_s: 120,
        chunk: 1000,
        checkpoint_every: 10_000,
        max_restarts: 3,
        max_rss_mb: None,
        mock: false,
        quiet: false,
    };
    let mut i = 1;
    while i < args.len() {
        let arg = args[i].clone();
        match arg.as_str() {
            "--help" | "-h" => return Ok(CliCommand::Help),
            "--version" | "-V" => return Ok(CliCommand::Version),
            "--steps" if !sweep => steps = Some(num(value(args, &mut i, "--steps")?, "--steps")?),
            "--csv" if sweep => csv = Some(PathBuf::from(value(args, &mut i, "--csv")?)),
            "--results-dir" if sweep => results_dir = Some(PathBuf::from(value(args, &mut i, "--results-dir")?)),
            "--jobs" if sweep => jobs = num(value(args, &mut i, "--jobs")?, "--jobs")?,
            "--out" => out = Some(PathBuf::from(value(args, &mut i, "--out")?)),
            "--engine-program" => a.engine_program = Some(value(args, &mut i, "--engine-program")?.to_string()),
            "--engine-arg" => a.engine_args.push(value(args, &mut i, "--engine-arg")?.to_string()),
            "--engine-cwd" => a.engine_cwd = Some(PathBuf::from(value(args, &mut i, "--engine-cwd")?)),
            "--codegen" => a.codegen = Some(PathBuf::from(value(args, &mut i, "--codegen")?)),
            "--startup-timeout-s" => a.startup_timeout_s = num(value(args, &mut i, "--startup-timeout-s")?, "--startup-timeout-s")?,
            "--chunk" => a.chunk = num(value(args, &mut i, "--chunk")?, "--chunk")?,
            "--checkpoint-every" => a.checkpoint_every = num(value(args, &mut i, "--checkpoint-every")?, "--checkpoint-every")?,
            "--max-restarts" => a.max_restarts = num(value(args, &mut i, "--max-restarts")?, "--max-restarts")?,
            "--max-rss-mb" => a.max_rss_mb = Some(num(value(args, &mut i, "--max-rss-mb")?, "--max-rss-mb")?),
            "--mock" => a.mock = true,
            "--quiet" => a.quiet = true,
            s if s.starts_with("--") || (s.starts_with('-') && s.len() > 1) => return Err(format!("unknown option {s}")),
            _ => {
                if input.is_some() {
                    return Err(format!("unexpected extra argument {arg}"));
                }
                input = Some(PathBuf::from(&arg));
            }
        }
        i += 1;
    }
    if a.chunk == 0 {
        return Err("--chunk must be > 0".into());
    }
    if sweep {
        a.input = input.ok_or_else(|| "missing <sweep.json>".to_string())?;
        a.out = out.ok_or_else(|| "missing --out".to_string())?;
        if jobs == 0 {
            return Err("--jobs must be > 0".into());
        }
        return Ok(CliCommand::Sweep(SweepArgs { args: a, csv, results_dir, jobs }));
    }
    a.input = input.ok_or_else(|| "missing <input.json>".to_string())?;
    let st = steps.ok_or_else(|| "missing --steps".to_string())?;
    if st == 0 {
        return Err("--steps must be > 0".into());
    }
    a.steps = st;
    a.out = out.ok_or_else(|| "missing --out".to_string())?;
    Ok(CliCommand::Run(a))
}

fn exit_code_for(e: &HostError) -> i32 {
    if e.is_startup() {
        EXIT_STARTUP
    } else {
        EXIT_RUNTIME
    }
}

/// Spawns (or mocks) the engine described by the run/sweep options and waits until it is ready.
fn make_client(a: &CliArgs) -> Result<Box<dyn EngineClient>, HostError> {
    if a.mock {
        return Ok(Box::new(MockEngine::new(MockConfig::default())));
    }
    let mut engine = EngineCommand {
        program: a
            .engine_program
            .clone()
            .or_else(|| std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "julia".to_string()),
        args: if a.engine_args.is_empty() {
            vec!["--startup-file=no".into(), "--project=engine-julia".into(), "engine-julia/src/main.jl".into()]
        } else {
            a.engine_args.clone()
        },
        cwd: a.engine_cwd.clone(),
        env: Vec::new(),
    };
    if let Some(p) = a.codegen.clone().or_else(codegen_path) {
        engine = engine.with_codegen(p);
    }
    let mut cfg = HostConfig::new(engine);
    cfg.startup_timeout = Duration::from_secs(a.startup_timeout_s);
    cfg.restart.max_restarts = a.max_restarts;
    cfg.limits.max_rss_mb = a.max_rss_mb;
    let wait = cfg.startup_timeout + cfg.connect_timeout + cfg.handshake_timeout + Duration::from_secs(5);
    let mut c = ProcessClient::spawn(cfg);
    if let Err(e) = c.wait_ready(wait) {
        let _ = c.shutdown();
        return Err(e);
    }
    Ok(Box::new(c))
}

/// Writes `<path>.tmp`, then renames it to `path`.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut tmp = path.to_path_buf().into_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot write {}: {e}", path.display())
    })
}

fn log_line(prefix: &str, ev: &HostEvent) {
    match ev {
        HostEvent::Log { stream, line } => {
            let s = if *stream == LogStream::Stdout { "stdout" } else { "stderr" };
            eprintln!("{prefix}[engine {s}] {line}");
        }
        HostEvent::Warning(w) => eprintln!("{prefix}[host] warning: {w}"),
        HostEvent::EngineLost(e) => eprintln!("{prefix}[host] engine lost: {e}"),
        HostEvent::Restarted { attempt, resumed_step, .. } => {
            eprintln!("{prefix}[host] engine restarted (attempt {attempt}), resumed at step {resumed_step}")
        }
        _ => {}
    }
}

fn main_sweep(s: SweepArgs) -> i32 {
    let a = &s.args;
    let spec: SweepSpec = match std::fs::read(&a.input)
        .map_err(|e| format!("cannot read {}: {e}", a.input.display()))
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| format!("cannot parse {}: {e}", a.input.display())))
    {
        Ok(sp) => sp,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    };
    if let Err(e) = expand(&spec) {
        eprintln!("error: invalid sweep: {e}");
        return EXIT_INPUT;
    }
    let opts = SweepOptions {
        run: RunOptions { steps: 0, chunk: a.chunk, checkpoint_every: a.checkpoint_every, restart_wait: Duration::from_secs(600) },
        jobs: s.jobs,
    };
    let quiet = a.quiet;
    let factory = || make_client(a);
    let on_event = |i: usize, ev: &HostEvent| {
        if !quiet {
            log_line(&format!("[point {i}] "), ev);
        }
    };
    let mut result = match run_sweep(&spec, &opts, &factory, &on_event) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: invalid sweep: {e}");
            return EXIT_INPUT;
        }
    };
    if let Some(dir) = &s.results_dir {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("error: cannot create {}: {e}", dir.display());
            return EXIT_INPUT;
        }
        for p in &result.points {
            if let Some(r) = &p.result {
                if let Err(e) = write_atomic(&dir.join(format!("point_{:04}.json", p.index)), &r.to_json_bytes()) {
                    eprintln!("error: {e}");
                    return EXIT_INPUT;
                }
            }
        }
    }
    for p in &mut result.points {
        p.result = None;
        if let Some(e) = &p.error {
            eprintln!("[point {}] error: {e}", p.index);
        }
    }
    if let Err(e) = write_atomic(&a.out, &result.to_json_bytes()) {
        eprintln!("error: {e}");
        return EXIT_INPUT;
    }
    if let Some(csv) = &s.csv {
        if let Err(e) = write_atomic(csv, sweep_summary_csv(&result, &spec.input).as_bytes()) {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    }
    let failed = result.failed_points();
    println!("ok points={} failed={failed}", result.points.len());
    if failed > 0 {
        EXIT_RUNTIME
    } else {
        EXIT_OK
    }
}

fn main_export(x: ExportArgs) -> i32 {
    let r: RunResult = match std::fs::read(&x.result)
        .map_err(|e| format!("cannot read {}: {e}", x.result.display()))
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| format!("cannot parse {}: {e}", x.result.display())))
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    };
    let outputs = [(x.spikes.as_ref(), spikes_to_csv as fn(&RunResult) -> String), (x.probes.as_ref(), probes_to_csv)];
    for (path, f) in outputs {
        let Some(p) = path else { continue };
        if let Err(e) = write_atomic(p, f(&r).as_bytes()) {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    }
    println!("ok spikes={} probes={}", r.total_spikes, r.probes.len());
    EXIT_OK
}

/// Full program; returns the exit code.
pub fn main_with_args(argv: Vec<String>) -> i32 {
    let rest = argv.get(1..).unwrap_or(&[]);
    let a = match parse_args(rest) {
        Ok(CliCommand::Help) => {
            print!("{USAGE}");
            return EXIT_OK;
        }
        Ok(CliCommand::Version) => {
            println!("bionet-cli {} (protocol {})", env!("CARGO_PKG_VERSION"), bionet_proto::PROTOCOL_VERSION);
            return EXIT_OK;
        }
        Ok(CliCommand::Run(a)) => a,
        Ok(CliCommand::Sweep(s)) => return main_sweep(s),
        Ok(CliCommand::Export(x)) => return main_export(x),
        Err(m) => {
            eprintln!("error: {m}");
            eprint!("{USAGE}");
            return EXIT_USAGE;
        }
    };
    let bytes = match std::fs::read(&a.input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", a.input.display());
            return EXIT_INPUT;
        }
    };
    let input: RunInput = match serde_json::from_slice(&bytes) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: cannot parse {}: {e}", a.input.display());
            return EXIT_INPUT;
        }
    };
    if let Err(e) = input.validate() {
        eprintln!("error: invalid input: {e}");
        return EXIT_INPUT;
    }

    let mut client = match make_client(&a) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return exit_code_for(&e);
        }
    };

    let quiet = a.quiet;
    let mut log = move |ev: &HostEvent| {
        if !quiet {
            log_line("", ev);
        }
    };
    let opts = RunOptions {
        steps: a.steps,
        chunk: a.chunk,
        checkpoint_every: a.checkpoint_every,
        restart_wait: Duration::from_secs(600),
    };
    let result = match run_headless(client.as_mut(), &input, &opts, &mut log) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            let _ = client.shutdown();
            return match e {
                RunError::Input(_) | RunError::Output(_) => EXIT_INPUT,
                RunError::Host(h) => exit_code_for(&h),
            };
        }
    };

    if let Err(e) = write_atomic(&a.out, &result.to_json_bytes()) {
        eprintln!("error: {e}");
        let _ = client.shutdown();
        return EXIT_INPUT;
    }
    let _ = client.shutdown();
    println!(
        "ok steps={} spikes={} restarts={} content_hash={}",
        result.steps, result.total_spikes, result.restarts, result.content_hash
    );
    EXIT_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn parse_full() {
        let c = parse_args(&v(
            "run in.json --steps 300 --out r.json --engine-program /x --engine-arg a --engine-arg b --codegen /cg --chunk 50 --checkpoint-every 100 --max-restarts 1 --max-rss-mb 64 --quiet",
        ))
        .unwrap();
        let CliCommand::Run(a) = c else { panic!() };
        assert_eq!(a.input, PathBuf::from("in.json"));
        assert_eq!(a.steps, 300);
        assert_eq!(a.out, PathBuf::from("r.json"));
        assert_eq!(a.engine_program.as_deref(), Some("/x"));
        assert_eq!(a.engine_args, ["a", "b"]);
        assert_eq!((a.chunk, a.checkpoint_every, a.max_restarts, a.max_rss_mb), (50, 100, 1, Some(64)));
        assert_eq!(a.codegen, Some(PathBuf::from("/cg")));
        assert!(a.quiet && !a.mock);
        assert_eq!((a.startup_timeout_s, a.engine_cwd), (120, None));
    }

    #[test]
    fn parse_errors() {
        assert!(parse_args(&v("run in.json --out r.json")).unwrap_err().contains("--steps"));
        assert!(parse_args(&v("run in.json --steps 1 --out r.json --codegen")).unwrap_err().contains("--codegen"));
        assert!(parse_args(&v("run in.json --steps 0 --out r.json")).is_err());
        assert!(parse_args(&v("run in.json --steps x --out r.json")).unwrap_err().contains("--steps"));
        assert!(parse_args(&v("run in.json --steps 1 --out r.json --frobnicate")).unwrap_err().contains("--frobnicate"));
        assert!(parse_args(&v("run a.json b.json --steps 1 --out r.json")).is_err());
        let CliCommand::Run(d) = parse_args(&v("run in.json --steps 1 --out r.json")).unwrap() else { panic!() };
        assert_eq!(d.codegen, None);
        assert_eq!(parse_args(&v("--help")).unwrap(), CliCommand::Help);
        assert_eq!(parse_args(&v("--version")).unwrap(), CliCommand::Version);
    }

    #[test]
    fn parse_sweep_and_export() {
        let CliCommand::Sweep(sw) = parse_args(&v("sweep s.json --out o.json --csv o.csv --results-dir d --jobs 4 --mock --chunk 10")).unwrap() else {
            panic!()
        };
        assert_eq!(sw.args.input, PathBuf::from("s.json"));
        assert_eq!(sw.args.out, PathBuf::from("o.json"));
        assert_eq!((sw.csv, sw.results_dir, sw.jobs), (Some(PathBuf::from("o.csv")), Some(PathBuf::from("d")), 4));
        assert!(sw.args.mock);
        assert_eq!(sw.args.chunk, 10);
        assert!(parse_args(&v("sweep s.json --out o.json --steps 5")).unwrap_err().contains("--steps"));
        assert!(parse_args(&v("sweep s.json --out o.json --jobs 0")).unwrap_err().contains("--jobs"));
        assert!(parse_args(&v("sweep s.json")).unwrap_err().contains("--out"));
        assert!(parse_args(&v("run in.json --steps 1 --out r.json --jobs 2")).unwrap_err().contains("--jobs"));
        let CliCommand::Export(x) = parse_args(&v("export r.json --spikes s.csv")).unwrap() else { panic!() };
        assert_eq!((x.result, x.spikes, x.probes), (PathBuf::from("r.json"), Some(PathBuf::from("s.csv")), None));
        assert!(parse_args(&v("export r.json")).unwrap_err().contains("--spikes"));
        assert!(parse_args(&v("export --probes p.csv")).unwrap_err().contains("result"));
    }
}
