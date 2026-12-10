use bionet_codegen_julia::{generate, GenOpts};
use bionet_core::ir::{ComponentIr, Solver};
use std::io::{Read, Write};

const USAGE: &str = "usage: bionet-codegen-julia [--solver exact_linear|exp_euler|euler|rk4] [--override NAME=VALUE]...\n  stdin: one ComponentIr JSON object; stdout: one JSON line (GeneratedModule or {\"error\":{...}})";

fn finish(line: String, code: i32) -> ! {
    let mut out = std::io::stdout();
    let _ = out.write_all(line.as_bytes());
    let _ = out.write_all(b"\n");
    let _ = out.flush();
    std::process::exit(code);
}

fn bad_input(msg: &str) -> ! {
    finish(serde_json::json!({"error": {"code": "BadInput", "message": msg}}).to_string(), 3)
}

fn parse_args() -> GenOpts {
    let mut opts = GenOpts::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--help" => finish(USAGE.to_string(), 0),
            "--solver" => {
                let Some(v) = args.next() else { bad_input("--solver needs a value") };
                opts.solver_override = Some(match v.as_str() {
                    "exact_linear" => Solver::ExactLinear,
                    "exp_euler" => Solver::ExpEuler,
                    "euler" => Solver::Euler,
                    "rk4" => Solver::Rk4,
                    other => bad_input(&format!("unknown solver `{other}`")),
                });
            }
            "--override" => {
                let Some(v) = args.next() else { bad_input("--override needs NAME=VALUE") };
                let Some((name, val)) = v.split_once('=') else { bad_input("--override needs NAME=VALUE") };
                let Ok(x) = val.parse::<f64>() else { bad_input(&format!("bad override value `{val}`")) };
                opts.param_overrides.push((name.to_string(), x));
            }
            other => bad_input(&format!("unknown argument `{other}`")),
        }
    }
    opts
}

fn main() {
    let opts = parse_args();
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        bad_input("stdin is not valid UTF-8");
    }
    let ir: ComponentIr = match serde_json::from_str(&text) {
        Ok(ir) => ir,
        Err(e) => bad_input(&format!("invalid ComponentIr JSON: {e}")),
    };
    match generate(&ir, &opts) {
        Ok(gm) => finish(serde_json::to_string(&gm).unwrap_or_default(), 0),
        Err(e) => finish(serde_json::json!({"error": {"code": e.code(), "message": e.to_string()}}).to_string(), 1),
    }
}
