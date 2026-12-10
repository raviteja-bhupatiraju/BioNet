//! Dependency-free lint of the component files: text hygiene, didactic completeness counts, and the
//! exact interface lines of docs/plans/library.md section 3.6.
use crate::common::*;

/// Sorted file stems; components/ must contain exactly these files (plus the .bn extension).
const STEMS: [&str; 5] = ["exp_cond", "exp_cond_stdp", "lif", "poisson", "surrogate_lif"];

fn text(stem: &str) -> String {
    read(&format!("components/{stem}.bn"))
}

/// Whitespace-normalised line.
fn squash(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whitespace-normalised part of a line before its first double quote (drops the doc string).
fn head(line: &str) -> String {
    squash(line.split('"').next().unwrap_or(""))
}

/// Trimmed lines starting with `prefix`, each normalised with `f`.
fn lines_with(text: &str, prefix: &str, f: fn(&str) -> String) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| l.starts_with(prefix)).map(f).collect()
}

struct Iface {
    stem: &'static str,
    kind: &'static str,
    header: &'static str,
    solver: &'static str,
    params: &'static [&'static str],
    states: &'static [&'static str],
    ports: &'static [&'static str],
    odes: &'static [&'static str],
    events: &'static [&'static str],
}

const SYN_PORTS: &[&str] = &["port in pre : Spikes;", "port in v_post : Voltage;", "port out i_syn : Current;"];
const NEURON_PORTS: &[&str] = &["port in i_syn : Current;", "port out spikes : Spikes;"];
const LIF_ODE: &[&str] = &["d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m;"];

const IFACES: [Iface; 5] = [
    Iface {
        stem: "lif",
        kind: "neuron",
        header: "id \"bionet.lif\"; version \"0.1.0\"; rung 4; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_m : ms = 20 [1 .. 200] live",
            "param c_m : pF = 250 [1 .. 10000] live",
            "param v_rest : mV = -65 [-100 .. 0] live",
            "param v_reset : mV = -70 [-100 .. 0] live",
            "param v_th : mV = -50 [-100 .. 20] live",
            "param t_ref : ms = 2 [0 .. 50] live",
            "param i_e : pA = 0 [-5000 .. 5000] live",
        ],
        states: &["state v : mV = v_rest"],
        ports: NEURON_PORTS,
        odes: LIF_ODE,
        events: &["on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }"],
    },
    Iface {
        stem: "poisson",
        kind: "input",
        header: "id \"bionet.poisson\"; version \"0.1.0\"; rung 1; differentiable none;",
        solver: "solver exact_linear; max_dt 1 ms;",
        params: &["param rate : 1/ms = 0.01 [0 .. 1] live", "param t_start : ms = 0 [0 .. 1e7] live", "param t_stop : ms = 1e7 [0 .. 1e7] live"],
        states: &[],
        ports: &["port out spikes : Spikes;"],
        odes: &[],
        events: &[],
    },
    Iface {
        stem: "exp_cond",
        kind: "synapse",
        header: "id \"bionet.exp_cond\"; version \"0.1.0\"; rung 3; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &["param tau_syn : ms = 5 [0.1 .. 100] live", "param e_rev : mV = 0 [-100 .. 50] live"],
        states: &["state g : nS = 0 nS", "state w : nS = 0 nS"],
        ports: SYN_PORTS,
        odes: &["d(g)/dt = -g/tau_syn;"],
        events: &["on pre { g += w; }"],
    },
    Iface {
        stem: "exp_cond_stdp",
        kind: "synapse",
        header: "id \"bionet.exp_cond_stdp\"; version \"0.1.0\"; rung 4; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_syn : ms = 5 [0.1 .. 100] live",
            "param e_rev : mV = 0 [-100 .. 50] live",
            "param tau_plus : ms = 20 [1 .. 200] live",
            "param tau_minus : ms = 20 [1 .. 200] live",
            "param a_plus : nS = 0.01 [0 .. 1] live",
            "param a_minus : nS = 0.012 [0 .. 1] live",
            "param w_min : nS = 0 [0 .. 100] live",
            "param w_max : nS = 5 [0 .. 100] live",
        ],
        states: &["state g : nS = 0 nS", "state w : nS = 0 nS", "state x_pre : 1 = 0", "state y_post : 1 = 0"],
        ports: SYN_PORTS,
        odes: &["d(g)/dt = -g/tau_syn;", "d(x_pre)/dt = -x_pre/tau_plus;", "d(y_post)/dt = -y_post/tau_minus;"],
        events: &[
            "on pre { g += w; w = clamp(w - a_minus * y_post, w_min, w_max); x_pre += 1; }",
            "on post { w = clamp(w + a_plus * x_pre, w_min, w_max); y_post += 1; }",
        ],
    },
    Iface {
        stem: "surrogate_lif",
        kind: "neuron",
        header: "id \"bionet.surrogate_lif\"; version \"0.1.0\"; rung 5; differentiable surrogate;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_m : ms = 20 [1 .. 200] live",
            "param c_m : pF = 250 [1 .. 10000] live",
            "param v_rest : mV = -65 [-100 .. 0] live",
            "param v_reset : mV = -70 [-100 .. 0] live",
            "param v_th : mV = -50 [-100 .. 20] live",
            "param i_e : pA = 0 [-5000 .. 5000] live",
            "param sg_width : mV = 1 [0.01 .. 20] live",
        ],
        states: &["state v : mV = v_rest"],
        ports: NEURON_PORTS,
        odes: LIF_ODE,
        events: &["on when v >= v_th { v = v_reset; emit spikes; }"],
    },
];

#[test]
fn components_directory_contains_library() {
    let names: Vec<String> = std::fs::read_dir(repo().join("components"))
        .expect("components/ directory")
        .map(|e| e.expect("directory entry").file_name().to_string_lossy().into_owned())
        .collect();
    for s in STEMS {
        assert!(names.contains(&format!("{s}.bn")), "components/ must contain {s}.bn");
        assert!(std::fs::read(repo().join("components").join(format!("{s}.bn"))).is_ok(), "{s}.bn unreadable");
    }
}

#[test]
fn components_text_lint() {
    for stem in STEMS {
        let t = text(stem);
        let name = format!("{stem}.bn");
        assert!(t.is_ascii(), "{name}: non-ASCII character");
        assert!(!t.contains('\\'), "{name}: backslash");
        assert!(t.ends_with("}\n"), "{name}: must end with the closing brace and one newline");
        for (k, line) in t.lines().enumerate() {
            assert_eq!(line.matches('"').count() % 2, 0, "{name}:{}: unbalanced quotes", k + 1);
            if line.trim_start().starts_with("//") {
                assert!(!line.contains('"'), "{name}:{}: no double quotes in comments", k + 1);
            }
        }
        for line in t.lines().map(str::trim) {
            if line.starts_with("param ") || line.starts_with("state ") {
                assert!(line.ends_with("\";") && line.matches('"').count() == 2, "{name}: needs exactly one doc string: {line}");
            }
        }
        assert_eq!(t.matches('{').count(), t.matches('}').count(), "{name}: unbalanced braces");
        assert_eq!(t.lines().filter(|l| l.starts_with("component ")).count(), 1, "{name}: exactly one component");
        for key in ["one", "paragraph", "derivation", "grounding", "status"] {
            assert_eq!(t.matches(&format!("\n    {key} \"")).count(), 1, "{name}: need exactly one doc {key}");
        }
        for (key, min) in [("ref", 5), ("misconception", 3), ("experiment", 3)] {
            let n = t.matches(&format!("\n    {key} \"")).count();
            assert!(n >= min, "{name}: {n} doc {key} entries, need >= {min}");
        }
        assert!(t.contains("\n    simplifies \"") || t.contains("\n    elaborates \""), "{name}: no ladder neighbours");
        let status = if stem == "surrogate_lif" { "engineering trick" } else { "useful abstraction" };
        assert!(t.contains(&format!("\n    status \"{status}\";")), "{name}: status must be {status}");
    }
}

#[test]
fn component_interfaces_are_exact() {
    for i in &IFACES {
        let t = text(i.stem);
        let s = i.stem;
        assert_eq!(lines_with(&t, "component ", squash), [format!("component {s} : {} {{", i.kind)], "{s}: component line");
        assert_eq!(lines_with(&t, "id ", squash), [i.header], "{s}: header");
        assert_eq!(lines_with(&t, "solver ", squash), [i.solver], "{s}: solver line");
        assert_eq!(lines_with(&t, "param ", head), i.params, "{s}: params");
        assert_eq!(lines_with(&t, "state ", head), i.states, "{s}: states");
        assert_eq!(lines_with(&t, "port ", squash), i.ports, "{s}: ports");
        assert_eq!(lines_with(&t, "d(", squash), i.odes, "{s}: dynamics");
        assert_eq!(lines_with(&t, "on ", squash), i.events, "{s}: event rules");
    }
}
