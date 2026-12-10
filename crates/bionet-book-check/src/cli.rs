//! Command line and the top-level loop: discover, plan, run on one engine, check, report.
use crate::checks::{check_expected, evaluate_all, Ctx, Status};
use crate::library::{book_lesson_dirs, example_dirs, find_root, Library};
use crate::lessons::run_lesson;
use crate::plan::{missing_components, plan_example};
use crate::report::{ExampleResult, Report, RunSummary};
use crate::schema::ExampleJson;
use crate::session::Session;
use bionet_doc::Document;
use bionet_host::{codegen_path, EngineClient, EngineCommand, HostConfig, ProcessClient};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const EXIT_OK: i32 = 0;
pub const EXIT_FAILED: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_INPUT: i32 = 3;
pub const EXIT_STARTUP: i32 = 4;

pub const USAGE: &str = "USAGE:
  bionet-book-check [options]
Runs every book example (examples/*/example.json with a \"book\" key) and every book lesson
(lessons/1N_book_* and lessons with \"engine\": \"julia\") on the Julia engine and evaluates their
checks (docs/plans/l-harness.md; lessons are run with Lesson::run_plan and graded with check_with).
OPTIONS:
  --root DIR              repository root (default: nearest ancestor with components/ and examples/)
  --only SLUG             only this example or lesson directory (repeatable)
  --all                   also run the examples without book fields (their v1 expected block)
  --no-lessons            skip lessons
  --report PATH           write the JSON report (bionet-book-report/0) here
  --engine-program P      default: $BIONET_JULIA or \"julia\"
  --engine-arg A          repeatable; replaces the default engine arguments
                          (--startup-file=no --project=engine-julia engine-julia/src/main.jl)
  --codegen PATH          codegen CLI for the engine (default: $BIONET_CODEGEN_JULIA, else next to this binary)
  --chunk N               steps per Step command (default 1000)
  --startup-timeout-s S   default 300
  --quiet                 do not forward engine logs
EXIT CODES: 0 all checks pass or are skipped, 1 a check or example failed, 2 usage, 3 input, 4 engine startup
";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args {
    pub root: Option<PathBuf>,
    pub only: Vec<String>,
    pub all: bool,
    pub no_lessons: bool,
    pub report: Option<PathBuf>,
    pub engine_program: Option<String>,
    pub engine_args: Vec<String>,
    pub codegen: Option<PathBuf>,
    pub chunk: u32,
    pub startup_timeout_s: u64,
    pub quiet: bool,
    pub help: bool,
}

pub fn parse_args(a: &[String]) -> Result<Args, String> {
    let mut o = Args { chunk: 1000, startup_timeout_s: 300, ..Default::default() };
    let mut i = 0;
    let val = |i: &mut usize, f: &str| -> Result<String, String> {
        *i += 1;
        a.get(*i).cloned().ok_or_else(|| format!("{f} needs a value"))
    };
    while i < a.len() {
        match a[i].as_str() {
            "--help" | "-h" => o.help = true,
            "--root" => o.root = Some(val(&mut i, "--root")?.into()),
            "--only" => o.only.push(val(&mut i, "--only")?),
            "--all" => o.all = true,
            "--no-lessons" => o.no_lessons = true,
            "--report" => o.report = Some(val(&mut i, "--report")?.into()),
            "--engine-program" => o.engine_program = Some(val(&mut i, "--engine-program")?),
            "--engine-arg" => o.engine_args.push(val(&mut i, "--engine-arg")?),
            "--codegen" => o.codegen = Some(val(&mut i, "--codegen")?.into()),
            "--chunk" => o.chunk = val(&mut i, "--chunk")?.parse().map_err(|_| "bad --chunk".to_string())?,
            "--startup-timeout-s" => o.startup_timeout_s = val(&mut i, "--startup-timeout-s")?.parse().map_err(|_| "bad --startup-timeout-s".to_string())?,
            "--quiet" => o.quiet = true,
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if o.chunk == 0 {
        return Err("--chunk must be > 0".into());
    }
    Ok(o)
}

fn spawn_engine(a: &Args, root: &Path) -> Result<ProcessClient, (i32, String)> {
    let mut engine = EngineCommand {
        program: a.engine_program.clone().or_else(|| std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty())).unwrap_or_else(|| "julia".into()),
        args: if a.engine_args.is_empty() {
            vec!["--startup-file=no".into(), "--project=engine-julia".into(), "engine-julia/src/main.jl".into()]
        } else {
            a.engine_args.clone()
        },
        cwd: Some(root.to_path_buf()),
        env: vec![],
    };
    if let Some(p) = a.codegen.clone().or_else(codegen_path) {
        engine = engine.with_codegen(p);
    }
    let mut cfg = HostConfig::new(engine);
    cfg.startup_timeout = Duration::from_secs(a.startup_timeout_s);
    cfg.load_component_timeout = Duration::from_secs(300);
    let wait = cfg.startup_timeout + cfg.connect_timeout + cfg.handshake_timeout + Duration::from_secs(5);
    let mut c = ProcessClient::spawn(cfg);
    match c.wait_ready(wait) {
        Ok(_) => Ok(c),
        Err(e) => {
            let _ = c.shutdown();
            Err((EXIT_STARTUP, format!("engine startup failed: {e}")))
        }
    }
}

/// Loads, plans, runs and checks one example.
pub fn run_example(root: &Path, slug: &str, lib: &Library, session: &mut Session, include_legacy: bool) -> Option<ExampleResult> {
    let dir = root.join("examples").join(slug);
    let meta_text = std::fs::read_to_string(dir.join("example.json")).ok()?;
    let mut res = ExampleResult {
        slug: slug.into(),
        book: false,
        status: Status::Error,
        message: String::new(),
        items: vec![],
        figures: vec![],
        pages: vec![],
        runs: vec![],
        checks: vec![],
        expected: vec![],
    };
    let ex = match ExampleJson::parse(&meta_text) {
        Ok(e) => e,
        Err(e) => {
            // a book example with a schema error must be reported, a legacy one only with --all
            res.book = meta_text.contains("\"book\"");
            res.message = e;
            return (res.book || include_legacy).then_some(res);
        }
    };
    res.book = ex.book.is_some();
    if !res.book && !include_legacy {
        return None;
    }
    if let Some(b) = &ex.book {
        res.items = b.items.clone();
        res.figures = b.figures.clone();
        res.pages = b.pages.clone();
    }
    let doc = match std::fs::read_to_string(dir.join("network.json")).map_err(|e| e.to_string()).and_then(|t| Document::from_json(&t).map_err(|e| format!("{e:?}"))) {
        Ok(d) => d,
        Err(e) => {
            res.message = format!("network.json: {e}");
            return Some(res);
        }
    };
    let missing = missing_components(&doc, lib);
    if !missing.is_empty() {
        res.message = format!("missing components: {}", missing.join(", "));
        return Some(res);
    }
    let plans = match plan_example(&doc, &ex, lib) {
        Ok(p) => p,
        Err(e) => {
            res.message = e;
            return Some(res);
        }
    };
    let mut runs = Vec::new();
    for (i, p) in plans.iter().enumerate() {
        match session.run(p) {
            Ok(d) => {
                res.runs.push(RunSummary {
                    index: i,
                    label: d.label.clone(),
                    dt_ms: d.dt_ms,
                    steps: d.steps_planned,
                    steps_done: d.steps_done,
                    wall_ms: d.wall_ms,
                    error: d.error.as_ref().map(|(c, m)| format!("{c}: {m}")),
                    warnings: d.warnings.clone(),
                });
                runs.push(d);
            }
            Err(e) => {
                res.message = format!("run {} ({}): {e}", i, p.label);
                return Some(res);
            }
        }
    }
    let ctx = Ctx { plans: &plans, runs: &runs, root };
    res.checks = evaluate_all(&ctx, &ex.book_checks, &res.items);
    if let (Some(exp), Some(r0)) = (&ex.expected, runs.first()) {
        res.expected = check_expected(exp, r0);
    }
    res.status = Status::Pass; // provisional; finish() decides
    Some(res.finish())
}

pub fn main_with_args(argv: Vec<String>) -> i32 {
    let a = match parse_args(argv.get(1..).unwrap_or(&[])) {
        Ok(a) if a.help => {
            print!("{USAGE}");
            return EXIT_OK;
        }
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return EXIT_USAGE;
        }
    };
    let root = match find_root(a.root.clone()).and_then(|r| r.canonicalize().map_err(|e| format!("{}: {e}", r.display()))) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    };
    let t0 = Instant::now();
    let lib = match Library::load(&root) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    };
    for (f, d) in &lib.failed {
        eprintln!("warning: components/{f} does not compile:\n{d}");
    }
    let wanted = |s: &str| a.only.is_empty() || a.only.iter().any(|o| o == s);
    let slugs: Vec<String> = match example_dirs(&root) {
        Ok(v) => v.into_iter().filter(|s| wanted(s)).collect(),
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_INPUT;
        }
    };
    let lessons: Vec<String> = if a.no_lessons { vec![] } else { book_lesson_dirs(&root).unwrap_or_default().into_iter().filter(|s| wanted(s)).collect() };

    let mut client = match spawn_engine(&a, &root) {
        Ok(c) => c,
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            return code;
        }
    };
    let info = client.engine_info();
    let quiet = a.quiet;
    let mut examples = Vec::new();
    let mut lesson_results = Vec::new();
    {
        let mut session = Session::new(&mut client, a.chunk);
        for s in &slugs {
            if let Some(r) = run_example(&root, s, &lib, &mut session, a.all) {
                if !quiet {
                    eprintln!("[book-check] {:?} {}", r.status, r.slug);
                }
                examples.push(r);
            }
        }
        for d in &lessons {
            let r = run_lesson(&root, d, &lib, &mut session);
            if !quiet {
                eprintln!("[book-check] {:?} lesson {}", r.status, r.dir);
            }
            lesson_results.push(r);
        }
    }
    let _ = client.shutdown();
    let (engine, version) = info.map(|i| (i.engine, i.engine_version)).unwrap_or_default();
    let report = Report::new(engine, version, root.display().to_string(), examples, lesson_results, t0.elapsed().as_secs_f64() * 1e3);
    print!("{}", report.human());
    if let Some(p) = &a.report {
        let text = serde_json::to_string_pretty(&report).unwrap_or_default() + "\n";
        if let Err(e) = std::fs::write(p, text) {
            eprintln!("error: cannot write {}: {e}", p.display());
            return EXIT_INPUT;
        }
    }
    if report.ok() {
        EXIT_OK
    } else {
        EXIT_FAILED
    }
}
