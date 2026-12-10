//! Parameter resolution and validation (plan section 5.3).
use crate::builtin::{ADAPTIVE_LIF_ID, EXP_COND_ID, EXP_COND_STDP_ID, EXP_CURR_ID, EXP_CURR_INH_ID, LIF_ID, POISSON_ID, REGULAR_INPUT_ID, SINGLE_SPIKE_ID};
use crate::error::BuildError;
use bionet_core::ir::{BinOp, ComponentIr, Expr, ParamDecl};

pub(crate) const LIF_PARAMS: [&str; 7] = ["tau_m", "c_m", "v_rest", "v_reset", "v_th", "t_ref", "i_e"];
pub(crate) const POISSON_PARAMS: [&str; 3] = ["rate", "t_start", "t_stop"];
pub(crate) const SYN_PARAMS: [&str; 2] = ["tau_syn", "e_rev"];
/// Current synapses: the weight comes from `ProjSpec.weight` (their `w` parameter is that weight).
pub(crate) const CURR_PARAMS: [&str; 1] = ["tau_syn"];
pub(crate) const ADAPTIVE_LIF_PARAMS: [&str; 9] = ["tau_m", "c_m", "v_rest", "v_reset", "v_th", "t_ref", "i_e", "tau_a", "b_a"];
pub(crate) const SINGLE_SPIKE_PARAMS: [&str; 1] = ["t_spike"];
pub(crate) const REGULAR_INPUT_PARAMS: [&str; 4] = ["rate", "phase0", "t_start", "t_stop"];
pub(crate) const STDP_PARAMS: [&str; 8] =
    ["tau_syn", "e_rev", "tau_plus", "tau_minus", "a_plus", "a_minus", "w_min", "w_max"];

/// Canonical parameter names (table order) of a built-in component id.
pub(crate) fn canonical_names(id: &str) -> Option<&'static [&'static str]> {
    match id {
        LIF_ID => Some(&LIF_PARAMS),
        ADAPTIVE_LIF_ID => Some(&ADAPTIVE_LIF_PARAMS),
        SINGLE_SPIKE_ID => Some(&SINGLE_SPIKE_PARAMS),
        REGULAR_INPUT_ID => Some(&REGULAR_INPUT_PARAMS),
        POISSON_ID => Some(&POISSON_PARAMS),
        EXP_COND_ID => Some(&SYN_PARAMS),
        EXP_CURR_ID | EXP_CURR_INH_ID => Some(&CURR_PARAMS),
        EXP_COND_STDP_ID => Some(&STDP_PARAMS),
        _ => None,
    }
}

pub(crate) fn find_decl<'a>(ir: &'a ComponentIr, name: &str) -> Option<&'a ParamDecl> {
    ir.params.iter().find(|p| p.name == name)
}

/// Semantic validation of a full canonical value vector.
/// Err((index into canonical names, reason)).
pub(crate) fn validate(id: &str, v: &[f64]) -> Result<(), (usize, &'static str)> {
    for (i, x) in v.iter().enumerate() {
        if !x.is_finite() {
            return Err((i, "not finite"));
        }
    }
    match id {
        LIF_ID | ADAPTIVE_LIF_ID => {
            if id == ADAPTIVE_LIF_ID && v[7] <= 0.0 {
                return Err((7, "must be > 0"));
            }
            if id == ADAPTIVE_LIF_ID && v[8] < 0.0 {
                return Err((8, "must be >= 0"));
            }
            if v[0] <= 0.0 {
                return Err((0, "must be > 0"));
            }
            if v[1] <= 0.0 {
                return Err((1, "must be > 0"));
            }
            if v[3] >= v[4] {
                return Err((3, "must be < v_th"));
            }
            if v[5] < 0.0 {
                return Err((5, "must be >= 0"));
            }
        }
        POISSON_ID | REGULAR_INPUT_ID | SINGLE_SPIKE_ID => {
            if v[0] < 0.0 {
                return Err((0, "must be >= 0"));
            }
        }
        EXP_COND_ID | EXP_CURR_ID | EXP_CURR_INH_ID => {
            if v[0] <= 0.0 {
                return Err((0, "must be > 0"));
            }
        }
        EXP_COND_STDP_ID => {
            if v[0] <= 0.0 {
                return Err((0, "must be > 0"));
            }
            if v[2] <= 0.0 {
                return Err((2, "must be > 0"));
            }
            if v[3] <= 0.0 {
                return Err((3, "must be > 0"));
            }
            if v[4] < 0.0 {
                return Err((4, "must be >= 0"));
            }
            if v[5] < 0.0 {
                return Err((5, "must be >= 0"));
            }
            if v[6] < 0.0 {
                return Err((6, "must be >= 0"));
            }
            if v[6] > v[7] {
                return Err((6, "must be <= w_max"));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Resolve the canonical parameter vector of one owner: IR defaults plus overrides.
pub(crate) fn resolve_params(
    owner: &str,
    ir: &ComponentIr,
    overrides: &[(String, f64)],
    warnings: &mut Vec<String>,
) -> Result<Vec<f64>, BuildError> {
    let names = canonical_names(&ir.id).ok_or_else(|| BuildError::UnsupportedComponent { id: ir.id.clone() })?;
    let mut vals = Vec::with_capacity(names.len());
    for n in names {
        let d = find_decl(ir, n)
            .ok_or_else(|| BuildError::MissingParamDecl { component: ir.id.clone(), param: n.to_string() })?;
        vals.push(d.default);
    }
    for (k, (n, x)) in overrides.iter().enumerate() {
        if overrides[..k].iter().any(|(m, _)| m == n) {
            return Err(BuildError::DuplicateParamOverride { owner: owner.to_string(), param: n.clone() });
        }
        if let Some(idx) = names.iter().position(|c| c == n) {
            vals[idx] = *x;
        } else if find_decl(ir, n).is_some() {
            let w = format!("ignored param override {} of {}", n, owner);
            if !warnings.contains(&w) {
                warnings.push(w);
            }
        } else {
            return Err(BuildError::UnknownParamOverride { owner: owner.to_string(), param: n.clone() });
        }
    }
    for (i, n) in names.iter().enumerate() {
        let x = vals[i];
        if !x.is_finite() {
            return Err(BuildError::InvalidParam {
                owner: owner.to_string(),
                param: n.to_string(),
                value: x,
                reason: "not finite",
            });
        }
        let d = find_decl(ir, n).expect("checked above");
        let lo = d.min.unwrap_or(f64::NEG_INFINITY);
        let hi = d.max.unwrap_or(f64::INFINITY);
        if x < lo || x > hi {
            return Err(BuildError::ParamOutOfRange {
                owner: owner.to_string(),
                param: n.to_string(),
                value: x,
                min: lo,
                max: hi,
            });
        }
    }
    if let Err((i, reason)) = validate(&ir.id, &vals) {
        return Err(BuildError::InvalidParam {
            owner: owner.to_string(),
            param: names[i].to_string(),
            value: vals[i],
            reason,
        });
    }
    for p in &ir.params {
        if !names.contains(&p.name.as_str()) {
            let w = format!("ignored param {} of {}", p.name, ir.id);
            if !warnings.contains(&w) {
                warnings.push(w);
            }
        }
    }
    Ok(vals)
}

/// Evaluate a state init expression (Num, Var, Neg, Add/Sub/Mul/Div) against resolved params.
pub(crate) fn eval_init(e: &Expr, names: &[&str], vals: &[f64]) -> Option<f64> {
    match e {
        Expr::Num(x) => Some(*x),
        Expr::Var(n) => names.iter().position(|c| c == n).map(|i| vals[i]),
        Expr::Neg(a) => Some(-eval_init(a, names, vals)?),
        Expr::Bin(op, a, b) => {
            let x = eval_init(a, names, vals)?;
            let y = eval_init(b, names, vals)?;
            match op {
                BinOp::Add => Some(x + y),
                BinOp::Sub => Some(x - y),
                BinOp::Mul => Some(x * y),
                BinOp::Div => Some(x / y),
                BinOp::Pow => None,
            }
        }
        _ => None,
    }
}
