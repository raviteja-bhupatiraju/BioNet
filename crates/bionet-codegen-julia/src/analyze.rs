//! Validation and analysis of a `ComponentIr` into a `Model`.
use crate::error::CodegenError;
use crate::expr::{calls_any, cond_calls_any, cond_contains_var, contains_var, is_rng, normalize_cond_sites, normalize_sites, walk_vars};
use crate::hash::content_hash;
use crate::linear::lin;
use crate::names::{sanitize_id, valid_identifier};
use crate::GenOpts;
use bionet_core::ir::{ComponentIr, Cond, Effect, EventRule, Expr, Kind, Solver, Trigger};
use bionet_core::ports::{PortDir, PortType};
use std::collections::{BTreeSet, HashMap, HashSet};

/// usize = 1-based column / index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VarKind {
    State(usize),
    Live(usize),
    Baked(usize),
    Input(usize),
    Time,
    Dt,
    /// `idx`: 0-based global instance index (CONTRACT A1).
    Idx,
    /// `pop_size`: number of instances of the population (CONTRACT A1).
    PopSize,
}

/// Names that IR declarations may not use.
pub const RESERVED: [&str; 4] = ["t", "dt", "idx", "pop_size"];

pub struct Model<'a> {
    pub ir: &'a ComponentIr,
    pub solver: Solver,
    pub hash: String,
    pub module_name: String,
    pub states: Vec<String>,
    pub live: Vec<(String, f64, Option<f64>, Option<f64>)>,
    pub baked: Vec<(String, f64)>,
    pub in_ports: Vec<(String, PortType)>,
    pub spike_in: Vec<String>,
    pub spike_out: Vec<String>,
    pub out_ports: Vec<(String, PortType, usize)>,
    pub vars: HashMap<String, VarKind>,
    /// (state, normalized rhs) in state declaration order.
    pub odes: Vec<(String, Expr)>,
    pub inits: Vec<Expr>,
    pub events: Vec<EventRule>,
    pub clamped: BTreeSet<String>,
    pub has_refractory: bool,
    /// Uses `idx`, `pop_size` or a `rand_*` draw: the module gets `HAS_CTX_ARGS` and the context
    /// methods (loader contract 0.4/0.6). False = byte-identical to modules without these features.
    pub ctx: bool,
}

fn check_expr(e: &Expr, vars: &HashMap<String, VarKind>, ctx: &str) -> Result<(), CodegenError> {
    match e {
        Expr::Num(c) => {
            if !c.is_finite() {
                return Err(CodegenError::NonFiniteLiteral { context: ctx.to_string() });
            }
            Ok(())
        }
        Expr::Var(n) => {
            if vars.contains_key(n) {
                Ok(())
            } else {
                Err(CodegenError::UnknownVar { name: n.clone(), context: ctx.to_string() })
            }
        }
        Expr::Neg(u) => check_expr(u, vars, ctx),
        Expr::Bin(_, l, r) => {
            check_expr(l, vars, ctx)?;
            check_expr(r, vars, ctx)
        }
        Expr::Call(f, args) => {
            let expected = match f.as_str() {
                "exp" | "ln" | "sqrt" | "abs" | "tanh" | "sigmoid" | "heaviside" | "sin" | "cos" | "rand_uniform"
                | "rand_normal" | "rand_shared" => 1,
                "min" | "max" | "pow" => 2,
                "clamp" => 3,
                _ => return Err(CodegenError::UnknownFunction { name: f.clone() }),
            };
            if args.len() != expected {
                return Err(CodegenError::BadArity { name: f.clone(), expected, got: args.len() });
            }
            if is_rng(f) {
                let is_param = matches!(&args[0], Expr::Var(n) if matches!(vars.get(n), Some(VarKind::Live(_) | VarKind::Baked(_))));
                if !is_param {
                    return Err(CodegenError::BadRngSeed { name: f.clone(), context: ctx.to_string() });
                }
            }
            args.iter().try_for_each(|a| check_expr(a, vars, ctx))
        }
        Expr::If(c, u, v) => {
            check_cond(c, vars, ctx)?;
            check_expr(u, vars, ctx)?;
            check_expr(v, vars, ctx)
        }
    }
}

fn check_cond(c: &Cond, vars: &HashMap<String, VarKind>, ctx: &str) -> Result<(), CodegenError> {
    match c {
        Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
            check_expr(a, vars, ctx)?;
            check_expr(b, vars, ctx)
        }
        Cond::And(x, y) | Cond::Or(x, y) => {
            check_cond(x, vars, ctx)?;
            check_cond(y, vars, ctx)
        }
        Cond::Not(x) => check_cond(x, vars, ctx),
    }
}

fn plasticity_shape(ir: &ComponentIr) -> Result<(), CodegenError> {
    let bad = |reason: String| Err(CodegenError::PlasticityShape { reason });
    if !ir.states.iter().any(|s| s.name == "w") {
        return bad("plasticity component needs a state 'w' (the per-synapse weight)".to_string());
    }
    if let Some(p) = ir.ports.iter().find(|p| p.ty == PortType::Spikes) {
        return bad(format!("plasticity component cannot have spike port '{}'", p.name));
    }
    if ir.ports.iter().filter(|p| p.dir == PortDir::Out).count() > 1 {
        return bad("plasticity component has more than one output port".to_string());
    }
    Ok(())
}

fn trigger_name(t: &Trigger) -> &'static str {
    match t {
        Trigger::When(_) => "When",
        Trigger::OnPre => "OnPre",
        Trigger::OnPost => "OnPost",
        Trigger::OnInputSpike(_) => "OnInputSpike",
    }
}

pub fn analyze<'a>(ir: &'a ComponentIr, opts: &GenOpts) -> Result<Model<'a>, CodegenError> {
    // 1. strings
    for (field, s) in [("id", &ir.id), ("version", &ir.version)] {
        if s.is_empty() || !s.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
            return Err(CodegenError::BadStringLiteral { field });
        }
    }
    // 2. identifiers
    let all_names: Vec<&str> = ir
        .params
        .iter()
        .map(|p| p.name.as_str())
        .chain(ir.states.iter().map(|s| s.name.as_str()))
        .chain(ir.ports.iter().map(|p| p.name.as_str()))
        .collect();
    for n in &all_names {
        if !valid_identifier(n) {
            return Err(CodegenError::BadIdentifier { name: n.to_string() });
        }
    }
    for n in &all_names {
        if RESERVED.contains(n) {
            return Err(CodegenError::ReservedName { name: n.to_string() });
        }
    }
    // 3. uniqueness
    let mut seen: HashSet<&str> = HashSet::new();
    for p in &ir.params {
        if !seen.insert(p.name.as_str()) {
            return Err(CodegenError::DuplicateName { name: p.name.clone() });
        }
    }
    for s in &ir.states {
        if !seen.insert(s.name.as_str()) {
            return Err(CodegenError::DuplicateName { name: s.name.clone() });
        }
    }
    let state_names: HashSet<&str> = ir.states.iter().map(|s| s.name.as_str()).collect();
    let mut bound_out: HashSet<&str> = HashSet::new();
    for p in &ir.ports {
        let binds_state = p.dir == PortDir::Out && p.ty != PortType::Spikes && state_names.contains(p.name.as_str());
        if binds_state {
            if !bound_out.insert(p.name.as_str()) {
                return Err(CodegenError::DuplicateName { name: p.name.clone() });
            }
        } else if !seen.insert(p.name.as_str()) {
            return Err(CodegenError::DuplicateName { name: p.name.clone() });
        }
    }
    // 4. max dt
    if !(ir.max_dt_ms.is_finite() && ir.max_dt_ms > 0.0) {
        return Err(CodegenError::BadMaxDt { value: ir.max_dt_ms });
    }
    // 5. param literals
    for p in &ir.params {
        let ok = p.default.is_finite() && p.min.is_none_or(f64::is_finite) && p.max.is_none_or(f64::is_finite);
        if !ok {
            return Err(CodegenError::NonFiniteLiteral { context: format!("param {}", p.name) });
        }
    }
    // 6. overrides
    let bad = |name: &str, reason: &str| CodegenError::BadOverride { name: name.to_string(), reason: reason.to_string() };
    let mut seen_ov: HashSet<&str> = HashSet::new();
    for (name, value) in &opts.param_overrides {
        let Some(p) = ir.params.iter().find(|p| &p.name == name) else {
            return Err(bad(name, "unknown param"));
        };
        if p.live {
            return Err(bad(name, "live param"));
        }
        if !seen_ov.insert(name.as_str()) {
            return Err(bad(name, "duplicate"));
        }
        if !value.is_finite() {
            return Err(bad(name, "not finite"));
        }
        if p.min.is_some_and(|m| *value < m) || p.max.is_some_and(|m| *value > m) {
            return Err(bad(name, "out of range"));
        }
    }
    // 7. out ports
    for p in &ir.ports {
        if p.dir == PortDir::Out && p.ty != PortType::Spikes && !state_names.contains(p.name.as_str()) {
            return Err(CodegenError::OutPortWithoutState { port: p.name.clone() });
        }
    }
    // 8. vars
    let states: Vec<String> = ir.states.iter().map(|s| s.name.clone()).collect();
    let live: Vec<(String, f64, Option<f64>, Option<f64>)> =
        ir.params.iter().filter(|p| p.live).map(|p| (p.name.clone(), p.default, p.min, p.max)).collect();
    let baked: Vec<(String, f64)> = ir
        .params
        .iter()
        .filter(|p| !p.live)
        .map(|p| {
            let v = opts.param_overrides.iter().find(|(n, _)| n == &p.name).map(|(_, v)| *v).unwrap_or(p.default);
            (p.name.clone(), v)
        })
        .collect();
    let in_ports: Vec<(String, PortType)> =
        ir.ports.iter().filter(|p| p.dir == PortDir::In && p.ty != PortType::Spikes).map(|p| (p.name.clone(), p.ty)).collect();
    let spike_in: Vec<String> =
        ir.ports.iter().filter(|p| p.dir == PortDir::In && p.ty == PortType::Spikes).map(|p| p.name.clone()).collect();
    let spike_out: Vec<String> =
        ir.ports.iter().filter(|p| p.dir == PortDir::Out && p.ty == PortType::Spikes).map(|p| p.name.clone()).collect();
    let out_ports: Vec<(String, PortType, usize)> = ir
        .ports
        .iter()
        .filter(|p| p.dir == PortDir::Out && p.ty != PortType::Spikes)
        .map(|p| {
            let col = states.iter().position(|s| s == &p.name).map(|i| i + 1).unwrap_or(0);
            (p.name.clone(), p.ty, col)
        })
        .collect();
    let mut vars: HashMap<String, VarKind> = HashMap::new();
    for (i, s) in states.iter().enumerate() {
        vars.insert(s.clone(), VarKind::State(i + 1));
    }
    for (i, p) in live.iter().enumerate() {
        vars.insert(p.0.clone(), VarKind::Live(i + 1));
    }
    for (i, p) in baked.iter().enumerate() {
        vars.insert(p.0.clone(), VarKind::Baked(i + 1));
    }
    for (i, p) in in_ports.iter().enumerate() {
        vars.insert(p.0.clone(), VarKind::Input(i + 1));
    }
    vars.insert("t".to_string(), VarKind::Time);
    vars.insert("dt".to_string(), VarKind::Dt);
    vars.insert("idx".to_string(), VarKind::Idx);
    vars.insert("pop_size".to_string(), VarKind::PopSize);

    // 9. expression checks
    for s in &ir.states {
        check_expr(&s.init, &vars, &format!("init {}", s.name))?;
    }
    for o in &ir.odes {
        check_expr(&o.rhs, &vars, &format!("ode {}", o.state))?;
    }
    for (idx, ev) in ir.events.iter().enumerate() {
        if let Trigger::When(c) = &ev.trigger {
            check_cond(c, &vars, &format!("event {idx} condition"))?;
        }
        for (j, ef) in ev.effects.iter().enumerate() {
            let ctx = format!("event {idx} effect {j}");
            match ef {
                Effect::Assign { value, .. } | Effect::AddTo { value, .. } => check_expr(value, &vars, &ctx)?,
                Effect::Refractory { duration } => check_expr(duration, &vars, &ctx)?,
                Effect::Emit { .. } => {}
            }
        }
    }
    // 10. init references
    for (k, s) in ir.states.iter().enumerate() {
        let mut bad_ref: Option<String> = None;
        walk_vars(&s.init, &mut |n| {
            if bad_ref.is_some() {
                return;
            }
            let illegal = match vars.get(n) {
                Some(VarKind::State(col)) => *col > k,
                Some(VarKind::Input(_) | VarKind::Time | VarKind::Dt) => true,
                _ => false,
            };
            if illegal {
                bad_ref = Some(n.to_string());
            }
        });
        if let Some(name) = bad_ref {
            return Err(CodegenError::InitRef { state: s.name.clone(), name });
        }
    }
    // 11. ODEs
    let mut ode_seen: HashSet<&str> = HashSet::new();
    for o in &ir.odes {
        if !state_names.contains(o.state.as_str()) {
            return Err(CodegenError::UnknownState { name: o.state.clone(), context: format!("ode {}", o.state) });
        }
        if !ode_seen.insert(o.state.as_str()) {
            return Err(CodegenError::DuplicateOde { state: o.state.clone() });
        }
    }
    // 12. effects
    for (idx, ev) in ir.events.iter().enumerate() {
        if let Trigger::OnInputSpike(port) = &ev.trigger {
            if !spike_in.contains(port) {
                return Err(CodegenError::BadPort { name: port.clone(), context: format!("event {idx} condition") });
            }
        }
        let is_when = matches!(ev.trigger, Trigger::When(_));
        for (j, ef) in ev.effects.iter().enumerate() {
            let ctx = format!("event {idx} effect {j}");
            match ef {
                Effect::Assign { state, .. } | Effect::AddTo { state, .. } => {
                    if !state_names.contains(state.as_str()) {
                        return Err(CodegenError::UnknownState { name: state.clone(), context: ctx });
                    }
                }
                Effect::Emit { port } => {
                    if !is_when {
                        return Err(CodegenError::EffectNotAllowed { effect: "Emit", trigger: trigger_name(&ev.trigger) });
                    }
                    if !spike_out.contains(port) {
                        return Err(CodegenError::BadPort { name: port.clone(), context: ctx });
                    }
                }
                Effect::Refractory { .. } => {
                    if !is_when {
                        return Err(CodegenError::EffectNotAllowed { effect: "Refractory", trigger: trigger_name(&ev.trigger) });
                    }
                }
            }
        }
    }
    // 13. normalize (pow -> Bin(Pow)) and number rand_* call sites in the fixed IR order of loader
    // contract 0.9: inits (state order), ODEs (ir.odes order), events (condition, then effects).
    let mut site = 0usize;
    let inits: Vec<Expr> = ir.states.iter().map(|s| normalize_sites(&s.init, &mut site)).collect();
    let ode_norm: Vec<Expr> = ir.odes.iter().map(|o| normalize_sites(&o.rhs, &mut site)).collect();
    let odes: Vec<(String, Expr)> = ir
        .states
        .iter()
        .filter_map(|s| ir.odes.iter().position(|o| o.state == s.name).map(|k| (s.name.clone(), ode_norm[k].clone())))
        .collect();
    let mut events: Vec<EventRule> = Vec::with_capacity(ir.events.len());
    for ev in &ir.events {
        let trigger = match &ev.trigger {
            Trigger::When(c) => Trigger::When(normalize_cond_sites(c, &mut site)),
            other => other.clone(),
        };
        let effects = ev
            .effects
            .iter()
            .map(|ef| match ef {
                Effect::Assign { state, value } => Effect::Assign { state: state.clone(), value: normalize_sites(value, &mut site) },
                Effect::AddTo { state, value } => Effect::AddTo { state: state.clone(), value: normalize_sites(value, &mut site) },
                Effect::Refractory { duration } => Effect::Refractory { duration: normalize_sites(duration, &mut site) },
                Effect::Emit { port } => Effect::Emit { port: port.clone() },
            })
            .collect();
        events.push(EventRule { trigger, effects });
    }
    let uses = |e: &Expr| calls_any(e, &is_rng) || contains_var(e, "idx") || contains_var(e, "pop_size");
    let ctx = inits.iter().any(uses)
        || odes.iter().any(|(_, e)| uses(e))
        || events.iter().any(|ev| {
            let in_cond = match &ev.trigger {
                Trigger::When(c) => cond_calls_any(c, &is_rng) || cond_contains_var(c, "idx") || cond_contains_var(c, "pop_size"),
                _ => false,
            };
            in_cond
                || ev.effects.iter().any(|ef| match ef {
                    Effect::Assign { value, .. } | Effect::AddTo { value, .. } => uses(value),
                    Effect::Refractory { duration } => uses(duration),
                    Effect::Emit { .. } => false,
                })
        });
    // 14. exact-linear admissibility
    let solver = opts.solver_override.unwrap_or(ir.solver);
    if solver == Solver::ExactLinear {
        for (x, rhs) in &odes {
            let nl = |reason: String| CodegenError::NotExactLinear { state: x.clone(), reason };
            let Some((a, b)) = lin(rhs, x) else {
                return Err(nl(format!("rhs is not affine in {x}")));
            };
            for coef in [&a, &b] {
                let d = crate::expr::deps(coef, &vars);
                if let Some(s) = d.states.iter().next() {
                    return Err(nl(format!("coefficient depends on state {s}")));
                }
                if d.time {
                    return Err(nl("coefficient depends on time t".to_string()));
                }
            }
        }
    }
    // 15. clamped
    let mut clamped = BTreeSet::new();
    let mut has_refractory = false;
    for ev in &events {
        let has_ref = ev.effects.iter().any(|e| matches!(e, Effect::Refractory { .. }));
        has_refractory |= has_ref;
        if has_ref && matches!(ev.trigger, Trigger::When(_)) {
            for e in &ev.effects {
                if let Effect::Assign { state, .. } = e {
                    clamped.insert(state.clone());
                }
            }
        }
    }
    // 17. plasticity shape (CONTRACT A4): one instance per synapse, a weight state `w`, no spike
    // ports, at most one non-spike output port. In ports are post-neuron state reads (engine binds).
    if ir.kind == Kind::Plasticity {
        plasticity_shape(ir)?;
    }
    // 16. hash
    let hash = content_hash(ir, solver, &baked);
    let module_name = format!("BN_{}_{}", sanitize_id(&ir.id), hash);
    Ok(Model {
        ir,
        solver,
        hash,
        module_name,
        states,
        live,
        baked,
        in_ports,
        spike_in,
        spike_out,
        out_ports,
        vars,
        odes,
        inits,
        events,
        clamped,
        has_refractory,
        ctx,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{exp_cond, izh, lif};
    use bionet_core::ir::{BinOp, Ode};

    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }
    fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
        Expr::Bin(op, Box::new(l), Box::new(r))
    }
    fn err(ir: &ComponentIr) -> CodegenError {
        analyze(ir, &GenOpts::default()).err().expect("expected an error")
    }
    fn err_opts(ir: &ComponentIr, opts: &GenOpts) -> CodegenError {
        analyze(ir, opts).err().expect("expected an error")
    }
    fn ov(name: &str, v: f64) -> GenOpts {
        GenOpts { solver_override: None, param_overrides: vec![(name.into(), v)] }
    }

    #[test]
    fn err_bad_identifier() {
        let mut ir = lif();
        ir.params[0].name = "2x".into();
        assert_eq!(err(&ir), CodegenError::BadIdentifier { name: "2x".into() });
    }
    #[test]
    fn err_reserved() {
        let mut ir = lif();
        ir.states[0].name = "t".into();
        assert_eq!(err(&ir), CodegenError::ReservedName { name: "t".into() });
    }
    #[test]
    fn err_duplicate() {
        let mut ir = lif();
        ir.params[0].name = "v".into();
        assert_eq!(err(&ir), CodegenError::DuplicateName { name: "v".into() });
    }
    #[test]
    fn err_bad_string() {
        let mut ir = lif();
        ir.id = "a\nb".into();
        assert_eq!(err(&ir), CodegenError::BadStringLiteral { field: "id" });
        let mut ir = lif();
        ir.version = String::new();
        assert_eq!(err(&ir), CodegenError::BadStringLiteral { field: "version" });
    }
    #[test]
    fn err_unknown_var() {
        let mut ir = lif();
        ir.odes[0].rhs = v("foo");
        assert_eq!(err(&ir), CodegenError::UnknownVar { name: "foo".into(), context: "ode v".into() });
    }
    #[test]
    fn err_unknown_state() {
        let mut ir = lif();
        ir.events[0].effects[0] = Effect::Assign { state: "w".into(), value: v("v_reset") };
        assert_eq!(err(&ir), CodegenError::UnknownState { name: "w".into(), context: "event 0 effect 0".into() });
    }
    #[test]
    fn err_duplicate_ode() {
        let mut ir = lif();
        ir.odes.push(Ode { state: "v".into(), rhs: v("v") });
        assert_eq!(err(&ir), CodegenError::DuplicateOde { state: "v".into() });
    }
    #[test]
    fn err_unknown_function() {
        let mut ir = lif();
        ir.odes[0].rhs = Expr::Call("tan".into(), vec![v("v")]);
        assert_eq!(err(&ir), CodegenError::UnknownFunction { name: "tan".into() });
    }
    fn call(f: &str, args: Vec<Expr>) -> Expr {
        Expr::Call(f.into(), args)
    }
    #[test]
    fn whitelist_a1_arity() {
        for f in ["sin", "cos", "rand_uniform", "rand_normal", "rand_shared"] {
            let mut ir = lif();
            ir.odes[0].rhs = call(f, vec![v("tau_m"), v("tau_m")]);
            assert_eq!(err(&ir), CodegenError::BadArity { name: f.into(), expected: 1, got: 2 });
        }
        let mut ir = lif();
        ir.solver = Solver::Euler;
        ir.odes[0].rhs = bin(BinOp::Mul, call("sin", vec![v("v")]), call("rand_normal", vec![v("c_m")]));
        assert!(analyze(&ir, &GenOpts::default()).is_ok());
    }
    #[test]
    fn err_bad_rng_seed() {
        for arg in [Expr::Num(3.0), v("v"), v("i_syn"), v("t"), v("idx")] {
            let mut ir = lif();
            ir.events[0].effects[0] = Effect::Assign { state: "v".into(), value: call("rand_uniform", vec![arg.clone()]) };
            assert_eq!(
                err(&ir),
                CodegenError::BadRngSeed { name: "rand_uniform".into(), context: "event 0 effect 0".into() },
                "{arg:?}"
            );
        }
        let mut ir = lif();
        ir.odes[0].rhs = call("rand_shared", vec![v("nope")]);
        assert_eq!(err(&ir), CodegenError::BadRngSeed { name: "rand_shared".into(), context: "ode v".into() });
    }
    #[test]
    fn err_reserved_instance_vars() {
        for n in ["idx", "pop_size"] {
            let mut ir = lif();
            ir.params[1].name = n.into();
            assert_eq!(err(&ir), CodegenError::ReservedName { name: n.into() });
        }
    }
    #[test]
    fn instance_vars_allowed_in_init() {
        let mut ir = lif();
        ir.states[0].init = bin(BinOp::Add, v("v_rest"), bin(BinOp::Mul, v("idx"), v("pop_size")));
        let m = analyze(&ir, &GenOpts::default()).ok().unwrap();
        assert!(m.ctx);
        assert!(!analyze(&lif(), &GenOpts::default()).ok().unwrap().ctx);
    }
    /// Site numbering: inits (state order), ODEs (ir.odes order), events (condition, effects), pre-order.
    #[test]
    fn rng_site_numbering() {
        let ru = |s: &str| call("rand_uniform", vec![v(s)]);
        let numbered = |f: &str, s: &str, k: f64| call(f, vec![v(s), Expr::Num(k)]);
        let mut ir = izh();
        ir.solver = Solver::Euler;
        // izh params: a, b, c, d (dimensionless live params), states v, u
        ir.states[0].init = bin(BinOp::Add, ru("a"), call("exp", vec![call("rand_normal", vec![v("b")])]));
        ir.states[1].init = ru("c");
        // ir.odes is ordered u, v: numbering must follow ir.odes, not state order
        ir.odes.reverse();
        let (first, second) = (ir.odes[0].state.clone(), ir.odes[1].state.clone());
        ir.odes[0].rhs = bin(BinOp::Add, ir.odes[0].rhs.clone(), call("rand_shared", vec![v("d")]));
        ir.odes[1].rhs = bin(BinOp::Add, ir.odes[1].rhs.clone(), ru("a"));
        ir.events[0].trigger = Trigger::When(Cond::And(
            Box::new(Cond::Ge(v("v"), v("v_peak"))),
            Box::new(Cond::Lt(ru("b"), Expr::Num(2.0))),
        ));
        ir.events[0].effects.push(Effect::AddTo {
            state: "u".into(),
            value: Expr::If(Box::new(Cond::Gt(ru("c"), Expr::Num(0.5))), Box::new(ru("d")), Box::new(ru("a"))),
        });
        let m = analyze(&ir, &GenOpts::default()).ok().unwrap();
        assert!(m.ctx);
        assert_eq!(m.inits[0], bin(BinOp::Add, numbered("rand_uniform", "a", 0.0), call("exp", vec![numbered("rand_normal", "b", 1.0)])));
        assert_eq!(m.inits[1], numbered("rand_uniform", "c", 2.0));
        let rhs = |s: &str| m.odes.iter().find(|o| o.0 == s).unwrap().1.clone();
        assert!(crate::expr::calls_any(&rhs(&first), &|f| f == "rand_shared"));
        let Expr::Bin(_, _, r) = rhs(&first) else { panic!() };
        assert_eq!(*r, numbered("rand_shared", "d", 3.0));
        let Expr::Bin(_, _, r) = rhs(&second) else { panic!() };
        assert_eq!(*r, numbered("rand_uniform", "a", 4.0));
        let Trigger::When(Cond::And(_, c)) = &m.events[0].trigger else { panic!() };
        assert_eq!(**c, Cond::Lt(numbered("rand_uniform", "b", 5.0), Expr::Num(2.0)));
        let Effect::AddTo { value: Expr::If(c, x, y), .. } = m.events[0].effects.last().unwrap() else { panic!() };
        assert_eq!(**c, Cond::Gt(numbered("rand_uniform", "c", 6.0), Expr::Num(0.5)));
        assert_eq!((&**x, &**y), (&numbered("rand_uniform", "d", 7.0), &numbered("rand_uniform", "a", 8.0)));
    }
    #[test]
    fn err_bad_arity() {
        let mut ir = lif();
        ir.odes[0].rhs = Expr::Call("exp".into(), vec![v("v"), v("v")]);
        assert_eq!(err(&ir), CodegenError::BadArity { name: "exp".into(), expected: 1, got: 2 });
    }
    #[test]
    fn err_non_finite() {
        let mut ir = lif();
        ir.odes[0].rhs = Expr::Num(f64::NAN);
        assert_eq!(err(&ir), CodegenError::NonFiniteLiteral { context: "ode v".into() });
        let mut ir = lif();
        ir.params[0].default = f64::INFINITY;
        assert_eq!(err(&ir), CodegenError::NonFiniteLiteral { context: "param tau_m".into() });
    }
    #[test]
    fn err_not_exact_linear_nonlinear() {
        let mut ir = izh();
        ir.solver = Solver::ExactLinear;
        assert_eq!(
            err(&ir),
            CodegenError::NotExactLinear { state: "v".into(), reason: "rhs is not affine in v".into() }
        );
    }
    #[test]
    fn err_not_exact_linear_state_dep() {
        let mut ir = exp_cond();
        ir.states.push(StateDeclHelper::g2());
        ir.odes[0].rhs = bin(BinOp::Mul, Expr::Neg(Box::new(v("g"))), v("g2"));
        assert_eq!(
            err(&ir),
            CodegenError::NotExactLinear { state: "g".into(), reason: "coefficient depends on state g2".into() }
        );
    }
    struct StateDeclHelper;
    impl StateDeclHelper {
        fn g2() -> bionet_core::ir::StateDecl {
            bionet_core::ir::StateDecl {
                name: "g2".into(),
                dim: bionet_core::units::Dim::CONDUCTANCE,
                unit_label: "nS".into(),
                init: Expr::Num(0.0),
                doc: String::new(),
            }
        }
    }
    #[test]
    fn err_not_exact_linear_time() {
        let mut ir = lif();
        ir.odes[0].rhs = bin(BinOp::Add, bin(BinOp::Div, bin(BinOp::Sub, v("v_rest"), v("v")), v("tau_m")), v("t"));
        match err(&ir) {
            CodegenError::NotExactLinear { state, reason } => {
                assert_eq!(state, "v");
                assert!(reason.contains("time"), "{reason}");
            }
            e => panic!("{e:?}"),
        }
    }
    #[test]
    fn err_out_port_without_state() {
        let mut ir = exp_cond();
        ir.ports[0].name = "gg".into();
        assert_eq!(err(&ir), CodegenError::OutPortWithoutState { port: "gg".into() });
    }
    #[test]
    fn err_bad_port_emit() {
        let mut ir = lif();
        ir.events[0].effects[1] = Effect::Emit { port: "i_syn".into() };
        assert_eq!(err(&ir), CodegenError::BadPort { name: "i_syn".into(), context: "event 0 effect 1".into() });
    }
    #[test]
    fn err_emit_in_on_pre() {
        let mut ir = exp_cond();
        ir.events[0].effects.push(Effect::Emit { port: "x".into() });
        assert_eq!(err(&ir), CodegenError::EffectNotAllowed { effect: "Emit", trigger: "OnPre" });
    }
    #[test]
    fn err_refractory_in_on_post() {
        let mut ir = exp_cond();
        ir.events[0].trigger = Trigger::OnPost;
        ir.events[0].effects.push(Effect::Refractory { duration: Expr::Num(1.0) });
        assert_eq!(err(&ir), CodegenError::EffectNotAllowed { effect: "Refractory", trigger: "OnPost" });
    }
    #[test]
    fn err_bad_input_spike_port() {
        let mut ir = lif();
        ir.events.push(EventRule { trigger: Trigger::OnInputSpike("nope".into()), effects: vec![] });
        assert_eq!(err(&ir), CodegenError::BadPort { name: "nope".into(), context: "event 1 condition".into() });
    }
    #[test]
    fn err_init_ref_forward() {
        let mut ir = izh();
        ir.states[0].init = v("u");
        assert_eq!(err(&ir), CodegenError::InitRef { state: "v".into(), name: "u".into() });
    }
    #[test]
    fn err_init_ref_input() {
        let mut ir = lif();
        ir.states[0].init = v("i_syn");
        assert_eq!(err(&ir), CodegenError::InitRef { state: "v".into(), name: "i_syn".into() });
    }
    #[test]
    fn err_bad_max_dt() {
        for bad in [0.0, f64::NAN] {
            let mut ir = lif();
            ir.max_dt_ms = bad;
            assert!(matches!(err(&ir), CodegenError::BadMaxDt { .. }));
        }
    }
    #[test]
    fn err_override_unknown() {
        assert_eq!(err_opts(&lif(), &ov("zzz", 1.0)), CodegenError::BadOverride { name: "zzz".into(), reason: "unknown param".into() });
    }
    #[test]
    fn err_override_live() {
        assert_eq!(err_opts(&lif(), &ov("tau_m", 10.0)), CodegenError::BadOverride { name: "tau_m".into(), reason: "live param".into() });
    }
    #[test]
    fn err_override_duplicate() {
        let o = GenOpts { solver_override: None, param_overrides: vec![("c_m".into(), 300.0), ("c_m".into(), 300.0)] };
        assert_eq!(err_opts(&lif(), &o), CodegenError::BadOverride { name: "c_m".into(), reason: "duplicate".into() });
    }
    #[test]
    fn err_override_nan() {
        assert_eq!(err_opts(&lif(), &ov("c_m", f64::NAN)), CodegenError::BadOverride { name: "c_m".into(), reason: "not finite".into() });
    }
    #[test]
    fn err_override_range() {
        assert_eq!(err_opts(&lif(), &ov("c_m", 5000.0)), CodegenError::BadOverride { name: "c_m".into(), reason: "out of range".into() });
    }
    #[test]
    fn ok_clamped_set() {
        let ir = lif();
        let m = analyze(&ir, &GenOpts::default()).ok().unwrap();
        assert_eq!(m.clamped.iter().collect::<Vec<_>>(), vec!["v"]);
        assert!(m.has_refractory);
    }
    /// exp_cond as a plasticity component: param w0, per-synapse state w, out port g.
    fn plast() -> ComponentIr {
        let mut ir = exp_cond();
        ir.kind = Kind::Plasticity;
        ir.params[1].name = "w0".into();
        let mut w = StateDeclHelper::g2();
        w.name = "w".into();
        w.init = v("w0");
        ir.states.push(w);
        ir
    }
    #[test]
    fn plasticity_shape_rules() {
        assert!(analyze(&plast(), &GenOpts::default()).is_ok());
        let mut ir = plast();
        ir.states[1].name = "k".into();
        ir.events[0].effects[0] = Effect::AddTo { state: "g".into(), value: v("k") };
        assert_eq!(err(&ir), CodegenError::PlasticityShape { reason: "plasticity component needs a state 'w' (the per-synapse weight)".into() });
        let mut ir = plast();
        ir.ports.push(bionet_core::ir::PortDecl { name: "s".into(), dir: PortDir::Out, ty: PortType::Spikes });
        assert_eq!(err(&ir), CodegenError::PlasticityShape { reason: "plasticity component cannot have spike port 's'".into() });
        let mut ir = plast();
        ir.ports.push(bionet_core::ir::PortDecl { name: "w".into(), dir: PortDir::Out, ty: PortType::Conductance });
        assert_eq!(err(&ir), CodegenError::PlasticityShape { reason: "plasticity component has more than one output port".into() });
        let mut syn = plast();
        syn.kind = Kind::Synapse;
        syn.states[1].name = "k".into();
        syn.events[0].effects[0] = Effect::AddTo { state: "g".into(), value: v("k") };
        assert!(analyze(&syn, &GenOpts::default()).is_ok());
    }
    #[test]
    fn ok_izh_clamped_empty() {
        let ir = izh();
        let m = analyze(&ir, &GenOpts::default()).ok().unwrap();
        assert!(m.clamped.is_empty());
        assert!(!m.has_refractory);
    }
}
