use crate::*;
use bionet_core::ir::{Expr, Kind, ParamDecl};
use bionet_core::units::Dim;
use bionet_proto::Connectivity;
use bionet_ref::{builtin, BuildError, RefEngine};
use builtin::{EXP_COND_ID, EXP_COND_STDP_ID, LIF_ID};

fn one_lif(dt: f64) -> NetworkSpec {
    spec(dt, 1, vec![lif("a", 3, &[])], vec![])
}
fn two(conn: Connectivity, pre: u32, post: u32, w: f64, delay: f64, syn: &str) -> NetworkSpec {
    spec(0.1, 1, vec![lif("a", pre, &[]), lif("b", post, &[])], vec![proj("p", "a", "b", syn, conn, w, delay, &[])])
}

#[test]
fn dt_checks() {
    assert!(matches!(build_err(&one_lif(0.0)), BuildError::InvalidDt { .. }));
    assert!(matches!(build_err(&one_lif(f64::NAN)), BuildError::InvalidDt { .. }));
    assert!(matches!(build_err(&one_lif(0.6)), BuildError::DtExceedsMaxDt { .. }));
}

#[test]
fn component_roles() {
    let s = spec(0.1, 1, vec![pop("a", 2, "nope", &[])], vec![]);
    assert!(matches!(build_err(&s), BuildError::UnknownComponent { .. }));
    let s = spec(0.1, 1, vec![pop("a", 2, EXP_COND_ID, &[])], vec![]);
    assert!(matches!(build_err(&s), BuildError::WrongRole { .. }));
    let s = two(Connectivity::AllToAll, 2, 2, 1.0, 1.0, LIF_ID);
    assert!(matches!(build_err(&s), BuildError::WrongRole { .. }));
}

#[test]
fn duplicate_component_and_unsupported_and_kind() {
    let mut comps = builtin::all();
    comps.push(builtin::lif());
    let r = RefEngine::build(&one_lif(0.1), &comps);
    assert!(matches!(r, Err(BuildError::DuplicateComponent { .. })));
    let mut comps = builtin::all();
    let mut other = builtin::lif();
    other.id = "bionet.other".into();
    comps.push(other);
    let s = spec(0.1, 1, vec![pop("a", 2, "bionet.other", &[])], vec![]);
    assert!(matches!(RefEngine::build(&s, &comps), Err(BuildError::UnsupportedComponent { .. })));
    let mut comps = builtin::all();
    comps[0].kind = Kind::Synapse;
    assert!(matches!(RefEngine::build(&one_lif(0.1), &comps), Err(BuildError::WrongKind { .. })));
}

#[test]
fn ids_and_sizes() {
    let s = spec(0.1, 1, vec![lif("a", 2, &[]), lif("a", 2, &[])], vec![]);
    assert!(matches!(build_err(&s), BuildError::DuplicateId { .. }));
    let s = spec(0.1, 1, vec![lif("a", 0, &[])], vec![]);
    assert!(matches!(build_err(&s), BuildError::EmptyPop { .. }));
}

#[test]
fn param_overrides() {
    let s = spec(0.1, 1, vec![lif("a", 2, &[("tau_x", 1.0)])], vec![]);
    assert!(matches!(build_err(&s), BuildError::UnknownParamOverride { .. }));
    let s = spec(0.1, 1, vec![lif("a", 2, &[("tau_m", 0.5)])], vec![]);
    assert!(matches!(build_err(&s), BuildError::ParamOutOfRange { min, .. } if min == 1.0));
    let s = spec(0.1, 1, vec![lif("a", 2, &[("v_reset", -40.0), ("v_th", -50.0)])], vec![]);
    assert!(matches!(build_err(&s), BuildError::InvalidParam { .. }));
    let s = spec(0.1, 1, vec![lif("a", 2, &[("tau_m", 10.0), ("tau_m", 11.0)])], vec![]);
    assert!(matches!(build_err(&s), BuildError::DuplicateParamOverride { .. }));
}

#[test]
fn projection_errors() {
    let s = spec(0.1, 1, vec![poisson("a", 2, 0.1), poisson("b", 2, 0.1)], vec![proj("p", "a", "b", EXP_COND_ID, Connectivity::AllToAll, 1.0, 1.0, &[])]);
    assert!(matches!(build_err(&s), BuildError::InvalidPost { .. }));
    let s = spec(0.1, 1, vec![lif("a", 2, &[])], vec![proj("p", "a", "zz", EXP_COND_ID, Connectivity::AllToAll, 1.0, 1.0, &[])]);
    assert!(matches!(build_err(&s), BuildError::PopNotFound { .. }));
    assert!(matches!(build_err(&two(Connectivity::OneToOne, 5, 4, 1.0, 1.0, EXP_COND_ID)), BuildError::SizeMismatch { .. }));
    assert!(matches!(build_err(&two(Connectivity::FixedProb(1.5), 3, 3, 1.0, 1.0, EXP_COND_ID)), BuildError::InvalidProbability { .. }));
    let s = spec(0.1, 1, vec![lif("a", 5, &[])], vec![proj("p", "a", "a", EXP_COND_ID, Connectivity::FixedInDegree(5), 1.0, 1.0, &[])]);
    assert!(matches!(build_err(&s), BuildError::InDegreeTooLarge { available: 4, .. }));
}

#[test]
fn weight_and_delay_errors() {
    assert!(matches!(build_err(&two(Connectivity::AllToAll, 2, 2, 1.0, 0.04, EXP_COND_ID)), BuildError::DelayTooShort { .. }));
    assert!(matches!(build_err(&two(Connectivity::AllToAll, 2, 2, 1.0, 0.0, EXP_COND_ID)), BuildError::InvalidDelay { .. }));
    assert!(matches!(build_err(&two(Connectivity::AllToAll, 2, 2, 1.0, 1.0e9, EXP_COND_ID)), BuildError::InvalidDelay { .. }));
    assert!(matches!(build_err(&two(Connectivity::AllToAll, 2, 2, -1.0, 1.0, EXP_COND_ID)), BuildError::InvalidWeight { .. }));
    assert!(matches!(build_err(&two(Connectivity::AllToAll, 2, 2, 6.0, 1.0, EXP_COND_STDP_ID)), BuildError::InvalidWeight { .. }));
    // 0.15/0.1 rounds to one step
    let e = build(&two(Connectivity::AllToAll, 2, 2, 1.0, 0.15, EXP_COND_ID));
    assert_eq!(e.delay_steps("p").unwrap(), 1);
}

#[test]
fn extra_ir_param_warns() {
    let mut comps = builtin::all();
    comps[0].params.push(ParamDecl {
        name: "foo".into(),
        dim: Dim::NONE,
        unit_label: String::new(),
        default: 1.0,
        min: None,
        max: None,
        live: true,
        doc: String::new(),
    });
    let e = RefEngine::build(&spec(0.1, 1, vec![lif("a", 2, &[]), lif("b", 2, &[])], vec![]), &comps).unwrap();
    assert_eq!(e.warnings(), ["ignored param foo of bionet.lif".to_string()]);
}

#[test]
fn unsupported_init_expr() {
    let mut comps = builtin::all();
    comps[0].states[0].init = Expr::Call("exp".into(), vec![Expr::Num(0.0)]);
    let r = RefEngine::build(&one_lif(0.1), &comps);
    assert!(matches!(r, Err(BuildError::UnsupportedInitExpr { .. })));
    comps[0].states.clear();
    let r = RefEngine::build(&one_lif(0.1), &comps);
    assert!(matches!(r, Err(BuildError::MissingStateDecl { .. })));
    let mut comps = builtin::all();
    comps[0].params.retain(|p| p.name != "c_m");
    let r = RefEngine::build(&one_lif(0.1), &comps);
    assert!(matches!(r, Err(BuildError::MissingParamDecl { .. })));
}

#[test]
fn error_display_is_lowercase_text() {
    let e = build_err(&one_lif(0.0));
    assert!(e.to_string().starts_with("invalid dt"));
}

#[test]
fn ignored_param_override() {
    let mut comps = builtin::all();
    comps[2].params.push(ParamDecl {
        name: "tau_rise".into(),
        dim: Dim::TIME,
        unit_label: "ms".into(),
        default: 0.5,
        min: Some(0.1),
        max: Some(100.0),
        live: true,
        doc: String::new(),
    });
    let mk = |p: &[(&str, f64)]| {
        spec(
            0.1,
            1,
            vec![lif("a", 1, &[]), lif("b", 1, &[])],
            vec![proj("ab", "a", "b", EXP_COND_ID, Connectivity::OneToOne, 2.0, 1.0, p)],
        )
    };
    let e = RefEngine::build(&mk(&[("tau_syn", 5.0), ("e_rev", 0.0), ("tau_rise", 500.0)]), &comps).unwrap();
    assert!(e.warnings().contains(&"ignored param tau_rise of bionet.exp_cond".to_string()));
    assert!(e.warnings().contains(&"ignored param override tau_rise of ab".to_string()));
    let r = RefEngine::build(&mk(&[("tau_x", 1.0)]), &comps);
    assert!(matches!(r, Err(BuildError::UnknownParamOverride { .. })));
    let r = RefEngine::build(&mk(&[("tau_rise", 1.0), ("tau_rise", 1.0)]), &comps);
    assert!(matches!(r, Err(BuildError::DuplicateParamOverride { .. })));
}
