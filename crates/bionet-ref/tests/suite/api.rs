use crate::*;
use bionet_ref::math::bn_exp;
use bionet_ref::{builtin, EngineError, RefEngine};

#[test]
fn t_ms_is_a_product() {
    let mut e = build(&g1());
    e.run(37);
    assert_eq!(e.t_ms().to_bits(), (37.0f64 * 0.1).to_bits());
    assert_eq!(e.step_index(), 37);
    assert_eq!(e.dt_ms(), 0.1);
}

#[test]
fn probes() {
    let mut e = build(&g2());
    let id = e.add_probe("exc", "v", &[0, 3]).unwrap();
    e.run(5);
    let s = e.probe_samples(id);
    assert_eq!(s.len(), 10);
    let v = e.state("exc", "v").unwrap();
    assert_eq!(s[8].to_bits(), v[0].to_bits());
    assert_eq!(s[9].to_bits(), v[3].to_bits());
    assert_eq!(e.add_probe("exc", "nope", &[0]), Err(EngineError::UnknownState("nope".into())));
    assert_eq!(e.add_probe("exc", "v", &[10]), Err(EngineError::IndexOutOfRange { index: 10, size: 10 }));
    assert_eq!(e.add_probe("in", "v", &[0]), Err(EngineError::NotLif("in".into())));
    assert_eq!(e.add_probe("zz", "v", &[0]), Err(EngineError::UnknownPop("zz".into())));
    e.clear_probe_samples();
    assert!(e.probe_samples(id).is_empty());
}

#[test]
fn live_params() {
    let mut e = build(&g1());
    e.run(100);
    let n0 = e.spikes().len();
    e.set_param("in", "rate", 0.0).unwrap();
    e.run(100);
    assert_eq!(e.spikes().len(), n0);
    assert_eq!(e.param("in", "rate").unwrap(), 0.0);
    assert_eq!(e.set_param("in", "nope", 1.0), Err(EngineError::UnknownParam("nope".into())));
    assert!(matches!(e.set_param("in", "rate", 5.0), Err(EngineError::InvalidParam { .. })));
    assert!(matches!(e.set_param("in", "rate", f64::NAN), Err(EngineError::InvalidParam { .. })));
    assert_eq!(e.set_param("zz", "rate", 1.0), Err(EngineError::UnknownPop("zz".into())));

    let mut comps = builtin::all();
    comps[0].params[0].live = false;
    let mut e = RefEngine::build(&g2(), &comps).unwrap();
    assert_eq!(e.set_param("exc", "tau_m", 10.0), Err(EngineError::NotLive("tau_m".into())));
    e.set_param("exc", "i_e", 130.0).unwrap();
    e.set_proj_param("inh_exc", "tau_syn", 12.0).unwrap();
    assert_eq!(e.param("inh_exc", "tau_syn").unwrap(), 12.0);
    assert!(matches!(e.set_proj_param("in_exc", "w_min", 9.0), Err(EngineError::InvalidParam { .. })));
    assert_eq!(e.set_proj_param("zz", "tau_syn", 1.0), Err(EngineError::UnknownProj("zz".into())));
}

#[test]
fn set_state_semantics() {
    let mut e = build(&g2());
    e.run(5);
    let id = e.add_probe("exc", "i_syn", &[0]).unwrap();
    e.set_state("exc", "v", 0, -52.0).unwrap();
    e.step();
    let i = e.probe_samples(id)[0];
    let v_inf = -65.0 + (i + 120.0) * (20.0 / 250.0);
    let v1 = v_inf + (-52.0 - v_inf) * bn_exp(-(0.1 / 20.0));
    let want = if v1 >= -50.0 { -70.0 } else { v1 };
    assert_eq!(e.state("exc", "v").unwrap()[0].to_bits(), f64::to_bits(want));
    assert_eq!(e.set_state("exc", "refr", 0, 1.0), Err(EngineError::UnknownState("refr".into())));
    assert_eq!(e.set_state("exc", "v", 10, 1.0), Err(EngineError::IndexOutOfRange { index: 10, size: 10 }));
    assert_eq!(e.set_state("in", "v", 0, 1.0), Err(EngineError::NotLif("in".into())));
}

#[test]
fn accessors() {
    let mut e = build(&g2());
    assert_eq!(e.traces("exc_exc"), Err(EngineError::NotStdp("exc_exc".into())));
    assert!(e.traces("in_exc").is_ok());
    assert_eq!(e.connectivity("in_exc").unwrap().row_ptr.len(), 21);
    assert_eq!(e.neurons(), 35);
    assert_eq!(e.synapses(), 165);
    assert!(e.bytes() > 0);
    assert_eq!(e.pop_size("exc"), Ok(10));
    assert_eq!(e.pop_index("inh"), Some(2));
    assert_eq!(e.proj_index("exc_inh"), Some(2));
    assert!(matches!(e.connectivity("zz"), Err(EngineError::UnknownProj(_))));
    assert_eq!(e.add_conductance("exc_exc", 99, 1.0), Err(EngineError::IndexOutOfRange { index: 99, size: 10 }));
    e.add_conductance("exc_exc", 1, 2.5).unwrap();
    assert_eq!(e.conductance("exc_exc").unwrap()[1], 2.5);
}

#[test]
fn record_off_keeps_dynamics() {
    let mut a = build(&g2());
    a.run(500);
    let mut b = build(&g2());
    b.set_record_spikes(false);
    b.run(500);
    assert!(b.spikes().is_empty());
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.last_step_spikes("in").unwrap(), b.last_step_spikes("in").unwrap());
}
