use crate::fixtures::{exp_cond, izh, lif, noisy_lif, rng_events, stdp_add, stdp_curr};
use bionet_codegen_julia::{generate, GenOpts};
use bionet_core::ir::{ComponentIr, Solver};

fn src(ir: &ComponentIr, s: Option<Solver>) -> String {
    generate(ir, &GenOpts { solver_override: s, param_overrides: vec![] }).expect("generate").source
}

#[test]
fn emit_fixture_files() {
    let Ok(dir) = std::env::var("BIONET_CODEGEN_OUT") else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let w = |name: &str, text: String| std::fs::write(format!("{dir}/{name}"), text).unwrap();
    w("lif_exact_linear.jl", src(&lif(), Some(Solver::ExactLinear)));
    w("lif_exp_euler.jl", src(&lif(), Some(Solver::ExpEuler)));
    w("lif_euler.jl", src(&lif(), Some(Solver::Euler)));
    w("lif_rk4.jl", src(&lif(), Some(Solver::Rk4)));
    w("exp_cond.jl", src(&exp_cond(), None));
    w("izh_rk4.jl", src(&izh(), Some(Solver::Rk4)));
    w("izh_euler.jl", src(&izh(), Some(Solver::Euler)));
    w("izh_exp_euler.jl", src(&izh(), Some(Solver::ExpEuler)));
    w("lif.ir.json", serde_json::to_string(&lif()).unwrap());
    w("exp_cond.ir.json", serde_json::to_string(&exp_cond()).unwrap());
    w("izh.ir.json", serde_json::to_string(&izh()).unwrap());
    w("rng_events.jl", src(&rng_events(), None));
    w("noisy_lif.jl", src(&noisy_lif(), None));
    w("noisy_lif_rk4.jl", src(&noisy_lif(), Some(Solver::Rk4)));
    w("stdp_add.jl", src(&stdp_add(), None));
    w("stdp_curr.jl", src(&stdp_curr(), None));
    w("stdp_add.ir.json", serde_json::to_string(&stdp_add()).unwrap());
    w("stdp_curr.ir.json", serde_json::to_string(&stdp_curr()).unwrap());
}
