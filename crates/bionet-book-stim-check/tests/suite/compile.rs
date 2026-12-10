//! Every stim_*.bn compiles, is complete, is clean, has the section 7.2 interface and passes codegen.
use crate::rig::*;
use bionet_core::ir::{Effect, Kind, Solver, Trigger};
use bionet_core::ports::{PortDir, PortType};

#[test]
fn electrodes_compile_clean_and_complete() {
    let mut errs = Vec::new();
    for s in STEMS {
        let src = std::fs::read_to_string(components_dir().join(format!("{s}.bn"))).unwrap_or_else(|e| panic!("{s}.bn: {e}"));
        match bionet_dsl::compile(&src) {
            Err(d) => errs.push(format!("{s}: {}", bionet_dsl::render_diagnostics(&src, "stim", &d))),
            Ok(c) => {
                for w in &c.warnings {
                    errs.push(format!("{s}: warning {w:?}"));
                }
                let inc = bionet_dsl::incomplete_fields(&c.ir);
                if !inc.is_empty() {
                    errs.push(format!("{s}: incomplete {inc:?}"));
                }
                let v = bionet_dsl::validate_ir(&c.ir);
                if !v.is_empty() {
                    errs.push(format!("{s}: validate_ir {v:?}"));
                }
                if c.ir.id != format!("book.{s}") || c.ir.name != *s {
                    errs.push(format!("{s}: id/name {} / {}", c.ir.id, c.ir.name));
                }
                if !src.is_ascii() || src.contains('\\') || !src.ends_with("}\n") || src.ends_with("}\n\n") {
                    errs.push(format!("{s}: text lint (ASCII, no backslash, one final newline)"));
                }
            }
        }
    }
    assert!(errs.is_empty(), "{}", errs.join("\n"));
}

#[test]
fn electrodes_have_the_section_7_2_interface() {
    let mut errs = Vec::new();
    for s in STEMS {
        let ir = component(s);
        if ir.kind != Kind::Synapse {
            errs.push(format!("{s}: kind"));
        }
        let ports: Vec<_> = ir.ports.iter().map(|p| (p.name.as_str(), p.dir, p.ty)).collect();
        if ports != [("i_syn", PortDir::Out, PortType::Current)] {
            errs.push(format!("{s}: ports {ports:?}"));
        }
        if !ir.states.iter().any(|st| st.name == "i_syn") {
            errs.push(format!("{s}: no state i_syn"));
        }
        if !ir.params.iter().any(|p| p.name == "w" && p.live) {
            errs.push(format!("{s}: no live param w"));
        }
        if ir.params.iter().any(|p| !p.live) {
            errs.push(format!("{s}: non-live param"));
        }
        if !ir.events.iter().any(|e| matches!(e.trigger, Trigger::OnPre)) {
            errs.push(format!("{s}: no on pre"));
        }
        if ir.events.iter().flat_map(|e| e.effects.iter()).any(|f| matches!(f, Effect::Emit { .. })) {
            errs.push(format!("{s}: emits"));
        }
        if !matches!(ir.solver, Solver::Rk4 | Solver::ExactLinear) {
            errs.push(format!("{s}: solver {:?}", ir.solver));
        }
        if ir.max_dt_ms != 1.0 {
            errs.push(format!("{s}: max_dt {}", ir.max_dt_ms));
        }
        let want: &[&str] = match *s {
            "stim_dc" => &[],
            "stim_step" => &["t_on", "t_off"],
            "stim_pulse_train" => &["t_on", "period", "width", "n_pulses"],
            "stim_ramp" => &["t_on", "t_off", "slope"],
            "stim_alpha" => &["t0", "tau"],
            "stim_sine" => &["dc", "freq", "t_on"],
            _ => unreachable!(),
        };
        for n in want {
            if !ir.params.iter().any(|p| p.name == *n) {
                errs.push(format!("{s}: missing param {n}"));
            }
        }
    }
    assert!(errs.is_empty(), "{}", errs.join("\n"));
}

#[test]
fn electrodes_pass_codegen() {
    let mut errs = Vec::new();
    for s in STEMS {
        match bionet_codegen_julia::generate(&component(s), &bionet_codegen_julia::GenOpts::default()) {
            Ok(m) => {
                if !m.module_name.starts_with(&format!("BN_book_{s}_")) {
                    errs.push(format!("{s}: module name {}", m.module_name));
                }
            }
            Err(e) => errs.push(format!("{s}: codegen {e:?}")),
        }
    }
    assert!(errs.is_empty(), "{}", errs.join("\n"));
}
