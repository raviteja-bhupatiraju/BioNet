//! CONTRACT A1 (sin, cos, rand_*, idx, pop_size): emission shape and loader-contract delta.
use crate::fixtures::{exp_cond, izh, lif, noisy_lif, rng_events};
use bionet_codegen_julia::{generate, GenOpts};
use bionet_core::ir::Solver;

fn gen(ir: &bionet_core::ir::ComponentIr, solver: Option<Solver>) -> bionet_codegen_julia::GeneratedModule {
    generate(ir, &GenOpts { solver_override: solver, param_overrides: vec![] }).expect("generate")
}

fn has_line(src: &str, line: &str) {
    assert!(src.lines().any(|l| l == line), "missing line {line:?} in:\n{src}");
}

#[test]
fn modules_without_a1_names_have_no_ctx() {
    for ir in [lif(), exp_cond(), izh()] {
        let gm = gen(&ir, None);
        assert!(!gm.source.contains("HAS_CTX_ARGS"));
        assert!(!gm.source.contains("_rand_"));
        assert!(!gm.source.contains("nstep"));
        assert!(!gm.interface.has_ctx_args);
        let json = serde_json::to_string(&gm.interface).unwrap();
        assert!(!json.contains("has_ctx_args"), "{json}");
        // old JSON (without the field) still deserializes
        let back: bionet_codegen_julia::ModuleInterface = serde_json::from_str(&json).unwrap();
        assert_eq!(back, gm.interface);
    }
}

#[test]
fn ctx_modules_have_context_methods() {
    for ir in [rng_events(), noisy_lif()] {
        let gm = gen(&ir, None);
        let src = &gm.source;
        assert!(gm.interface.has_ctx_args);
        assert!(serde_json::to_string(&gm.interface).unwrap().contains("\"has_ctx_args\":true"));
        has_line(src, "const HAS_CTX_ARGS = true");
        has_line(src, "function init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, i0::Int, npop::Int)");
        has_line(src, "init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}) = init!(S, R, p, 0, size(S, 1))");
        has_line(src, "function step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)");
        has_line(src, "step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64) = step!(S, R, p, X, SPK, nspk, t, dt, 0, size(S, 1), _nstep(t, dt))");
        has_line(src, "function on_pre!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)");
        has_line(src, "on_post!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64) = on_post!(S, R, p, X, i, t, dt, 0, size(S, 1), _nstep(t, dt))");
        has_line(src, "on_input_spike!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, port::Int, i::Int, t::Float64, dt::Float64) = on_input_spike!(S, R, p, X, port, i, t, dt, 0, size(S, 1), _nstep(t, dt))");
        has_line(src, "    _ctxcheck(i0, N, npop)");
        has_line(src, "@inline _rand_shared(seed::Float64, site::Int, n::Int) = _u53(_sm64(_skey(seed, site), n % UInt64))");
        assert!(src.is_ascii());
    }
}

#[test]
fn rng_events_lines() {
    let src = gen(&rng_events(), None).source;
    // init: idx, pop_size and the site-0 draw keyed with step -1
    has_line(&src, "    nstep = -1");
    has_line(&src, "        s_ix = Float64(i0 + i - 1)");
    has_line(&src, "        s_np = Float64(npop)");
    has_line(&src, "        s_u0 = _rand_uniform(p_seed, 0, i0 + i - 1, nstep)");
    // event pass: sites 1..4 in IR order; sin/cos are plain Julia calls on the event time
    has_line(&src, "            s_u = _rand_uniform(p_seed, 1, i0 + i - 1, nstep)");
    has_line(&src, "            s_z = _rand_normal(p_seed, 2, i0 + i - 1, nstep)");
    has_line(&src, "            s_sh = _rand_shared(p_seed, 3, nstep)");
    has_line(&src, "            s_sn = sin(K_freq * te)");
    has_line(&src, "            s_cs = cos(K_freq * te)");
    has_line(&src, "        if _rand_uniform(p_seed, 4, i0 + i - 1, nstep) < p_rate * dt");
}

#[test]
fn noisy_lif_hoisting() {
    let src = gen(&noisy_lif(), None).source;
    // w: coefficients use only rand_shared and pop_size -> hoisted before the instance loop
    has_line(&src, "    b_w = p_drive * _rand_shared(p_seed, 2, nstep) * 100.0 / Float64(npop) / p_tau_m");
    // v: per-instance coefficient (idx, rand_normal) -> computed inside the loop
    has_line(&src, "        b_v = (p_v_rest + K_spread * Float64(i0 + i - 1) + p_sigma * _rand_normal(p_seed, 1, i0 + i - 1, nstep) + s_w) / p_tau_m + x_i_syn / K_c_m");
    // RK4 stages reuse the same site (noise held constant over the step)
    let rk4 = gen(&noisy_lif(), Some(Solver::Rk4)).source;
    assert_eq!(rk4.matches("_rand_normal(p_seed, 1, i0 + i - 1, nstep)").count(), 4);
}

#[test]
fn hash_differs_by_seed_default_but_not_didactic() {
    let a = gen(&noisy_lif(), None);
    let mut ir = noisy_lif();
    ir.didactic.one_sentence = "changed".into();
    assert_eq!(gen(&ir, None).hash, a.hash);
    ir.params[0].default = 12.0;
    assert_ne!(gen(&ir, None).hash, a.hash);
}
