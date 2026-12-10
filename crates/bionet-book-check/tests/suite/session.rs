//! Step slicing at protocol boundaries, frame collection, engine errors.
use crate::fake::Fake;
use bionet_book_check::plan::{ProbeReq, RunPlan, Scheduled};
use bionet_book_check::session::Session;
use bionet_proto::{NetworkSpec, PopSpec};

fn plan(steps: u64, schedule: Vec<Scheduled>, fail_at: Option<f64>) -> RunPlan {
    let mut params = vec![("i_e".to_string(), 0.0)];
    if let Some(f) = fail_at {
        params.push(("fail_at_ms".into(), f));
    }
    RunPlan {
        label: "t".into(),
        spec: NetworkSpec { dt_ms: 1.0, seed: 1, pops: vec![PopSpec { id: "a".into(), size: 2, component: "x".into(), params }], projs: vec![] },
        components: vec![],
        probes: vec![ProbeReq { pop: "a".into(), state: "v".into(), neurons: vec![0, 1], every: 1 }, ProbeReq { pop: "nope".into(), state: "w".into(), neurons: vec![0], every: 1 }],
        schedule,
        steps,
        duration_ms: steps as f64,
        sweep: None,
    }
}

#[test]
fn steps_are_cut_at_protocol_times() {
    let mut f = Fake::default();
    let sched = vec![Scheduled { after_steps: 12, target: "a".into(), name: "i_e".into(), value: 500.0 }];
    let d = {
        let mut s = Session::new(&mut f, 10);
        s.run(&plan(45, sched, None)).unwrap()
    };
    let steps: Vec<String> = f.log.iter().filter(|(_, c)| c.starts_with("Step")).map(|(_, c)| c.clone()).collect();
    assert_eq!(steps, ["Step10", "Step2", "Step10", "Step10", "Step10", "Step3"]);
    assert!(f.log.contains(&(12, "SetParam".to_string())));
    assert_eq!(d.steps_done, 45);
    // spikes every 10 ms once i_e > 200, i.e. after step 12: steps 20, 30, 40
    assert_eq!(d.spikes["a"], vec![(0, 20.0), (0, 30.0), (0, 40.0)]);
    let tr = d.trace("a.v", 1).unwrap();
    assert_eq!(tr.t.len(), 45);
    assert_eq!(tr.y[44], 45.0);
    assert!(d.warnings.iter().any(|w| w.contains("unknown_pop")), "{:?}", d.warnings);
    assert!(d.trace("nope.w", 0).unwrap_err().contains("unknown_pop"));
}

#[test]
fn schedule_at_zero_and_engine_error() {
    let mut f = Fake::default();
    let sched = vec![Scheduled { after_steps: 0, target: "a".into(), name: "i_e".into(), value: 500.0 }];
    let d = Session::new(&mut f, 1000).run(&plan(100, sched, Some(35.0))).unwrap();
    assert_eq!(d.error.as_ref().map(|e| e.0.as_str()), Some("nonfinite_state"));
    assert_eq!(d.spikes["a"], vec![(0, 10.0), (0, 20.0), (0, 30.0)]);
    assert_eq!(d.steps_done, 34);
}

#[test]
fn components_load_once_per_engine() {
    let mut f = Fake::default();
    let comp = bionet_dsl::compile(&std::fs::read_to_string(crate::e2e::repo().join("components/lif_curr.bn")).unwrap()).unwrap().ir;
    let mut p = plan(5, vec![], None);
    p.components = vec![comp];
    {
        let mut s = Session::new(&mut f, 10);
        s.run(&p).unwrap();
        s.run(&p).unwrap();
    }
    assert_eq!(f.loads, 1);
}

/// Probe decimation (PF6): kept steps only, whether dropped on arrival or gated at the engine.
#[test]
fn decimated_probes_keep_the_grid() {
    let want: Vec<f64> = (1..=45u64).filter(|&s| bionet_lesson::sampling::keeps(s, 10, 45)).map(|s| s as f64).collect();
    assert_eq!(want, [1.0, 9.0, 10.0, 11.0, 19.0, 20.0, 21.0, 29.0, 30.0, 31.0, 39.0, 40.0, 41.0, 44.0, 45.0]);
    for gate in [1000u64, 4] {
        let mut f = Fake::default();
        let mut p = plan(45, vec![], None);
        p.probes[0].every = 10;
        p.probes.truncate(1);
        let d = {
            let mut s = Session::new(&mut f, 1000);
            s.gate_min_every = gate;
            s.run(&p).unwrap()
        };
        let tr = d.trace("a.v", 1).unwrap();
        assert_eq!(tr.t, want, "gate {gate}");
        assert_eq!(tr.y, want);
        assert_eq!(d.samples("a.v", 0).unwrap().len(), want.len());
        let probes = f.log.iter().filter(|(_, c)| c == "Probe").count();
        let steps: Vec<String> = f.log.iter().filter(|(_, c)| c.starts_with("Step")).map(|(_, c)| c.clone()).collect();
        if gate == 1000 {
            assert_eq!((probes, steps.as_slice()), (1, ["Step45".to_string()].as_slice()));
        } else {
            // on for 1, off 2..=8, on 9..=11, ..., on 39..=41, off 42..=43, on 44..=45
            assert_eq!(probes, 11, "{:?}", f.log);
            assert_eq!(steps, ["Step1", "Step7", "Step3", "Step7", "Step3", "Step7", "Step3", "Step7", "Step3", "Step2", "Step2"]);
        }
    }
}
