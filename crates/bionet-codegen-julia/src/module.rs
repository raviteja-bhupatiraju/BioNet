//! Whole-module text assembly.
use crate::analyze::Model;
use crate::emit::{cond, emit, jl_f64, jl_tuple, Env};
use crate::error::CodegenError;
use crate::expr::{cond_contains_var, contains_var};
use crate::names::jl_str;
use crate::solver::{base_env, hoisted_block, integration_block, push};
use crate::CODEGEN_VERSION;
use bionet_core::ir::{Effect, EventRule, Kind, Solver, Trigger};

const PRELUDE: &str = r#"@inline _sigmoid(x::Float64) = 1.0 / (1.0 + exp(-x))
@inline _heaviside(x::Float64) = ifelse(x >= 0.0, 1.0, 0.0)
@inline _phi1(a::Float64, dt::Float64) = a == 0.0 ? dt : expm1(a * dt) / a
@inline _steps(d::Float64, dt::Float64) = round(Int32, clamp(d / dt, 0.0, 1.0e9), RoundNearestTiesAway)
@noinline _dimerr() = throw(DimensionMismatch("bionet: array shapes do not match the module interface"))

@inline function _check(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE && size(X, 1) == N && size(X, 2) == NIN) || _dimerr()
    return N
end

default_params() = Float64[LIVE_PARAM_DEFAULTS...]

alloc_buffers(N::Int) = (S = zeros(Float64, N, NSTATE), R = zeros(Int32, N), X = zeros(Float64, N, NIN), SPK = zeros(Int32, N, NSPKOUT), nspk = zeros(Int, NSPKOUT))
"#;

/// Emitted only for modules with `HAS_CTX_ARGS` (loader contract 0.9): stateless counter-based
/// SplitMix64 draws keyed by (seed, call site, instance, step), BNSS-1 primitives (refengine 3.3).
const RNG_PRELUDE: &str = r#"const _GAMMA = 0x9e3779b97f4a7c15
@inline function _mix64(z::UInt64)
    z = xor(z, z >> 30) * 0xbf58476d1ce4e5b9
    z = xor(z, z >> 27) * 0x94d049bb133111eb
    return xor(z, z >> 31)
end
@inline _sm64(s::UInt64, i::UInt64) = _mix64(s + _GAMMA * (i + 0x0000000000000001))
@inline _u53(x::UInt64) = Float64(x >> 11) * 1.1102230246251565e-16
@inline _skey(seed::Float64, site::Int) = _sm64(reinterpret(UInt64, seed + 0.0), site % UInt64)
@inline _rand_uniform(seed::Float64, site::Int, j::Int, n::Int) = _u53(_sm64(_sm64(_skey(seed, site), j % UInt64), n % UInt64))
@inline _rand_shared(seed::Float64, site::Int, n::Int) = _u53(_sm64(_skey(seed, site), n % UInt64))
@inline function _rand_normal(seed::Float64, site::Int, j::Int, n::Int)
    k = _sm64(_skey(seed, site), j % UInt64)
    u1 = (Float64(_sm64(k, (2 * n) % UInt64) >> 11) + 0.5) * 1.1102230246251565e-16
    u2 = _u53(_sm64(k, (2 * n + 1) % UInt64))
    return sqrt(-2.0 * log(u1)) * cos(6.283185307179586 * u2)
end
@inline _nstep(t::Float64, dt::Float64) = round(Int, t / dt)
@noinline _ctxerr() = throw(DimensionMismatch("bionet: instance rows i0+1:i0+N do not fit in 1:npop"))
@inline _ctxcheck(i0::Int, N::Int, npop::Int) = (0 <= i0 && i0 + N <= npop) || _ctxerr()
"#;

/// Trailing context parameters of the context methods (loader contract 0.6).
const CTX_PARAMS: &str = ", i0::Int, npop::Int, nstep::Int";
/// Arguments the legacy methods forward (one chunk holding the whole population).
const CTX_LEGACY: &str = ", 0, size(S, 1), _nstep(t, dt)";

fn kind_str(k: Kind) -> &'static str {
    match k {
        Kind::Neuron => "neuron",
        Kind::Synapse => "synapse",
        Kind::Input => "input",
        Kind::Plasticity => "plasticity",
        Kind::Adapter => "adapter",
        Kind::Instrument => "instrument",
    }
}

pub fn solver_snake(s: Solver) -> &'static str {
    match s {
        Solver::ExactLinear => "exact_linear",
        Solver::ExpEuler => "exp_euler",
        Solver::Euler => "euler",
        Solver::Rk4 => "rk4",
    }
}

fn consts(m: &Model, out: &mut String) {
    let strs = |v: &[String]| jl_tuple(&v.iter().map(|s| jl_str(s)).collect::<Vec<_>>());
    let mut lines: Vec<(&str, String)> = vec![
        ("NSTATE", m.states.len().to_string()),
        ("STATE_NAMES", strs(&m.states)),
        ("NLIVE", m.live.len().to_string()),
        ("LIVE_PARAM_NAMES", strs(&m.live.iter().map(|p| p.0.clone()).collect::<Vec<_>>())),
        ("LIVE_PARAM_DEFAULTS", jl_tuple(&m.live.iter().map(|p| jl_f64(p.1)).collect::<Vec<_>>())),
        (
            "LIVE_PARAM_MIN",
            jl_tuple(&m.live.iter().map(|p| p.2.map_or("-Inf".to_string(), jl_f64)).collect::<Vec<_>>()),
        ),
        (
            "LIVE_PARAM_MAX",
            jl_tuple(&m.live.iter().map(|p| p.3.map_or("Inf".to_string(), jl_f64)).collect::<Vec<_>>()),
        ),
        ("NBAKED", m.baked.len().to_string()),
        ("BAKED_PARAM_NAMES", strs(&m.baked.iter().map(|p| p.0.clone()).collect::<Vec<_>>())),
        ("BAKED_PARAM_VALUES", jl_tuple(&m.baked.iter().map(|p| jl_f64(p.1)).collect::<Vec<_>>())),
        ("NIN", m.in_ports.len().to_string()),
        ("IN_PORT_NAMES", strs(&m.in_ports.iter().map(|p| p.0.clone()).collect::<Vec<_>>())),
        ("IN_PORT_TYPES", jl_tuple(&m.in_ports.iter().map(|p| format!(":{:?}", p.1)).collect::<Vec<_>>())),
        ("NSPKIN", m.spike_in.len().to_string()),
        ("SPIKE_IN_PORT_NAMES", strs(&m.spike_in)),
        ("NSPKOUT", m.spike_out.len().to_string()),
        ("SPIKE_OUT_PORT_NAMES", strs(&m.spike_out)),
        ("NOUT", m.out_ports.len().to_string()),
        ("OUT_PORT_NAMES", strs(&m.out_ports.iter().map(|p| p.0.clone()).collect::<Vec<_>>())),
        ("OUT_PORT_TYPES", jl_tuple(&m.out_ports.iter().map(|p| format!(":{:?}", p.1)).collect::<Vec<_>>())),
        ("OUT_PORT_STATE_COLS", jl_tuple(&m.out_ports.iter().map(|p| p.2.to_string()).collect::<Vec<_>>())),
        ("HAS_REFRACTORY", m.has_refractory.to_string()),
        ("HAS_ON_PRE", has_trigger(m, |t| matches!(t, Trigger::OnPre)).to_string()),
        ("HAS_ON_POST", has_trigger(m, |t| matches!(t, Trigger::OnPost)).to_string()),
        ("HAS_ON_INPUT_SPIKE", has_trigger(m, |t| matches!(t, Trigger::OnInputSpike(_))).to_string()),
    ];
    if m.ctx {
        lines.push(("HAS_CTX_ARGS", "true".to_string()));
    }
    for (k, v) in lines {
        out.push_str(&format!("const {k} = {v}\n"));
    }
}

fn has_trigger(m: &Model, f: fn(&Trigger) -> bool) -> bool {
    m.events.iter().any(|e| f(&e.trigger))
}

fn live_loads(m: &Model, out: &mut String) {
    for (k, p) in m.live.iter().enumerate() {
        push(out, 1, &format!("p_{} = p[{}]", p.0, k + 1));
    }
}

fn col(m: &Model, state: &str) -> usize {
    m.states.iter().position(|s| s == state).unwrap() + 1
}

/// State columns (ascending, deduplicated) assigned by Assign/AddTo in `effects`.
fn targets(m: &Model, effects: &[&Effect]) -> Vec<usize> {
    let mut cols: Vec<usize> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::Assign { state, .. } | Effect::AddTo { state, .. } => Some(col(m, state)),
            _ => None,
        })
        .collect();
    cols.sort_unstable();
    cols.dedup();
    cols
}

fn effect_lines(m: &Model, effects: &[&Effect], env: &Env, indent: usize, out: &mut String) {
    for e in effects {
        match e {
            Effect::Assign { state, value } => push(out, indent, &format!("s_{state} = {}", emit(value, env, 0))),
            Effect::AddTo { state, value } => push(out, indent, &format!("s_{state} = s_{state} + {}", emit(value, env, 2))),
            Effect::Emit { port } => {
                let k = m.spike_out.iter().position(|p| p == port).unwrap() + 1;
                push(out, indent, &format!("nsp_{k} += 1"));
                push(out, indent, &format!("SPK[nsp_{k}, {k}] = Int32(i)"));
            }
            Effect::Refractory { duration } => push(out, indent, &format!("R[i] = _steps({}, dt)", emit(duration, env, 0))),
        }
    }
}

fn store_lines(m: &Model, effects: &[&Effect], indent: usize, out: &mut String) {
    for c in targets(m, effects) {
        push(out, indent, &format!("S[i, {c}] = s_{}", m.states[c - 1]));
    }
}

fn emit_init(m: &Model, out: &mut String) {
    let env = base_env(m);
    let ctx = if m.ctx { ", i0::Int, npop::Int" } else { "" };
    out.push_str(&format!("function init!(S::Matrix{{Float64}}, R::Vector{{Int32}}, p::Vector{{Float64}}{ctx})\n"));
    push(out, 1, "N = size(S, 1)");
    push(out, 1, "(size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE) || _dimerr()");
    if m.ctx {
        push(out, 1, "_ctxcheck(i0, N, npop)");
        push(out, 1, "nstep = -1");
    }
    live_loads(m, out);
    push(out, 1, "@inbounds for i in 1:N");
    for (k, s) in m.states.iter().enumerate() {
        push(out, 2, &format!("s_{s} = {}", emit(&m.inits[k], &env, 0)));
    }
    for (k, s) in m.states.iter().enumerate() {
        push(out, 2, &format!("S[i, {}] = s_{s}", k + 1));
    }
    push(out, 2, "R[i] = Int32(0)");
    push(out, 1, "end");
    push(out, 1, "return nothing");
    out.push_str("end\n");
    if m.ctx {
        out.push_str("init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}) = init!(S, R, p, 0, size(S, 1))\n");
    }
}

fn when_rules<'m>(m: &'m Model<'_>) -> Vec<&'m EventRule> {
    m.events.iter().filter(|e| matches!(e.trigger, Trigger::When(_))).collect()
}

fn state_input_loads(m: &Model, indent: usize, out: &mut String) {
    for (k, s) in m.states.iter().enumerate() {
        push(out, indent, &format!("s_{s} = S[i, {}]", k + 1));
    }
    for (k, (q, _)) in m.in_ports.iter().enumerate() {
        push(out, indent, &format!("x_{q} = X[i, {}]", k + 1));
    }
}

const STEP_SIG: &str = "S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64";

fn emit_step(m: &Model, out: &mut String) {
    let ctx = if m.ctx { CTX_PARAMS } else { "" };
    out.push_str(&format!("function step!({STEP_SIG}{ctx})\n"));
    push(out, 1, "N = _check(S, R, p, X)");
    push(out, 1, "(size(SPK, 1) == N && size(SPK, 2) == NSPKOUT && length(nspk) == NSPKOUT) || _dimerr()");
    if m.ctx {
        push(out, 1, "_ctxcheck(i0, N, npop)");
    }
    live_loads(m, out);
    hoisted_block(m, out);
    integration_block(m, out);
    let whens = when_rules(m);
    if whens.is_empty() {
        for k in 1..=m.spike_out.len() {
            push(out, 1, &format!("nspk[{k}] = 0"));
        }
    } else {
        let mut ev_env = base_env(m);
        ev_env.set("t", "te");
        let uses_t = whens.iter().any(|r| {
            let in_cond = matches!(&r.trigger, Trigger::When(c) if cond_contains_var(c, "t"));
            let in_eff = r.effects.iter().any(|e| match e {
                Effect::Assign { value, .. } | Effect::AddTo { value, .. } => contains_var(value, "t"),
                Effect::Refractory { duration } => contains_var(duration, "t"),
                Effect::Emit { .. } => false,
            });
            in_cond || in_eff
        });
        push(out, 1, "# events");
        if uses_t {
            push(out, 1, "te = t + dt");
        }
        for k in 1..=m.spike_out.len() {
            push(out, 1, &format!("nsp_{k} = 0"));
        }
        push(out, 1, "@inbounds for i in 1:N");
        if m.has_refractory {
            push(out, 2, "refr = R[i] > Int32(0)");
            push(out, 2, "if refr");
            push(out, 3, "R[i] -= Int32(1)");
            push(out, 2, "end");
        }
        state_input_loads(m, 2, out);
        for r in whens {
            let Trigger::When(c) = &r.trigger else { continue };
            let has_ref = r.effects.iter().any(|e| matches!(e, Effect::Refractory { .. }));
            let cs = cond(c, &ev_env);
            if has_ref {
                push(out, 2, &format!("if !refr && ({cs})"));
            } else {
                push(out, 2, &format!("if {cs}"));
            }
            let effs: Vec<&Effect> = r.effects.iter().collect();
            effect_lines(m, &effs, &ev_env, 3, out);
            store_lines(m, &effs, 3, out);
            push(out, 2, "end");
        }
        push(out, 1, "end");
        for k in 1..=m.spike_out.len() {
            push(out, 1, &format!("nspk[{k}] = nsp_{k}"));
        }
    }
    push(out, 1, "return nothing");
    out.push_str("end\n");
    if m.ctx {
        out.push_str(&format!("step!({STEP_SIG}) = step!(S, R, p, X, SPK, nspk, t, dt{CTX_LEGACY})\n"));
    }
}

/// Context check line inside an `on_*!` function with rules.
fn on_ctxcheck(m: &Model, out: &mut String) {
    if m.ctx {
        push(out, 1, "_ctxcheck(i0, size(S, 1), npop)");
    }
}

fn emit_on(m: &Model, name: &str, trig: fn(&Trigger) -> bool, out: &mut String) {
    let sig = "S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64";
    let ctx = if m.ctx { CTX_PARAMS } else { "" };
    out.push_str(&format!("function {name}({sig}{ctx})\n"));
    let effs: Vec<&Effect> = m.events.iter().filter(|e| trig(&e.trigger)).flat_map(|e| e.effects.iter()).collect();
    let has_rules = m.events.iter().any(|e| trig(&e.trigger));
    if has_rules {
        let env = base_env(m);
        push(out, 1, "_check(S, R, p, X)");
        on_ctxcheck(m, out);
        live_loads(m, out);
        state_input_loads(m, 1, out);
        effect_lines(m, &effs, &env, 1, out);
        store_lines(m, &effs, 1, out);
    }
    push(out, 1, "return nothing");
    out.push_str("end\n");
    if m.ctx {
        out.push_str(&format!("{name}({sig}) = {name}(S, R, p, X, i, t, dt{CTX_LEGACY})\n"));
    }
}

fn emit_on_input_spike(m: &Model, out: &mut String) {
    let sig = "S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, port::Int, i::Int, t::Float64, dt::Float64";
    let ctx = if m.ctx { CTX_PARAMS } else { "" };
    out.push_str(&format!("function on_input_spike!({sig}{ctx})\n"));
    if has_trigger(m, |t| matches!(t, Trigger::OnInputSpike(_))) {
        let env = base_env(m);
        push(out, 1, "_check(S, R, p, X)");
        on_ctxcheck(m, out);
        live_loads(m, out);
        state_input_loads(m, 1, out);
        let mut first = true;
        for (k0, port) in m.spike_in.iter().enumerate() {
            let rules: Vec<&EventRule> =
                m.events.iter().filter(|e| matches!(&e.trigger, Trigger::OnInputSpike(p) if p == port)).collect();
            if rules.is_empty() {
                continue;
            }
            let kw = if first { "if" } else { "elseif" };
            first = false;
            push(out, 1, &format!("{kw} port == {}", k0 + 1));
            let effs: Vec<&Effect> = rules.iter().flat_map(|r| r.effects.iter()).collect();
            effect_lines(m, &effs, &env, 2, out);
            store_lines(m, &effs, 2, out);
        }
        push(out, 1, "end");
    }
    push(out, 1, "return nothing");
    out.push_str("end\n");
    if m.ctx {
        out.push_str(&format!("on_input_spike!({sig}) = on_input_spike!(S, R, p, X, port, i, t, dt{CTX_LEGACY})\n"));
    }
}

pub fn emit_module(m: &Model) -> Result<String, CodegenError> {
    let ir = m.ir;
    let mut out = String::new();
    out.push_str(&format!("# Generated by bionet-codegen-julia {CODEGEN_VERSION}. DO NOT EDIT.\n"));
    out.push_str(&format!("# component: {} v{} ({}), solver: {}\n", ir.id, ir.version, kind_str(ir.kind), solver_snake(m.solver)));
    out.push_str(&format!("# content hash: {}\n", m.hash));
    out.push_str(&format!("module {}\n\n", m.module_name));
    out.push_str(&format!("const CODEGEN_VERSION = {}\n", jl_str(CODEGEN_VERSION)));
    out.push_str(&format!("const COMPONENT_ID = {}\n", jl_str(&ir.id)));
    out.push_str(&format!("const COMPONENT_VERSION = {}\n", jl_str(&ir.version)));
    out.push_str(&format!("const CONTENT_HASH = {}\n", jl_str(&m.hash)));
    out.push_str(&format!("const SOLVER = :{}\n", solver_snake(m.solver)));
    out.push_str(&format!("const MAX_DT = {}\n\n", jl_f64(ir.max_dt_ms)));
    consts(m, &mut out);
    out.push('\n');
    if !m.baked.is_empty() {
        for (n, v) in &m.baked {
            out.push_str(&format!("const K_{n} = {}\n", jl_f64(*v)));
        }
        out.push('\n');
    }
    out.push_str(PRELUDE);
    out.push('\n');
    if m.ctx {
        out.push_str(RNG_PRELUDE);
        out.push('\n');
    }
    emit_init(m, &mut out);
    out.push('\n');
    emit_step(m, &mut out);
    out.push('\n');
    emit_on(m, "on_pre!", |t| matches!(t, Trigger::OnPre), &mut out);
    out.push('\n');
    emit_on(m, "on_post!", |t| matches!(t, Trigger::OnPost), &mut out);
    out.push('\n');
    emit_on_input_spike(m, &mut out);
    out.push('\n');
    out.push_str("end # module\n");
    Ok(out)
}
