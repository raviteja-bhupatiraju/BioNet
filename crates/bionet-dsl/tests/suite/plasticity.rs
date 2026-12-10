//! CONTRACT A4: plasticity components (one instance per synapse), E0212 shape rules.
use super::common::*;
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_dsl::{compile_with, validate_ir, Code};

/// Line 1 = `component`; the body lines start at line 4.
fn plast(body: &str) -> String {
    format!(
        "component stdp : plasticity {{\n  id \"bionet.test.stdp\"; version \"0.0.1\"; rung 1;\n  solver exact_linear; max_dt 0.1 ms;\n{body}\n}}\n"
    )
}

const BODY: &str = "  param w0 : nS = 1 [0 ..] live \"Initial weight.\";
  param tau : ms = 20 \"Trace time constant.\";
  param a : nS = 0.01 \"Step.\";
  param e_rev : mV = 0 \"Reversal.\";
  state w : nS = w0 \"Weight.\";
  state x : 1 = 0 \"Pre trace.\";
  state tp : ms = -1 ms \"Last post spike.\";
  state i_syn : pA = 0 pA \"Synaptic current.\";
  port in v : Voltage;
  port out i_syn : Current;
  dynamics { d(x)/dt = -x / tau; }
  on pre { x += 1; w = w - a * (if tp >= t then 1 else 0); }
  on post { w = clamp(w + a * x, 0 nS, 5 nS); tp = t; i_syn = w * (e_rev - v); }";

#[test]
fn plasticity_ok() {
    let c = compile_with(&plast(BODY), draft()).unwrap();
    assert!(c.warnings.is_empty(), "{:?}", c.warnings);
    let ir = c.ir;
    assert_eq!(ir.kind, Kind::Plasticity);
    assert_eq!(ir.events[0].trigger, Trigger::OnPre);
    assert_eq!(ir.events[1].trigger, Trigger::OnPost);
    assert!(ir.ports.iter().any(|p| p.name == "v" && p.dir == PortDir::In && p.ty == PortType::Voltage));
    assert!(validate_ir(&ir).is_empty());
}

#[test]
fn plasticity_needs_w() {
    let src = plast(&BODY.replace("state w : nS = w0 \"Weight.\";", "state k : nS = w0 \"Weight.\";").replace("w = ", "k = ").replace("(w ", "(k ").replace("w * ", "k * ").replace("w - ", "k - ").replace("w + ", "k + "));
    let d = expect_one_error(&src, draft(), Code::PlasticityShape, 1, Some(11));
    assert_eq!(d.message, "plasticity component needs a state 'w' (the per-synapse weight)");
}

#[test]
fn plasticity_no_spike_ports() {
    let src = plast(&format!("{BODY}\n  port out spikes : Spikes;"));
    let d = expect_one_error(&src, draft(), Code::PlasticityShape, 17, None);
    assert_eq!(d.message, "plasticity component cannot have spike port 'spikes'");
    let src = plast(&format!("{BODY}\n  port in pre_spk : Spikes;\n  on spike pre_spk {{ x += 1; }}"));
    assert_eq!(expect_one_error(&src, draft(), Code::PlasticityShape, 17, None).message, "plasticity component cannot have spike port 'pre_spk'");
}

#[test]
fn plasticity_one_output() {
    let src = plast(&format!("{BODY}\n  port out x : Data;"));
    let d = expect_one_error(&src, draft(), Code::PlasticityShape, 17, Some(12));
    assert_eq!(d.message, "plasticity component has more than one output port");
}

#[test]
fn plasticity_observer_ok() {
    let src = plast(&BODY.replace("  port out i_syn : Current;\n", ""));
    compile_with(&src, draft()).unwrap();
}

#[test]
fn plasticity_validate_ir() {
    let mut ir = compile_with(&plast(BODY), draft()).unwrap().ir;
    ir.states[0].name = "k".into();
    ir.ports.push(PortDecl { name: "s".into(), dir: PortDir::Out, ty: PortType::Spikes });
    ir.ports.push(PortDecl { name: "x".into(), dir: PortDir::Out, ty: PortType::Data });
    let m = validate_ir(&ir);
    for want in [
        "plasticity component needs a state 'w' (the per-synapse weight)",
        "plasticity component cannot have spike port 's'",
        "plasticity component has more than one output port",
    ] {
        assert!(m.iter().any(|x| x == want), "{m:?}");
    }
    // the same IR as a synapse has no plasticity messages
    ir.kind = Kind::Synapse;
    assert!(!validate_ir(&ir).iter().any(|x| x.starts_with("plasticity")));
}
