use crate::fixtures;
use bionet_codegen_julia::{generate, GenOpts};

fn check(name: &str, ir: bionet_core::ir::ComponentIr) {
    let gm = generate(&ir, &GenOpts::default()).expect("generate");
    let path = format!("{}/tests/golden/{}.jl", env!("CARGO_MANIFEST_DIR"), name);
    let want = std::fs::read_to_string(&path).expect("read golden").replace("\r\n", "\n").replace("{{HASH}}", &gm.hash);
    if want != gm.source {
        let w: Vec<&str> = want.lines().collect();
        let g: Vec<&str> = gm.source.lines().collect();
        for i in 0..w.len().max(g.len()) {
            let (a, b) = (w.get(i).copied().unwrap_or("<eof>"), g.get(i).copied().unwrap_or("<eof>"));
            if a != b {
                eprintln!("first difference at line {}:\n  expected: {a:?}\n  actual:   {b:?}", i + 1);
                break;
            }
        }
        panic!("golden mismatch for {name}");
    }
}

#[test]
fn golden_lif() {
    check("lif", fixtures::lif());
}

#[test]
fn golden_exp_cond() {
    check("exp_cond", fixtures::exp_cond());
}

#[test]
fn golden_rng_events() {
    check("rng_events", fixtures::rng_events());
}

#[test]
fn golden_noisy_lif() {
    check("noisy_lif", fixtures::noisy_lif());
}

#[test]
fn golden_stdp_add() {
    check("stdp_add", fixtures::stdp_add());
}

#[test]
fn golden_stdp_curr() {
    check("stdp_curr", fixtures::stdp_curr());
}
