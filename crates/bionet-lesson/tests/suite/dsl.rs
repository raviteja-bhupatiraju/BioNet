//! Phase B: compile components/*.bn with bionet-dsl, compare the builtin IRs with the bionet-ref
//! fixtures, and run lesson 1 on bionet-ref. Part of the suite only when main.rs has `mod dsl;`.
use crate::common::*;
use bionet_core::ir::{ComponentIr, Differentiable, Effect, Expr, Kind, Solver};
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use bionet_lesson::*;
use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};
use bionet_ref::{spikes_hash, ProbeId, RefEngine};

const FILES: [&str; 5] = ["lif.bn", "poisson.bn", "exp_cond.bn", "exp_cond_stdp.bn", "surrogate_lif.bn"];

fn compile_file(name: &str) -> bionet_dsl::Compiled {
    let src = read(&format!("components/{name}"));
    match bionet_dsl::compile(&src) {
        Ok(c) => c,
        Err(d) => panic!("{name} does not compile:\n{}", bionet_dsl::render_diagnostics(&src, name, &d)),
    }
}

/// The four builtin IRs compiled from the library, in `bionet_ref::builtin::all()` order.
fn builtin_irs() -> Vec<ComponentIr> {
    ["lif.bn", "poisson.bn", "exp_cond.bn", "exp_cond_stdp.bn"].iter().map(|f| compile_file(f).ir).collect()
}

fn strip_docs(ir: &ComponentIr) -> ComponentIr {
    let mut c = ir.clone();
    for p in &mut c.params {
        p.doc.clear();
    }
    for s in &mut c.states {
        s.doc.clear();
    }
    c.didactic = Default::default();
    c
}

fn state_core(ir: &ComponentIr) -> Vec<(String, Dim, Expr)> {
    ir.states.iter().map(|s| (s.name.clone(), s.dim, s.init.clone())).collect()
}

/// docs/plans/library.md section 3.6: every field the engines read, plus the documented odes and events.
fn assert_core_matches(lib: &ComponentIr, fix: &ComponentIr) {
    let id = &lib.id;
    assert_eq!(lib.id, fix.id);
    assert_eq!(lib.name, fix.name, "{id}: name");
    assert_eq!(lib.kind, fix.kind, "{id}: kind");
    assert_eq!(lib.version, fix.version, "{id}: version");
    assert_eq!(lib.rung, fix.rung, "{id}: rung");
    assert_eq!(lib.solver, fix.solver, "{id}: solver");
    assert_eq!(lib.max_dt_ms, fix.max_dt_ms, "{id}: max_dt_ms");
    assert_eq!(lib.differentiable, fix.differentiable, "{id}: differentiable");
    assert_eq!(lib.odes, fix.odes, "{id}: odes");
    assert_eq!(lib.events, fix.events, "{id}: events");
    assert_eq!(lib.params.len(), fix.params.len(), "{id}: number of params");
    for (a, b) in lib.params.iter().zip(&fix.params) {
        assert_eq!(
            (&a.name, a.dim, &a.unit_label, a.default, a.min, a.max, a.live),
            (&b.name, b.dim, &b.unit_label, b.default, b.min, b.max, b.live),
            "{id}: param {}",
            a.name
        );
    }
}

fn pop(id: &str, size: u32, component: &str, params: &[(&str, f64)]) -> PopSpec {
    PopSpec { id: id.into(), size, component: component.into(), params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect() }
}

fn proj(id: &str, pre: &str, post: &str, synapse: &str, conn: Connectivity, weight: f64, delay_ms: f64) -> ProjSpec {
    ProjSpec { id: id.into(), pre: pre.into(), post: post.into(), synapse: synapse.into(), conn, weight, delay_ms, params: vec![] }
}

/// The refengine golden network G2 (docs/plans/refengine.md section 6, G); it uses all four builtins.
fn g2_spec() -> NetworkSpec {
    let mut inh_exc = proj("inh_exc", "inh", "exc", "bionet.exp_cond", Connectivity::FixedInDegree(3), 2.0, 0.8);
    inh_exc.params = vec![("e_rev".into(), -80.0), ("tau_syn".into(), 10.0)];
    NetworkSpec {
        dt_ms: 0.1,
        seed: 2026,
        pops: vec![
            pop("in", 20, "bionet.poisson", &[("rate", 0.05)]),
            pop("exc", 10, "bionet.lif", &[("i_e", 120.0)]),
            pop("inh", 5, "bionet.lif", &[("tau_m", 10.0), ("c_m", 100.0), ("i_e", 120.0)]),
        ],
        projs: vec![
            proj("in_exc", "in", "exc", "bionet.exp_cond_stdp", Connectivity::FixedProb(0.3), 2.0, 1.5),
            proj("exc_exc", "exc", "exc", "bionet.exp_cond", Connectivity::FixedProb(0.2), 0.5, 2.0),
            proj("exc_inh", "exc", "inh", "bionet.exp_cond", Connectivity::AllToAll, 2.0, 1.0),
            inh_exc,
        ],
    }
}

/// One run of `step` on bionet-ref, recorded the way an engine's frames would be.
fn run_on_ref(lesson: &Lesson, irs: &[ComponentIr], step: &Step, overrides: &[ParamSet]) -> SimResults {
    let net = lesson.network_for_step(step, overrides);
    let mut eng = RefEngine::build(&net, irs).unwrap_or_else(|e| panic!("step {}: build failed: {e}", step.id));
    let ids: Vec<ProbeId> = lesson
        .record
        .probes
        .iter()
        .map(|p| eng.add_probe(&p.pop, &p.state, &p.neurons).expect("probe"))
        .collect();
    eng.run(lesson.run_steps(step));
    let dt = net.dt_ms;
    let mut r = SimResults { duration_ms: lesson.run_ms(step), params: Lesson::flatten_params(&net), ..Default::default() };
    for s in eng.spikes() {
        let pop = net.pops[s.pop as usize].id.clone();
        r.spikes.entry(pop).or_default().push((s.neuron, (s.step + 1) as f64 * dt));
    }
    for (p, id) in lesson.record.probes.iter().zip(&ids) {
        let samples = eng.probe_samples(*id);
        let k = p.neurons.len();
        for (col, &neuron) in p.neurons.iter().enumerate() {
            let trace = samples.chunks(k).enumerate().map(|(m, row)| ((m as u64 + 1) as f64 * dt, row[col] as f32)).collect();
            r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron, samples: trace });
        }
    }
    r
}

#[test]
fn components_compile_with_expected_warnings() {
    let w701 = |p: &str| ("W0701", format!("parameter '{p}' is never used"));
    let w702 = |p: &str| ("W0702", format!("input port '{p}' is never used"));
    let w703 = |p: &str| ("W0703", format!("output port '{p}' of type Current is not bound to a state"));
    for name in FILES {
        let c = compile_file(name);
        let got: Vec<(&str, String)> = c.warnings.iter().map(|d| (d.code.as_str(), d.message.clone())).collect();
        let want = match name {
            "lif.bn" => vec![],
            "poisson.bn" => vec![w701("rate"), w701("t_start"), w701("t_stop")],
            "exp_cond.bn" | "exp_cond_stdp.bn" => vec![w701("e_rev"), w702("pre"), w702("v_post"), w703("i_syn")],
            "surrogate_lif.bn" => vec![w701("sg_width")],
            _ => unreachable!(),
        };
        assert_eq!(got, want, "{name}: warnings");
        assert!(bionet_dsl::incomplete_fields(&c.ir).is_empty(), "{name}: {:?}", bionet_dsl::incomplete_fields(&c.ir));
        assert!(bionet_dsl::validate_ir(&c.ir).is_empty(), "{name}: {:?}", bionet_dsl::validate_ir(&c.ir));
        assert_eq!(c.ir.id, format!("bionet.{}", name.trim_end_matches(".bn")));
    }
}

#[test]
fn lif_ir_matches_ref_fixture() {
    let lib = compile_file("lif.bn").ir;
    let fix = bionet_ref::builtin::lif();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    assert_eq!(state_core(&lib), state_core(&fix));
    assert_eq!(lib.states[0].unit_label, fix.states[0].unit_label);
}

#[test]
fn poisson_ir_matches_ref_fixture() {
    let lib = compile_file("poisson.bn").ir;
    let fix = bionet_ref::builtin::poisson();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    assert!(lib.states.is_empty() && fix.states.is_empty());
}

#[test]
fn exp_cond_ir_matches_ref_fixture() {
    let lib = compile_file("exp_cond.bn").ir;
    let fix = bionet_ref::builtin::exp_cond();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    // Decision D3: the library also declares the weight state w that the fixture's OnPre effect reads.
    let ls = state_core(&lib);
    let fs = state_core(&fix);
    assert_eq!(ls, vec![fs[0].clone(), ("w".to_string(), Dim::CONDUCTANCE, Expr::Num(0.0))]);
    // The refengine plan is aligning its fixture to declare w as well (NEEDS L4): accept the old form
    // (g only) or the aligned form (equal to the library).
    assert!(fs.len() == 1 || fs == ls, "fixture states: {fs:?}");
}

#[test]
fn exp_cond_stdp_ir_matches_ref_fixture() {
    let lib = compile_file("exp_cond_stdp.bn").ir;
    let fix = bionet_ref::builtin::exp_cond_stdp();
    assert_core_matches(&lib, &fix);
    // Decision D4: no second Spikes in-port named post. The refengine plan is dropping it from its
    // fixture (NEEDS L5): accept the old fixture (with post) or the aligned one (without it).
    let want_ports: Vec<_> = fix.ports.iter().filter(|p| p.name != "post").cloned().collect();
    assert_eq!(lib.ports, want_ports);
    assert!(lib.ports.iter().all(|p| p.name != "post"));
    assert_eq!(state_core(&lib), state_core(&fix));
    let labels: Vec<&str> = lib.states.iter().map(|s| s.unit_label.as_str()).collect();
    assert_eq!(labels, ["nS", "nS", "1", "1"]);
}

#[test]
fn surrogate_lif_ir_shape() {
    let s = compile_file("surrogate_lif.bn").ir;
    let lif = compile_file("lif.bn").ir;
    assert_eq!(s.id, "bionet.surrogate_lif");
    assert_eq!(s.name, "surrogate_lif");
    assert_eq!(s.kind, Kind::Neuron);
    assert_eq!(s.rung, 5);
    assert_eq!(s.differentiable, Differentiable::Surrogate);
    assert_eq!(s.solver, Solver::ExactLinear);
    assert_eq!(s.max_dt_ms, 0.5);
    let names: Vec<&str> = s.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["tau_m", "c_m", "v_rest", "v_reset", "v_th", "i_e", "sg_width"]);
    let s_core = strip_docs(&s);
    let lif_core = strip_docs(&lif);
    for p in &s_core.params[..6] {
        let l = lif_core.params.iter().find(|q| q.name == p.name).expect("same param in lif");
        assert_eq!(p, l, "param {}", p.name);
    }
    let sg = &s_core.params[6];
    assert_eq!(
        (sg.dim, sg.unit_label.as_str(), sg.default, sg.min, sg.max, sg.live),
        (Dim::VOLTAGE, "mV", 1.0, Some(0.01), Some(20.0), true)
    );
    assert_eq!(s_core.states, lif_core.states);
    assert_eq!(s.ports, lif.ports);
    assert_eq!(s.odes, lif.odes);
    assert_eq!(s.events.len(), 1);
    assert_eq!(s.events[0].trigger, lif.events[0].trigger);
    assert_eq!(s.events[0].effects, lif.events[0].effects[..2].to_vec());
    assert!(!s.events.iter().flat_map(|e| &e.effects).any(|f| matches!(f, Effect::Refractory { .. })));
    assert!(
        s.ports.iter().all(|p| p.dir == PortDir::In || p.ty == PortType::Spikes),
        "codegen needs a same-name state for any non-Spikes out-port"
    );
}

#[test]
fn library_irs_drive_bionet_ref_like_fixtures() {
    let spec = g2_spec();
    let mut a = RefEngine::build(&spec, &builtin_irs()).unwrap_or_else(|e| panic!("library IRs: {e}"));
    let mut b = RefEngine::build(&spec, &bionet_ref::builtin::all()).unwrap_or_else(|e| panic!("fixtures: {e}"));
    assert!(a.warnings().is_empty(), "{:?}", a.warnings());
    assert_eq!(a.state_hash(), b.state_hash());
    a.run(2000);
    b.run(2000);
    assert!(a.spikes().len() > 100, "G2 must be active, got {} spikes", a.spikes().len());
    assert_eq!(a.spikes(), b.spikes());
    assert_eq!(spikes_hash(a.spikes()), spikes_hash(b.spikes()));
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn lesson1_validates_against_compiled_lif() {
    let errs = validate_with_components(&lesson1(), &[compile_file("lif.bn").ir]);
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn handbuilt_lif_ir_equals_compiled_lif() {
    assert_eq!(strip_docs(&compile_file("lif.bn").ir), lif_ir());
}

#[test]
fn lesson1_passes_on_bionet_ref() {
    let l = lesson1();
    let irs = builtin_irs();
    let on_ref = simulate_lesson(&l, &|s: &Step, o: &[ParamSet]| run_on_ref(&l, &irs, s, o));
    let rep = check(&l, &on_ref);
    for s in &rep.steps {
        for c in &s.conditions {
            assert!(c.passed, "step {}: {} measured {:?} error {:?}", s.step_id, c.description, c.measured, c.error);
        }
    }
    assert!(rep.passed);
    // The Phase A stand-in is bit-identical to the reference engine on this lesson.
    let standin = simulate_lesson(&l, &|s: &Step, o: &[ParamSet]| run_standin(&l, s, o, None));
    assert_eq!(on_ref.runs, standin.runs);
}
