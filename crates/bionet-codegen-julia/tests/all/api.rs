use crate::fixtures::{exp_cond, izh, lif};
use bionet_codegen_julia::{generate, CodegenError, GenOpts, GeneratedModule};
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};

fn gen_with(ir: &ComponentIr, solver: Option<Solver>) -> GeneratedModule {
    generate(ir, &GenOpts { solver_override: solver, param_overrides: vec![] }).expect("generate")
}

fn has_line(src: &str, line: &str) {
    assert!(src.lines().any(|l| l == line), "missing line {line:?} in:\n{src}");
}

fn has_block(src: &str, block: &str) {
    assert!(src.contains(&format!("{block}\n")), "missing block:\n{block}\nin:\n{src}");
}

fn v(n: &str) -> Expr {
    Expr::Var(n.into())
}

#[test]
fn solver_variants() {
    let ir = lif();
    for s in [Solver::ExactLinear, Solver::ExpEuler] {
        let src = gen_with(&ir, Some(s)).source;
        for l in [
            "    a_v = (-1.0) / p_tau_m",
            "    E_v = exp(a_v * dt)",
            "    F_v = _phi1(a_v, dt)",
            "        b_v = p_v_rest / p_tau_m + x_i_syn / K_c_m",
            "        n_v = refr ? s_v : (E_v * s_v + F_v * b_v)",
        ] {
            has_line(&src, l);
        }
        if s == Solver::ExpEuler {
            has_line(&src, "const SOLVER = :exp_euler");
        }
    }
    let src = gen_with(&ir, Some(Solver::Euler)).source;
    has_line(&src, "        n_v = refr ? s_v : (s_v + dt * ((p_v_rest - s_v) / p_tau_m + x_i_syn / K_c_m))");
    assert!(!src.contains("# hoisted"));
    let src = gen_with(&ir, Some(Solver::Rk4)).source;
    has_block(
        &src,
        "        k1_v = refr ? 0.0 : ((p_v_rest - s_v) / p_tau_m + x_i_syn / K_c_m)
        y2_v = s_v + (0.5 * dt) * k1_v
        k2_v = refr ? 0.0 : ((p_v_rest - y2_v) / p_tau_m + x_i_syn / K_c_m)
        y3_v = s_v + (0.5 * dt) * k2_v
        k3_v = refr ? 0.0 : ((p_v_rest - y3_v) / p_tau_m + x_i_syn / K_c_m)
        y4_v = s_v + dt * k3_v
        k4_v = refr ? 0.0 : ((p_v_rest - y4_v) / p_tau_m + x_i_syn / K_c_m)
        n_v = s_v + (dt / 6.0) * (k1_v + 2.0 * k2_v + 2.0 * k3_v + k4_v)",
    );
}

#[test]
fn izh_variants() {
    let ir = izh();
    let src = gen_with(&ir, None).source;
    for l in [
        "        k1_v = 0.04 * s_v^2 + 5.0 * s_v + 140.0 - s_u + x_i_in",
        "        k1_u = p_a * (p_b * s_v - s_u)",
        "        k2_v = 0.04 * y2_v^2 + 5.0 * y2_v + 140.0 - y2_u + x_i_in",
        "        n_u = s_u + (dt / 6.0) * (k1_u + 2.0 * k2_u + 2.0 * k3_u + k4_u)",
        "        s_v = (-65.0)",
        "        s_u = p_b * s_v",
    ] {
        has_line(&src, l);
    }
    assert!(!src.contains("refr"));
    has_block(
        &src,
        "        if s_v >= p_v_peak
            s_v = K_c
            s_u = s_u + K_d
            nsp_1 += 1
            SPK[nsp_1, 1] = Int32(i)
            S[i, 1] = s_v
            S[i, 2] = s_u
        end",
    );
    let src = gen_with(&ir, Some(Solver::ExpEuler)).source;
    for l in ["    a_u = p_a * (-1.0)", "    E_u = exp(a_u * dt)", "    F_u = _phi1(a_u, dt)"] {
        has_line(&src, l);
    }
    has_block(
        &src,
        "        s_v = S[i, 1]
        s_u = S[i, 2]
        x_i_in = X[i, 1]
        n_v = s_v + dt * (0.04 * s_v^2 + 5.0 * s_v + 140.0 - s_u + x_i_in)
        b_u = p_a * (p_b * s_v)
        n_u = E_u * s_u + F_u * b_u
        S[i, 1] = n_v
        S[i, 2] = n_u",
    );
}

#[test]
fn izh_exact_linear_rejected() {
    let e = generate(&izh(), &GenOpts { solver_override: Some(Solver::ExactLinear), param_overrides: vec![] }).unwrap_err();
    assert_eq!(e, CodegenError::NotExactLinear { state: "v".into(), reason: "rhs is not affine in v".into() });
}

#[test]
fn deterministic() {
    assert_eq!(gen_with(&lif(), None), gen_with(&lif(), None));
    assert_eq!(gen_with(&izh(), None), gen_with(&izh(), None));
}

#[test]
fn hash_properties() {
    let base = gen_with(&lif(), None);
    assert_eq!(base.hash.len(), 16);
    assert!(base.hash.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    assert_eq!(base.module_name, format!("BN_bionet_test_lif_{}", base.hash));
    let mut ir = lif();
    ir.didactic.paragraph = "changed".into();
    assert_eq!(gen_with(&ir, None).hash, base.hash);
    let mut ir = lif();
    ir.params[0].default = 21.0;
    assert_ne!(gen_with(&ir, None).hash, base.hash);
    let ov = |v: f64| GenOpts { solver_override: None, param_overrides: vec![("c_m".into(), v)] };
    assert_eq!(generate(&lif(), &ov(250.0)).unwrap().hash, base.hash);
    let g = generate(&lif(), &ov(300.0)).unwrap();
    assert_ne!(g.hash, base.hash);
    assert!(g.source.contains("const K_c_m = 300.0"));
    assert!(g.source.contains("const BAKED_PARAM_VALUES = (300.0,)"));
    assert_eq!(gen_with(&lif(), Some(Solver::ExactLinear)).hash, base.hash);
    assert_ne!(gen_with(&lif(), Some(Solver::Euler)).hash, base.hash);
}

#[test]
fn interface_lif() {
    let i = gen_with(&lif(), None).interface;
    assert_eq!(i.codegen_version, "0.1.0");
    assert_eq!(i.component_id, "bionet.test.lif");
    assert_eq!(i.component_version, "0.1.0");
    assert_eq!(i.solver, Solver::ExactLinear);
    assert_eq!(i.max_dt_ms, 0.5);
    assert_eq!(i.state_names, vec!["v"]);
    let names: Vec<&str> = i.live_params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["tau_m", "v_rest", "v_reset", "v_th", "t_ref"]);
    assert_eq!(i.live_params[0].default, 20.0);
    assert_eq!(i.live_params[0].min, Some(1.0));
    assert_eq!(i.live_params[0].max, Some(200.0));
    assert_eq!(i.baked_params, vec![("c_m".to_string(), 250.0)]);
    assert_eq!(i.in_ports, vec![("i_syn".to_string(), PortType::Current)]);
    assert!(i.spike_in_ports.is_empty());
    assert_eq!(i.spike_out_ports, vec!["spikes"]);
    assert!(i.out_ports.is_empty());
    assert!(i.has_refractory && !i.has_on_pre && !i.has_on_post && !i.has_on_input_spike);
}

#[test]
fn interface_exp_cond() {
    let i = gen_with(&exp_cond(), None).interface;
    assert_eq!(i.out_ports.len(), 1);
    assert_eq!(i.out_ports[0].name, "g");
    assert_eq!(i.out_ports[0].ty, PortType::Conductance);
    assert_eq!(i.out_ports[0].state_col, 1);
    assert!(i.has_on_pre);
}

#[test]
fn interface_json_roundtrip() {
    let i = gen_with(&lif(), None).interface;
    let s = serde_json::to_string(&i).unwrap();
    let back: bionet_codegen_julia::ModuleInterface = serde_json::from_str(&s).unwrap();
    assert_eq!(back, i);
    assert!(s.contains("\"min\":1.0"));
    let gm = gen_with(&lif(), None);
    let back: GeneratedModule = serde_json::from_str(&serde_json::to_string(&gm).unwrap()).unwrap();
    assert_eq!(back, gm);
}

#[test]
fn forbidden_tokens() {
    const BAD: &[&str] = &[
        "eval", "ccall", "llvmcall", "include", "import", "using", "Core.", "Base.", "unsafe_", "@generated", "Meta.", "print",
        "open(", "read(", "write(", "run(", "Libc", "pointer", "ENV", "@async", "Threads", "Task", "getfield", "Symbol(",
    ];
    for ir in [lif(), exp_cond(), izh()] {
        for s in [Solver::ExactLinear, Solver::ExpEuler, Solver::Euler, Solver::Rk4] {
            let Ok(gm) = generate(&ir, &GenOpts { solver_override: Some(s), param_overrides: vec![] }) else { continue };
            for b in BAD {
                assert!(!gm.source.contains(b), "{} / {:?} contains {b}", ir.id, s);
            }
        }
    }
}

#[test]
fn on_input_spike_branches() {
    let mut ir = lif();
    ir.ports.push(bionet_core::ir::PortDecl { name: "ext".into(), dir: PortDir::In, ty: PortType::Spikes });
    ir.ports.push(bionet_core::ir::PortDecl { name: "ext2".into(), dir: PortDir::In, ty: PortType::Spikes });
    ir.events.push(EventRule {
        trigger: Trigger::OnInputSpike("ext2".into()),
        effects: vec![Effect::AddTo { state: "v".into(), value: Expr::Num(1.0) }],
    });
    ir.events.push(EventRule {
        trigger: Trigger::OnInputSpike("ext".into()),
        effects: vec![Effect::AddTo { state: "v".into(), value: Expr::Num(2.0) }],
    });
    let src = gen_with(&ir, None).source;
    let want = [
        "    if port == 1",
        "        s_v = s_v + 2.0",
        "        S[i, 1] = s_v",
        "    elseif port == 2",
        "        s_v = s_v + 1.0",
        "        S[i, 1] = s_v",
        "    end",
    ];
    let mut pos = 0;
    for l in want {
        let idx = src[pos..].find(&format!("{l}\n")).unwrap_or_else(|| panic!("missing {l:?} in order"));
        pos += idx + l.len();
    }
    assert!(src.contains("const SPIKE_IN_PORT_NAMES = (\"ext\", \"ext2\")"));
    assert!(src.contains("const HAS_ON_INPUT_SPIKE = true"));
}

#[test]
fn time_in_event() {
    let mut ir = lif();
    ir.events.push(EventRule {
        trigger: Trigger::When(Cond::Gt(v("t"), Expr::Num(100.0))),
        effects: vec![Effect::Assign { state: "v".into(), value: v("v_rest") }],
    });
    let src = gen_with(&ir, None).source;
    has_line(&src, "    te = t + dt");
    has_line(&src, "        if te > 100.0");
}

#[test]
fn no_when_but_spike_port() {
    let mut ir = lif();
    ir.events.clear();
    let gm = gen_with(&ir, None);
    has_line(&gm.source, "    nspk[1] = 0");
    assert!(!gm.source.contains("# events"));
    assert!(!gm.interface.has_refractory);
    assert!(!gm.source.contains("refr"));
}
