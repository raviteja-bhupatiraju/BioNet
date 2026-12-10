//! Component library checks: every .bn compiles; the 16 content components are clean, complete,
//! accepted by codegen and shaped as the v0 engines require.
use crate::common::*;
use bionet_content::*;
use bionet_core::ir::{ComponentIr, Effect, Kind, Solver, Trigger};
use bionet_core::ports::{PortDir, PortType};
use std::collections::{BTreeMap, BTreeSet};

fn content() -> Vec<&'static LibComponent> {
    CONTENT_STEMS.iter().map(|s| lib().get(s).unwrap_or_else(|| panic!("components/{s}.bn missing"))).collect()
}

#[test]
fn components_directory_is_library_plus_content() {
    // The library and content components must all be present. Book lanes add more files; every extra file must
    // define a `book.*` id (docs/plans/book-gap.md section 7.4) so the two sets can never collide.
    let got = component_stems(&root()).unwrap();
    for s in LIBRARY_STEMS.iter().chain(CONTENT_STEMS.iter()) {
        assert!(got.iter().any(|g| g == s), "components/{s}.bn missing");
    }
    for g in &got {
        if !LIBRARY_STEMS.contains(&g.as_str()) && !CONTENT_STEMS.contains(&g.as_str()) {
            let c = lib().get(g).unwrap_or_else(|| panic!("components/{g}.bn does not compile"));
            assert!(c.ir.id.starts_with("book.") || c.ir.id.starts_with("bionet.cable"), "extra component {g} must use a book.* id (or be a bionet.cable* intrinsic doc), got {}", c.ir.id);
        }
    }
}

#[test]
fn every_component_compiles() {
    assert_eq!(lib().components.len(), component_stems(&root()).unwrap().len(), "every components/*.bn must compile");
}

#[test]
fn content_components_have_no_warnings() {
    let mut errs = Vec::new();
    for c in content() {
        for (code, msg) in &c.warnings {
            errs.push(format!("{}.bn: {code} {msg}", c.stem));
        }
    }
    assert_none("unexpected warnings", &errs);
}

#[test]
fn content_components_are_complete_and_named() {
    let mut errs = Vec::new();
    for c in content() {
        let ir = &c.ir;
        let inc = bionet_dsl::incomplete_fields(ir);
        if !inc.is_empty() {
            errs.push(format!("{}: incomplete {inc:?}", c.stem));
        }
        let v = bionet_dsl::validate_ir(ir);
        if !v.is_empty() {
            errs.push(format!("{}: validate_ir {v:?}", c.stem));
        }
        if ir.name != c.stem {
            errs.push(format!("{}: component name {}", c.stem, ir.name));
        }
        if ir.id != format!("bionet.{}", c.stem) {
            errs.push(format!("{}: id {}", c.stem, ir.id));
        }
        if ir.version != "0.1.0" {
            errs.push(format!("{}: version {}", c.stem, ir.version));
        }
        if BUILTIN_IDS.contains(&ir.id.as_str()) {
            errs.push(format!("{}: redefines builtin id {}", c.stem, ir.id));
        }
    }
    let ids: BTreeSet<&str> = lib().components.iter().map(|c| c.ir.id.as_str()).collect();
    if ids.len() != lib().components.len() {
        errs.push("component ids are not unique".to_string());
    }
    assert_none("content components", &errs);
}

fn count_key(t: &str, key: &str) -> usize {
    t.matches(&format!("\n    {key} \"")).count()
}

#[test]
fn content_components_text_lint() {
    let mut errs = Vec::new();
    for c in content() {
        let (t, n) = (&c.src, format!("{}.bn", c.stem));
        if !t.is_ascii() {
            errs.push(format!("{n}: non-ASCII character"));
        }
        if t.contains('\\') {
            errs.push(format!("{n}: backslash"));
        }
        if !t.ends_with("}\n") || t.ends_with("}\n\n") {
            errs.push(format!("{n}: must end with the closing brace and one newline"));
        }
        for (k, line) in t.lines().enumerate() {
            if line.matches('"').count() % 2 != 0 {
                errs.push(format!("{n}:{}: unbalanced quotes", k + 1));
            }
            if line.trim_start().starts_with("//") && line.contains('"') {
                errs.push(format!("{n}:{}: double quote in a comment", k + 1));
            }
            let l = line.trim();
            if (l.starts_with("param ") || l.starts_with("state ")) && !(l.ends_with("\";") && l.matches('"').count() == 2) {
                errs.push(format!("{n}: needs exactly one doc string: {l}"));
            }
        }
        if t.matches('{').count() != t.matches('}').count() {
            errs.push(format!("{n}: unbalanced braces"));
        }
        if t.lines().filter(|l| l.starts_with("component ")).count() != 1 {
            errs.push(format!("{n}: exactly one component line"));
        }
        for key in ["one", "paragraph", "derivation", "grounding", "status"] {
            if count_key(t, key) != 1 {
                errs.push(format!("{n}: need exactly one doc {key}"));
            }
        }
        for (key, min) in [("ref", 3), ("misconception", 2), ("experiment", 2)] {
            let k = count_key(t, key);
            if k < min {
                errs.push(format!("{n}: {k} doc {key} entries, need >= {min}"));
            }
        }
        if count_key(t, "simplifies") + count_key(t, "elaborates") == 0 {
            errs.push(format!("{n}: no ladder neighbours"));
        }
    }
    assert_none("text lint", &errs);
}

#[test]
fn content_components_pass_codegen() {
    let mut errs = Vec::new();
    for c in content() {
        match bionet_codegen_julia::generate(&c.ir, &bionet_codegen_julia::GenOpts::default()) {
            Ok(m) => {
                if !m.module_name.starts_with(&format!("BN_bionet_{}_", c.stem)) {
                    errs.push(format!("{}: module name {}", c.stem, m.module_name));
                }
            }
            Err(e) => errs.push(format!("{}: codegen error {e:?}", c.stem)),
        }
    }
    assert_none("codegen", &errs);
}

fn port(ir: &ComponentIr, name: &str) -> Option<(PortDir, PortType)> {
    ir.ports.iter().find(|p| p.name == name).map(|p| (p.dir, p.ty))
}

fn has_trigger(ir: &ComponentIr, f: fn(&Trigger) -> bool) -> bool {
    ir.events.iter().any(|e| f(&e.trigger))
}

#[test]
fn content_component_interfaces_fit_the_v0_engines() {
    let mut errs = Vec::new();
    for c in content() {
        let ir = &c.ir;
        let s = &c.stem;
        if ir.params.iter().any(|p| !p.live) {
            errs.push(format!("{s}: every param must be live"));
        }
        if has_trigger(ir, |t| matches!(t, Trigger::OnPost | Trigger::OnInputSpike(_))) {
            errs.push(format!("{s}: on post / on spike are not supported by generated components in v0"));
        }
        if ir.ports.iter().any(|p| p.dir == PortDir::In && p.ty == PortType::Spikes) {
            errs.push(format!("{s}: no Spikes in-ports"));
        }
        match ir.kind {
            Kind::Neuron => {
                if ir.ports.len() != 2
                    || port(ir, "i_syn") != Some((PortDir::In, PortType::Current))
                    || port(ir, "spikes") != Some((PortDir::Out, PortType::Spikes))
                {
                    errs.push(format!("{s}: neuron ports must be exactly In i_syn : Current and Out spikes : Spikes"));
                }
                if has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: neurons have no on pre"));
                }
            }
            Kind::Input => {
                if ir.ports.len() != 1 || port(ir, "spikes") != Some((PortDir::Out, PortType::Spikes)) {
                    errs.push(format!("{s}: input ports must be exactly Out spikes : Spikes"));
                }
                if has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: inputs have no on pre"));
                }
            }
            Kind::Synapse => {
                if ir.ports.len() != 1 || port(ir, "i_syn") != Some((PortDir::Out, PortType::Current)) {
                    errs.push(format!("{s}: synapse ports must be exactly Out i_syn : Current"));
                }
                if !ir.states.iter().any(|st| st.name == "i_syn") {
                    errs.push(format!("{s}: out port i_syn must be bound to state i_syn"));
                }
                if !ir.params.iter().any(|p| p.name == "w" && p.live) {
                    errs.push(format!("{s}: synapse needs a live param w (receives ProjSpec.weight)"));
                }
                if !has_trigger(ir, |t| matches!(t, Trigger::OnPre)) {
                    errs.push(format!("{s}: synapse needs an on pre rule"));
                }
                let emits = ir.events.iter().flat_map(|e| e.effects.iter()).any(|f| matches!(f, Effect::Emit { .. }));
                if emits {
                    errs.push(format!("{s}: synapses do not emit spikes"));
                }
            }
            k => errs.push(format!("{s}: kind {k:?} not allowed")),
        }
    }
    assert_none("interfaces", &errs);
}

#[test]
fn content_kinds_solvers_and_max_dt_are_pinned() {
    use Kind::*;
    use Solver::*;
    let want: [(&str, Kind, Solver, f64); 16] = [
        ("adaptive_lif", Neuron, ExpEuler, 0.5),
        ("adex", Neuron, ExpEuler, 0.1),
        ("alpha_curr", Synapse, Rk4, 0.5),
        ("burst_input", Input, ExpEuler, 0.5),
        ("delta_curr", Synapse, ExactLinear, 1.0),
        ("exp_curr", Synapse, ExactLinear, 0.5),
        ("exp_curr_inh", Synapse, ExactLinear, 0.5),
        ("hh", Neuron, Rk4, 0.05),
        ("izhikevich", Neuron, ExpEuler, 0.2),
        ("lif_curr", Neuron, ExactLinear, 0.5),
        ("perfect_if", Neuron, ExactLinear, 1.0),
        ("qif", Neuron, Euler, 0.2),
        ("rate_unit", Neuron, ExpEuler, 0.5),
        ("regular_input", Input, ExpEuler, 1.0),
        ("resonate_fire", Neuron, Rk4, 0.5),
        ("single_spike", Input, ExactLinear, 1.0),
    ];
    let mut errs = Vec::new();
    for (stem, kind, solver, max_dt) in want {
        let ir = &lib().get(stem).unwrap().ir;
        if (ir.kind, ir.solver, ir.max_dt_ms) != (kind, solver, max_dt) {
            errs.push(format!("{stem}: got {:?} {:?} {}", ir.kind, ir.solver, ir.max_dt_ms));
        }
    }
    assert_none("kinds/solvers", &errs);
}

#[test]
fn ladder_links_resolve_and_do_not_contradict() {
    let ids: BTreeSet<String> = lib().components.iter().map(|c| c.ir.id.clone()).collect();
    let mut simp: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut errs = Vec::new();
    for c in lib().components.iter() {
        simp.insert(c.ir.id.clone(), c.ir.didactic.simplifies.iter().cloned().collect());
    }
    for c in content() {
        for t in c.ir.didactic.simplifies.iter().chain(c.ir.didactic.elaborates.iter()) {
            if !ids.contains(t) {
                errs.push(format!("{}: ladder link to unknown component {t}", c.stem));
            }
        }
    }
    for (a, bs) in &simp {
        for b in bs {
            if simp.get(b).is_some_and(|x| x.contains(a)) {
                errs.push(format!("{a} and {b} both claim to simplify each other"));
            }
        }
    }
    assert_none("ladder", &errs);
}
