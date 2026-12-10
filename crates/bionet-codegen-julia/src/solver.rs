//! Integration-loop line generation per solver (hoisted block and per-instance lines).
use crate::analyze::Model;
use crate::emit::{emit, Env};
use crate::expr::{deps, is_zero};
use crate::linear::lin;
use bionet_core::ir::{Expr, Solver};

pub(crate) fn push(out: &mut String, indent: usize, line: &str) {
    for _ in 0..indent {
        out.push_str("    ");
    }
    out.push_str(line);
    out.push('\n');
}

/// Base env: all names resolve to their module-level tokens; `t` -> "t".
pub fn base_env(m: &Model) -> Env {
    let mut env = Env::new();
    for s in &m.states {
        env.set(s, &format!("s_{s}"));
    }
    for (n, ..) in &m.live {
        env.set(n, &format!("p_{n}"));
    }
    for (n, _) in &m.baked {
        env.set(n, &format!("K_{n}"));
    }
    for (n, _) in &m.in_ports {
        env.set(n, &format!("x_{n}"));
    }
    env.set("dt", "dt");
    env.set("t", "t");
    env.set("idx", "Float64(i0 + i - 1)");
    env.set("pop_size", "Float64(npop)");
    env
}

fn stage_env(m: &Model, j: usize) -> Env {
    let mut env = base_env(m);
    for (x, _) in &m.odes {
        env.set(x, &format!("y{j}_{x}"));
    }
    env.set("t", if j == 4 { "(t + dt)" } else { "(t + 0.5 * dt)" });
    env
}

fn is_linear_solver(m: &Model) -> bool {
    matches!(m.solver, Solver::ExactLinear | Solver::ExpEuler)
}

/// Hoisted step constants (ExactLinear, ExpEuler). Appends nothing if there are none.
pub fn hoisted_block(m: &Model, out: &mut String) {
    if !is_linear_solver(m) {
        return;
    }
    let env = base_env(m);
    let mut lines: Vec<String> = Vec::new();
    for (x, rhs) in &m.odes {
        let Some((a, b)) = lin(rhs, x) else { continue };
        if is_zero(&a) {
            continue;
        }
        if deps(&a, &m.vars).hoistable() {
            lines.push(format!("a_{x} = {}", emit(&a, &env, 0)));
            lines.push(format!("E_{x} = exp(a_{x} * dt)"));
            if !is_zero(&b) {
                lines.push(format!("F_{x} = _phi1(a_{x}, dt)"));
            }
        }
        if !is_zero(&b) && deps(&b, &m.vars).hoistable() {
            lines.push(format!("b_{x} = {}", emit(&b, &env, 0)));
        }
    }
    if lines.is_empty() {
        return;
    }
    push(out, 1, "# hoisted step constants");
    for l in lines {
        push(out, 1, &l);
    }
}

/// Integration block (`# integrate` + loop). Appends nothing without ODEs.
pub fn integration_block(m: &Model, out: &mut String) {
    if m.odes.is_empty() {
        return;
    }
    let refr = !m.clamped.is_empty();
    push(out, 1, "# integrate");
    push(out, 1, "@inbounds @simd for i in 1:N");
    if refr {
        push(out, 2, "refr = R[i] > Int32(0)");
    }
    for (k, s) in m.states.iter().enumerate() {
        push(out, 2, &format!("s_{s} = S[i, {}]", k + 1));
    }
    for (k, (q, _)) in m.in_ports.iter().enumerate() {
        push(out, 2, &format!("x_{q} = X[i, {}]", k + 1));
    }
    let env = base_env(m);
    match m.solver {
        Solver::ExactLinear | Solver::ExpEuler => {
            for (x, rhs) in &m.odes {
                linear_lines(m, out, x, rhs, &env);
            }
        }
        Solver::Euler => {
            for (x, rhs) in &m.odes {
                let upd = format!("s_{x} + dt * {}", emit(rhs, &env, 3));
                final_line(m, out, x, &upd);
            }
        }
        Solver::Rk4 => rk4_lines(m, out),
    }
    for (x, _) in &m.odes {
        let col = m.states.iter().position(|s| s == x).unwrap() + 1;
        push(out, 2, &format!("S[i, {col}] = n_{x}"));
    }
    push(out, 1, "end");
}

fn final_line(m: &Model, out: &mut String, x: &str, upd: &str) {
    if m.clamped.contains(x) {
        push(out, 2, &format!("n_{x} = refr ? s_{x} : ({upd})"));
    } else {
        push(out, 2, &format!("n_{x} = {upd}"));
    }
}

fn linear_lines(m: &Model, out: &mut String, x: &str, rhs: &Expr, env: &Env) {
    let Some((a, b)) = lin(rhs, x) else {
        // ExpEuler fallback for nonlinear states (ExactLinear is validated to never get here).
        let upd = format!("s_{x} + dt * {}", emit(rhs, env, 3));
        final_line(m, out, x, &upd);
        return;
    };
    let upd = if is_zero(&a) {
        if is_zero(&b) { format!("s_{x}") } else { format!("s_{x} + dt * {}", emit(&b, env, 3)) }
    } else {
        if !deps(&a, &m.vars).hoistable() {
            push(out, 2, &format!("a_{x} = {}", emit(&a, env, 0)));
            push(out, 2, &format!("E_{x} = exp(a_{x} * dt)"));
            if !is_zero(&b) {
                push(out, 2, &format!("F_{x} = _phi1(a_{x}, dt)"));
            }
        }
        if !is_zero(&b) && !deps(&b, &m.vars).hoistable() {
            push(out, 2, &format!("b_{x} = {}", emit(&b, env, 0)));
        }
        if is_zero(&b) { format!("E_{x} * s_{x}") } else { format!("E_{x} * s_{x} + F_{x} * b_{x}") }
    };
    final_line(m, out, x, &upd);
}

fn rk4_lines(m: &Model, out: &mut String) {
    let envs = [base_env(m), stage_env(m, 2), stage_env(m, 3), stage_env(m, 4)];
    let rhs_str = |x: &str, rhs: &Expr, j: usize| {
        let s = emit(rhs, &envs[j - 1], 0);
        if m.clamped.contains(x) {
            format!("refr ? 0.0 : ({s})")
        } else {
            s
        }
    };
    for j in 1..=4usize {
        for (x, rhs) in &m.odes {
            push(out, 2, &format!("k{j}_{x} = {}", rhs_str(x, rhs, j)));
        }
        if j < 4 {
            for (x, _) in &m.odes {
                let step = if j == 3 { "dt".to_string() } else { "(0.5 * dt)".to_string() };
                push(out, 2, &format!("y{}_{x} = s_{x} + {step} * k{j}_{x}", j + 1));
            }
        }
    }
    for (x, _) in &m.odes {
        push(out, 2, &format!("n_{x} = s_{x} + (dt / 6.0) * (k1_{x} + 2.0 * k2_{x} + 2.0 * k3_{x} + k4_{x})"));
    }
}
