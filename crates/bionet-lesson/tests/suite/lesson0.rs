//! Lesson 0 (lessons/00_basics) and the lesson 1 reference solution on bionet-ref.
use crate::common::*;
use bionet_core::ir::ComponentIr;
use bionet_lesson::*;
use bionet_ref::{ProbeId, RefEngine};

fn lesson0() -> Lesson {
    match Lesson::from_json(include_str!("../../../../lessons/00_basics/lesson.json")) {
        Ok(l) => l,
        Err(e) => panic!("{e}"),
    }
}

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

fn play(l: &Lesson, fallback: &[ParamSet]) -> Report {
    let irs = bionet_ref::builtin::all();
    let mut res = LessonResults::default();
    for s in &l.steps {
        let has_observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty());
        if s.body.needs_run() || has_observe {
            let ov: Vec<ParamSet> = if !s.solution.is_empty() {
                s.solution.clone()
            } else if let StepBody::Manipulation { expect_params, .. } = &s.body {
                expect_params.iter().map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value }).collect()
            } else if matches!(s.body, StepBody::Challenge { .. }) {
                fallback.to_vec()
            } else {
                vec![]
            };
            res.runs.insert(s.id.clone(), run_on_ref(l, &irs, s, &ov));
        }
        match &s.body {
            StepBody::Prediction { answer, .. } => {
                res.answers.insert(s.id.clone(), correct_answer(answer));
            }
            StepBody::Reflection { .. } => {
                res.answers.insert(s.id.clone(), LearnerAnswer::Text("a spike is a short pulse".into()));
            }
            _ => {}
        }
    }
    check(l, &res)
}

#[test]
fn lesson0_parses_and_validates() {
    let l = lesson0();
    let errs = validate_with_components(&l, &bionet_ref::builtin::all());
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn lesson0_passes_on_ref() {
    let l = lesson0();
    let rep = play(&l, &[]);
    for s in &rep.steps {
        if s.step_id == "first_run" {
            for c in &s.conditions {
                eprintln!("first_run: {} measured {:?} passed {}", c.description, c.measured, c.passed);
            }
        }
        for c in &s.conditions {
            assert!(c.passed, "step {}: {} measured {:?} error {:?}", s.step_id, c.description, c.measured, c.error);
        }
    }
    assert!(rep.passed);
}

#[test]
fn lesson1_solution_fallback() {
    let l = lesson1();
    let step = l.step("hit_40hz").unwrap();
    let ov: Vec<ParamSet> = if step.solution.is_empty() {
        vec![ParamSet { pop: "cell_a".into(), name: "i_e".into(), value: 303.5 }]
    } else {
        step.solution.clone()
    };
    let irs = bionet_ref::builtin::all();
    let run = run_on_ref(&l, &irs, step, &ov);
    let mut res = LessonResults::default();
    res.runs.insert(step.id.clone(), run);
    let rep = check(&l, &res);
    let sr = rep.steps.iter().find(|s| s.step_id == "hit_40hz").unwrap();
    assert_eq!(sr.outcome, Outcome::Passed, "{sr:#?}");
}
