//! Reserved names, the function whitelist, fuzzy suggestions and defense-in-depth IR validation.
use bionet_core::ir::{ComponentIr, Cond, Effect, Expr, Kind, Trigger};
use bionet_core::ports::{PortDir, PortType};
use std::collections::HashSet;

/// The expression whitelist: the 11 functions documented in `bionet_core::ir::Expr::Call`, then the
/// CONTRACT Amendment A1 additions (`sin`, `cos` and the counter-based `rand_*` draws).
pub const ALLOWED_FUNCTIONS: [(&str, usize); 16] = [
    ("exp", 1),
    ("ln", 1),
    ("sqrt", 1),
    ("abs", 1),
    ("min", 2),
    ("max", 2),
    ("pow", 2),
    ("tanh", 1),
    ("sigmoid", 1),
    ("heaviside", 1),
    ("clamp", 3),
    ("sin", 1),
    ("cos", 1),
    ("rand_uniform", 1),
    ("rand_normal", 1),
    ("rand_shared", 1),
];

/// Counter-based random draws (A1). Their single argument must name a dimensionless parameter (the seed).
pub const RNG_FUNCTIONS: [&str; 3] = ["rand_uniform", "rand_normal", "rand_shared"];

/// Reserved per-instance variables (A1): 0-based instance index and population size, both dimensionless.
pub const INSTANCE_VARS: [&str; 2] = ["idx", "pop_size"];

pub fn is_rng_function(name: &str) -> bool {
    RNG_FUNCTIONS.contains(&name)
}

const KEYWORDS: [&str; 12] =
    ["if", "then", "else", "and", "or", "not", "t", "dt", "idx", "pop_size", "emit", "refractory"];

pub(crate) fn is_reserved(name: &str) -> bool {
    KEYWORDS.contains(&name) || crate::units::is_unit_name(name) || function_arity(name).is_some()
}

pub(crate) fn function_arity(name: &str) -> Option<usize> {
    ALLOWED_FUNCTIONS.iter().find(|f| f.0 == name).map(|f| f.1)
}

pub(crate) fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Closest candidate within distance 2 (not equal to `name`); ties go to the first.
pub(crate) fn suggest<'a>(name: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<(usize, &'a str)> = None;
    for &c in candidates {
        if c == name {
            continue;
        }
        let d = levenshtein(name, c);
        if d > 2 {
            continue;
        }
        match best {
            Some((bd, _)) if d >= bd => {}
            _ => best = Some((d, c)),
        }
    }
    best.map(|b| b.1)
}

struct V<'a> {
    vars: HashSet<&'a str>,
    /// Parameters of dimension NONE (valid RNG seeds).
    seeds: HashSet<&'a str>,
    states: HashSet<&'a str>,
    out_spikes: HashSet<&'a str>,
    in_spikes: HashSet<&'a str>,
    msgs: Vec<String>,
}

impl V<'_> {
    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Num(_) => {}
            Expr::Var(n) => {
                if !self.vars.contains(n.as_str()) {
                    self.msgs.push(format!("unknown variable '{n}'"));
                }
            }
            Expr::Neg(a) => self.expr(a),
            Expr::Bin(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Call(f, args) => {
                match function_arity(f) {
                    None => self.msgs.push(format!("function '{f}' is not allowed")),
                    Some(n) if n != args.len() => {
                        self.msgs.push(format!("function '{f}' takes {n} argument(s), got {}", args.len()))
                    }
                    Some(_) => {}
                }
                if is_rng_function(f) && !matches!(args.as_slice(), [Expr::Var(n)] if self.seeds.contains(n.as_str())) {
                    self.msgs.push(format!("seed of '{f}' must be a dimensionless parameter name"));
                }
                for a in args {
                    self.expr(a);
                }
            }
            Expr::If(c, a, b) => {
                self.cond(c);
                self.expr(a);
                self.expr(b);
            }
        }
    }
    fn cond(&mut self, c: &Cond) {
        match c {
            Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Cond::And(a, b) | Cond::Or(a, b) => {
                self.cond(a);
                self.cond(b);
            }
            Cond::Not(a) => self.cond(a),
        }
    }
    fn state_target(&mut self, n: &str) {
        if !self.states.contains(n) {
            self.msgs.push(format!("'{n}' is not a state"));
        }
    }
}

/// Defense in depth for IR that did not come from text (JSON, documents). No dimension checks.
/// Traversal order: state inits, ODEs (target then rhs), events (trigger then effects in order).
pub fn validate_ir(ir: &ComponentIr) -> Vec<String> {
    let mut v = V {
        vars: ["t", "dt", "idx", "pop_size"].into_iter().collect(),
        seeds: HashSet::new(),
        states: HashSet::new(),
        out_spikes: HashSet::new(),
        in_spikes: HashSet::new(),
        msgs: Vec::new(),
    };
    for p in &ir.params {
        v.vars.insert(&p.name);
        if p.dim == bionet_core::units::Dim::NONE {
            v.seeds.insert(&p.name);
        }
    }
    for s in &ir.states {
        v.vars.insert(&s.name);
        v.states.insert(&s.name);
    }
    for p in &ir.ports {
        match (p.dir, p.ty) {
            (PortDir::In, PortType::Spikes) => {
                v.in_spikes.insert(&p.name);
            }
            (PortDir::In, _) => {
                v.vars.insert(&p.name);
            }
            (PortDir::Out, PortType::Spikes) => {
                v.out_spikes.insert(&p.name);
            }
            _ => {}
        }
    }
    for s in &ir.states {
        v.expr(&s.init);
    }
    for o in &ir.odes {
        v.state_target(&o.state);
        v.expr(&o.rhs);
    }
    for ev in &ir.events {
        match &ev.trigger {
            Trigger::When(c) => v.cond(c),
            Trigger::OnPre | Trigger::OnPost => {}
            Trigger::OnInputSpike(p) => {
                if !v.in_spikes.contains(p.as_str()) {
                    v.msgs.push(format!("'{p}' is not an input spike port"));
                }
            }
        }
        for ef in &ev.effects {
            match ef {
                Effect::Assign { state, value } | Effect::AddTo { state, value } => {
                    v.state_target(state);
                    v.expr(value);
                }
                Effect::Emit { port } => {
                    if !v.out_spikes.contains(port.as_str()) {
                        v.msgs.push(format!("'{port}' is not an output spike port"));
                    }
                }
                Effect::Refractory { duration } => v.expr(duration),
            }
        }
    }
    if ir.kind == Kind::Plasticity {
        v.msgs.extend(plasticity_shape_msgs(ir));
    }
    v.msgs
}

/// CONTRACT A4 shape of a plasticity component (same rules as E0212; codegen uses the same texts).
pub fn plasticity_shape_msgs(ir: &ComponentIr) -> Vec<String> {
    let mut msgs = Vec::new();
    if !ir.states.iter().any(|s| s.name == "w") {
        msgs.push("plasticity component needs a state 'w' (the per-synapse weight)".to_string());
    }
    for p in ir.ports.iter().filter(|p| p.ty == PortType::Spikes) {
        msgs.push(format!("plasticity component cannot have spike port '{}'", p.name));
    }
    if ir.ports.iter().filter(|p| p.dir == PortDir::Out && p.ty != PortType::Spikes).count() > 1 {
        msgs.push("plasticity component has more than one output port".to_string());
    }
    msgs
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::units::Dim;

    #[test]
    fn reserved() {
        for n in "if then else and or not t dt idx pop_size emit refractory ms s mV V pA nA nS uS pF nF Hz kHz dimensionless exp ln sqrt abs min max pow tanh sigmoid heaviside clamp sin cos rand_uniform rand_normal rand_shared".split(' ') {
            assert!(is_reserved(n), "{n}");
        }
        for n in ["d", "rate", "id", "tau", "seed", "index", "tan"] {
            assert!(!is_reserved(n), "{n}");
        }
    }

    #[test]
    fn arity() {
        assert_eq!(function_arity("exp"), Some(1));
        assert_eq!(function_arity("clamp"), Some(3));
        assert_eq!(function_arity("min"), Some(2));
        assert_eq!(function_arity("sin"), Some(1));
        assert_eq!(function_arity("rand_shared"), Some(1));
        assert_eq!(function_arity("tan"), None);
        assert!(is_rng_function("rand_normal") && !is_rng_function("sin"));
    }

    #[test]
    fn levenshtein_cases() {
        assert_eq!(levenshtein("v_rst", "v_rest"), 1);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("kitten", "sitting"), 3);
    }

    #[test]
    fn suggest_cases() {
        assert_eq!(suggest("v_rst", &["tau", "v_rest", "v"]), Some("v_rest"));
        assert_eq!(suggest("zzzz", &["tau"]), None);
    }

    #[test]
    fn format_dim_cases() {
        use crate::format_dim;
        assert_eq!(format_dim(Dim::NONE), "dimensionless");
        assert_eq!(format_dim(Dim::TIME), "time [ms]");
        assert_eq!(format_dim(Dim::VOLTAGE), "voltage [mV]");
        assert_eq!(format_dim(Dim::CURRENT), "current [pA]");
        assert_eq!(format_dim(Dim::CONDUCTANCE), "conductance [nS]");
        assert_eq!(format_dim(Dim::CAPACITANCE), "capacitance [pF]");
        assert_eq!(format_dim(Dim::RATE), "rate [1/ms]");
        assert_eq!(format_dim(Dim([-1, 1, 0])), "mV/ms");
        assert_eq!(format_dim(Dim([0, 2, 0])), "mV^2");
        assert_eq!(format_dim(Dim([-2, 0, 0])), "1/ms^2");
        assert_eq!(format_dim(Dim([0, -1, 0])), "1/mV");
        assert_eq!(format_dim(Dim([1, 1, 0])), "mV*ms");
        assert_eq!(format_dim(Dim([-1, -1, 1])), "pA/(mV*ms)");
    }
}
