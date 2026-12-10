//! Scripted fake engine process (test helper; installers must not ship `bionet-fake-engine`).
use crate::synth::{SynthCore, SYNTH_RATE_HZ};
use bionet_proto::{Command, Event};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FakeScenario {
    Normal,
    VersionMismatch,
    NoListen,
    ExitBeforeListen,
    MalformedListen,
    GarbageOnHello,
    CrashOnStepOnce,
    HangOnStepOnce,
    HangDuringRunOnce,
    BadJsonOnce,
    HugeLineOnce,
    ErrorOnBuild,
    AlwaysCrash,
    IgnoreShutdown,
    IdleExitOnce,
    AllocOnce,
}

const ALL: [FakeScenario; 16] = [
    FakeScenario::Normal,
    FakeScenario::VersionMismatch,
    FakeScenario::NoListen,
    FakeScenario::ExitBeforeListen,
    FakeScenario::MalformedListen,
    FakeScenario::GarbageOnHello,
    FakeScenario::CrashOnStepOnce,
    FakeScenario::HangOnStepOnce,
    FakeScenario::HangDuringRunOnce,
    FakeScenario::BadJsonOnce,
    FakeScenario::HugeLineOnce,
    FakeScenario::ErrorOnBuild,
    FakeScenario::AlwaysCrash,
    FakeScenario::IgnoreShutdown,
    FakeScenario::IdleExitOnce,
    FakeScenario::AllocOnce,
];

impl FakeScenario {
    pub fn parse(s: &str) -> Option<Self> {
        ALL.iter().copied().find(|sc| sc.name() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            FakeScenario::Normal => "normal",
            FakeScenario::VersionMismatch => "version-mismatch",
            FakeScenario::NoListen => "no-listen",
            FakeScenario::ExitBeforeListen => "exit-before-listen",
            FakeScenario::MalformedListen => "malformed-listen",
            FakeScenario::GarbageOnHello => "garbage-on-hello",
            FakeScenario::CrashOnStepOnce => "crash-on-step-once",
            FakeScenario::HangOnStepOnce => "hang-on-step-once",
            FakeScenario::HangDuringRunOnce => "hang-during-run-once",
            FakeScenario::BadJsonOnce => "bad-json-once",
            FakeScenario::HugeLineOnce => "huge-line-once",
            FakeScenario::ErrorOnBuild => "error-on-build",
            FakeScenario::AlwaysCrash => "always-crash",
            FakeScenario::IgnoreShutdown => "ignore-shutdown",
            FakeScenario::IdleExitOnce => "idle-exit-once",
            FakeScenario::AllocOnce => "alloc-once",
        }
    }
}

#[derive(Clone, Debug)]
pub struct FakeArgs {
    pub scenario: FakeScenario,
    pub state_dir: Option<PathBuf>,
    pub crash_at: u64,
    pub bad_lines: u32,
    pub alloc_mb: u64,
}

/// `args` excludes argv[0]: scenario first, then flags.
pub fn parse_fake_args(args: &[String]) -> Result<FakeArgs, String> {
    let first = args.first().ok_or_else(|| "missing scenario".to_string())?;
    let scenario = FakeScenario::parse(first).ok_or_else(|| format!("unknown scenario {first}"))?;
    let mut out = FakeArgs { scenario, state_dir: None, crash_at: 150, bad_lines: 1, alloc_mb: 512 };
    let mut i = 1;
    while i < args.len() {
        let flag = args[i].as_str();
        let val = args.get(i + 1).ok_or_else(|| format!("{flag} needs a value"))?;
        match flag {
            "--state-dir" => out.state_dir = Some(PathBuf::from(val)),
            "--crash-at" => out.crash_at = val.parse().map_err(|_| format!("bad value for {flag}"))?,
            "--bad-lines" => out.bad_lines = val.parse().map_err(|_| format!("bad value for {flag}"))?,
            "--alloc-mb" => out.alloc_mb = val.parse().map_err(|_| format!("bad value for {flag}"))?,
            _ => return Err(format!("unknown option {flag}")),
        }
        i += 2;
    }
    Ok(out)
}

fn sleep_forever() {
    std::thread::sleep(Duration::from_secs(600));
}

fn bump_launches(dir: &Path) -> u32 {
    let path = dir.join("launches");
    let n: u32 = std::fs::read_to_string(&path).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let _ = std::fs::write(&path, (n + 1).to_string());
    n + 1
}

fn log_command(dir: &Option<PathBuf>, launch: u32, cmd: &Command) {
    let Some(dir) = dir else { return };
    let detail = match cmd {
        Command::LoadComponent(ir) => format!(" {}", ir.id),
        Command::Step { steps } => format!(" {steps}"),
        Command::Seek { step } => format!(" {step}"),
        _ => String::new(),
    };
    let name = crate::wire::command_name(cmd);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("cmds.log")) {
        let _ = writeln!(f, "{launch} {name}{detail}");
    }
}

fn ev_line(ev: &Event) -> Vec<u8> {
    let mut v = serde_json::to_vec(ev).unwrap_or_default();
    v.push(b'\n');
    v
}

enum Msg {
    Cmd(Box<Command>),
    Bad(String),
    Eof,
}

fn stats_event() -> Event {
    Event::Stats { ns_per_neuron_step: 1.0, ns_per_syn_event: 1.0, realtime_factor: 1.0 }
}

fn write_all(w: &mut TcpStream, bytes: &[u8]) -> bool {
    w.write_all(bytes).and_then(|_| w.flush()).is_ok()
}

/// Returns the process exit code (bin calls std::process::exit with it).
pub fn main_with_args(argv: Vec<String>) -> i32 {
    let args = match parse_fake_args(argv.get(1..).unwrap_or(&[])) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("bionet-fake-engine: {e}");
            eprintln!("usage: bionet-fake-engine <scenario> [--state-dir D] [--crash-at N] [--bad-lines N] [--alloc-mb N]");
            return 2;
        }
    };
    let launch = args.state_dir.as_deref().map(bump_launches).unwrap_or(1);
    if let Some(dir) = args.state_dir.as_deref() {
        // lets tests check what BIONET_CODEGEN_JULIA the host passed (empty file if unset)
        let _ = std::fs::write(dir.join("codegen_env"), std::env::var("BIONET_CODEGEN_JULIA").unwrap_or_default());
    }
    let first = launch == 1;
    let sc = args.scenario;

    println!("fake engine starting");
    let _ = std::io::stdout().flush();
    match sc {
        FakeScenario::NoListen => {
            sleep_forever();
            return 0;
        }
        FakeScenario::ExitBeforeListen => {
            eprintln!("boom");
            return 3;
        }
        FakeScenario::MalformedListen => {
            println!("LISTENING notaport");
            let _ = std::io::stdout().flush();
            sleep_forever();
            return 0;
        }
        _ => {}
    }
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(e) => {
            eprintln!("bind failed: {e}");
            return 1;
        }
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    println!("LISTENING {port}");
    let _ = std::io::stdout().flush();

    // Lifeline: exit when the host closes our stdin.
    std::thread::spawn(|| {
        let mut sink = [0u8; 256];
        let mut stdin = std::io::stdin();
        while matches!(stdin.read(&mut sink), Ok(n) if n > 0) {}
        std::process::exit(0);
    });

    let (stream, _) = match listener.accept() {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let _ = stream.set_nodelay(true);
    let Ok(reader_stream) = stream.try_clone() else { return 1 };
    let mut out = stream;
    let (tx, rx) = mpsc::channel::<Msg>();
    std::thread::spawn(move || {
        let rd = BufReader::new(reader_stream);
        for line in rd.lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let m = match serde_json::from_str::<Command>(&line) {
                Ok(c) => Msg::Cmd(Box::new(c)),
                Err(e) => Msg::Bad(e.to_string()),
            };
            if tx.send(m).is_err() {
                return;
            }
        }
        let _ = tx.send(Msg::Eof);
    });

    let mut core = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
    let mut _keep: Option<Vec<u8>> = None;
    loop {
        match rx.recv_timeout(Duration::from_millis(10)) {
            Ok(Msg::Eof) | Err(mpsc::RecvTimeoutError::Disconnected) => return 0,
            Ok(Msg::Bad(e)) => {
                let ev = Event::Error { code: "bad_command".into(), message: e };
                if !write_all(&mut out, &ev_line(&ev)) {
                    return 0;
                }
            }
            Ok(Msg::Cmd(cmd)) => {
                let cmd = *cmd;
                log_command(&args.state_dir, launch, &cmd);
                if sc == FakeScenario::AlwaysCrash && !matches!(cmd, Command::Hello { .. }) {
                    std::process::exit(101);
                }
                let mut buf: Vec<u8> = Vec::new();
                match &cmd {
                    Command::Shutdown => {
                        if sc == FakeScenario::IgnoreShutdown {
                            continue;
                        }
                        return 0;
                    }
                    Command::Hello { .. } => match sc {
                        FakeScenario::VersionMismatch => buf.extend(ev_line(&Event::Ready {
                            protocol: 999,
                            engine: "fake".into(),
                            engine_version: "0.0.1".into(),
                        })),
                        FakeScenario::GarbageOnHello => buf.extend_from_slice(b"hello world\n"),
                        _ => {
                            for e in core.handle(&cmd) {
                                buf.extend(ev_line(&e));
                            }
                        }
                    },
                    Command::Step { steps } if first && sc == FakeScenario::CrashOnStepOnce => {
                        let mut crashed = false;
                        for _ in 0..*steps {
                            for e in core.handle(&Command::Step { steps: 1 }) {
                                if let Event::Frame { step, .. } = &e {
                                    buf.extend(ev_line(&e));
                                    if *step == args.crash_at {
                                        crashed = true;
                                    }
                                }
                            }
                            if crashed {
                                break;
                            }
                        }
                        if crashed {
                            let _ = write_all(&mut out, &buf);
                            std::process::exit(101);
                        }
                        buf.extend(ev_line(&stats_event()));
                    }
                    Command::Step { .. } if first && sc == FakeScenario::HangOnStepOnce => {
                        sleep_forever();
                        continue;
                    }
                    Command::Run { .. } if first && sc == FakeScenario::HangDuringRunOnce => {
                        sleep_forever();
                        continue;
                    }
                    Command::Build(_) if sc == FakeScenario::ErrorOnBuild => {
                        buf.extend(ev_line(&Event::Error { code: "build_failed".into(), message: "fake build failure".into() }));
                    }
                    other => {
                        if matches!(other, Command::Step { .. }) {
                            if first && sc == FakeScenario::BadJsonOnce {
                                for _ in 0..args.bad_lines {
                                    buf.extend_from_slice(b"{not json\n");
                                }
                            }
                            if first && sc == FakeScenario::HugeLineOnce {
                                buf.resize(buf.len() + 8192, b'x');
                                buf.push(b'\n');
                            }
                        }
                        for e in core.handle(other) {
                            buf.extend(ev_line(&e));
                        }
                    }
                }
                if !write_all(&mut out, &buf) {
                    return 0;
                }
                if matches!(cmd, Command::Hello { .. }) {
                    if first && sc == FakeScenario::IdleExitOnce {
                        std::thread::sleep(Duration::from_millis(300));
                        std::process::exit(102);
                    }
                    if first && sc == FakeScenario::AllocOnce {
                        let len = (args.alloc_mb as usize) << 20;
                        let mut v = vec![0u8; len];
                        let mut i = 0;
                        while i < len {
                            v[i] = 1;
                            i += 4096;
                        }
                        _keep = Some(std::hint::black_box(v));
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if core.is_running() {
                    let mut buf = Vec::new();
                    for e in core.tick(1) {
                        buf.extend(ev_line(&e));
                    }
                    if !write_all(&mut out, &buf) {
                        return 0;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_fake_args_cases() {
        let a = parse_fake_args(&v(&["normal"])).unwrap();
        assert_eq!(a.scenario, FakeScenario::Normal);
        assert_eq!((a.crash_at, a.bad_lines, a.alloc_mb), (150, 1, 512));
        assert!(a.state_dir.is_none());
        let a = parse_fake_args(&v(&["crash-on-step-once", "--state-dir", "/x", "--crash-at", "20"])).unwrap();
        assert_eq!(a.scenario, FakeScenario::CrashOnStepOnce);
        assert_eq!(a.state_dir, Some(PathBuf::from("/x")));
        assert_eq!(a.crash_at, 20);
        assert!(parse_fake_args(&v(&["nope"])).is_err());
        for sc in ALL {
            assert_eq!(FakeScenario::parse(sc.name()), Some(sc));
        }
    }
}
