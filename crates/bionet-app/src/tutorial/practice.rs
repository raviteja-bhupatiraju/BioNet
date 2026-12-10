//! Practice versions of full-engine lessons (`practice.json`, P1-3): pins and the reference playthrough on bionet-ref.
use serde::Deserialize;

/// A value measured on bionet-ref for one condition of one step (same shape as meta.json pins).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Pin {
    pub step: String,
    pub condition: String,
    pub value: f64,
    pub tol: f64,
}

/// The pins of a `practice.json`.
pub fn pins(practice: &str) -> Result<Vec<Pin>, String> {
    #[derive(Deserialize)]
    struct File {
        #[serde(default)]
        pins: Vec<Pin>,
    }
    serde_json::from_str::<File>(practice).map(|f| f.pins).map_err(|e| format!("practice.json: {e}"))
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::app::BioNetApp;
    use crate::engine::EngineStatus;
    use crate::lesson::{LessonEntry, LessonEvent};
    use crate::mock::ManualClock;
    use crate::refclient::RefClient;
    use crate::tutorial::avail::{gate, with_practice, Availability, GateEnv, INSTRUMENT_KINDS};
    use bionet_lesson::{Answer, Engine, Outcome, StepBody};

    /// Words per sentence (the writing rule of bionet-tutorial-check: a sentence ends at . ! ? or :).
    fn sentence_lens(t: &str) -> Vec<usize> {
        let mut v = Vec::new();
        let mut cur = 0usize;
        for w in t.split_whitespace() {
            cur += 1;
            if w.ends_with(['.', '!', '?', ':']) && !w.ends_with("...") {
                v.push(cur);
                cur = 0;
            }
        }
        if cur > 0 {
            v.push(cur);
        }
        v
    }

    fn app_with_ref() -> (BioNetApp, ManualClock) {
        let clock = ManualClock::new();
        let (cat, _) = crate::library::load_catalog();
        let mut app = BioNetApp::new(Box::new(RefClient::new(Box::new(clock.clone()))), cat);
        app.canvas_rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 600.0));
        for _ in 0..20 {
            app.flush();
            clock.advance(16.6667);
            app.pump_engine();
            if app.status == EngineStatus::Ready {
                break;
            }
        }
        assert_eq!(app.status, EngineStatus::Ready);
        (app, clock)
    }

    fn run_until_done(app: &mut BioNetApp, clock: &ManualClock) {
        for _ in 0..200_000 {
            if app.lesson.as_ref().is_none_or(|r| r.capture.is_none()) {
                return;
            }
            clock.advance(16.6667);
            app.pump_engine();
            app.lesson_tick();
            app.flush();
        }
        panic!("the run did not finish");
    }

    /// Every practice version: gated in place of the full-engine lesson on the practice engine only, played by the
    /// reference learner on bionet-ref, every graded step passes, and the measured values match the file's pins.
    #[test]
    fn practice_variants_play_on_ref() {
        let (mut app, clock) = app_with_ref();
        let ids: Vec<String> = app.tutorial.data.practice.keys().cloned().collect();
        for want in ["t01_01_computing_element", "t01_05_columns_maps", "t01_07_learning_memory", "t02_04_rc_battery", "t02_09_units_limits", "t02_12_poisson_trains", "t03_10_hebb_ltp"] {
            assert!(ids.contains(&want.to_string()), "{want} has no practice.json: {ids:?}");
        }
        let mut problems = Vec::new();
        for id in ids {
            let files = app.tutorial.data.lessons[&id].clone();
            let src = app.tutorial.data.practice[&id].clone();
            // backlog 3: every practice file says what differs, in one short line
            match crate::tutorial::avail::practice_note_of(&src) {
                None => problems.push(format!("{id}: practice.json has no \"note\" (what differs)")),
                Some(n) => {
                    if !n.starts_with("What differs: ") {
                        problems.push(format!("{id}: the note must start with \"What differs: \""));
                    }
                    let lens = sentence_lens(&n);
                    let mean = lens.iter().sum::<usize>() as f64 / lens.len().max(1) as f64;
                    if lens.iter().any(|w| *w > 30) || mean > 12.5 {
                        problems.push(format!("{id}: note sentences {lens:?} (at most 30 words, mean at most 12.5)"));
                    }
                }
            }
            let full = GateEnv { catalog: &app.catalog, instruments: &INSTRUMENT_KINDS, julia: true };
            let g_full = with_practice(gate(&files, &full), Some(&src), &files, &full);
            assert!(!g_full.practice, "{id}: the full engine plays the authored lesson");
            let env = GateEnv { catalog: &app.catalog, instruments: &INSTRUMENT_KINDS, julia: false };
            let g = with_practice(gate(&files, &env), Some(&src), &files, &env);
            assert!(g.practice, "{id}: practice version not used: {:?}", g.error);
            assert_eq!(g.practice_note, crate::tutorial::avail::practice_note_of(&src), "{id}");
            assert_eq!(g.availability(false), Availability::Available, "{id}");
            let lesson = g.lesson.clone().unwrap();
            assert_eq!(lesson.engine, Engine::Any);
            assert!(lesson.components.iter().all(|c| crate::problems::REF_SUPPORTED.contains(&c.as_str())), "{id}: builtin components only: {:?}", lesson.components);
            // same step ids as the authored lesson, so the reader anchors of meta.json apply
            let authored = bionet_lesson::Lesson::from_json(files.lesson_json.as_ref().unwrap()).unwrap();
            assert_eq!(lesson.steps.iter().map(|s| &s.id).collect::<Vec<_>>(), authored.steps.iter().map(|s| &s.id).collect::<Vec<_>>(), "{id}");
            app.lessons.push(LessonEntry { dir: format!("tutorial/{id}"), number: 1, lesson: Ok(lesson.clone()) });
            let e = app.lessons.len() - 1;
            app.transport.speed_slider = 1.0;
            app.start_lesson(e).expect("start");
            let mut measured: Vec<(String, String, Option<f64>)> = Vec::new();
            for (i, step) in lesson.steps.iter().enumerate() {
                assert_eq!(app.lesson.as_ref().unwrap().current, i, "{id}/{}", step.id);
                let run = |app: &mut BioNetApp| {
                    app.start_experiment(false);
                    assert!(app.lesson.as_ref().unwrap().capture.is_some(), "{id}/{}: the experiment did not start on the practice engine", step.id);
                    run_until_done(app, &clock);
                };
                match &step.body {
                    StepBody::Narrative { .. } => app.debug_complete_tasks(),
                    StepBody::Prediction { answer, .. } => {
                        match answer {
                            Answer::Choice { correct, .. } => app.apply_lesson_event(LessonEvent::Choose(*correct)),
                            Answer::Numeric { value, .. } => app.apply_lesson_event(LessonEvent::SetNumeric(*value)),
                        }
                        app.apply_lesson_event(LessonEvent::LockGuess);
                        // backlog 3: a prediction that observes only through `extra_observe` (t02_04 predict_above) runs too
                        if crate::lesson::run::prediction_observes(step) {
                            run(&mut app);
                        }
                    }
                    StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. } => {
                        if app.has_answer() {
                            app.show_answer();
                        }
                        run(&mut app);
                        let rep = app.lesson.as_ref().unwrap().steps[i].report.clone();
                        match rep {
                            Some(r) => {
                                for c in &r.conditions {
                                    measured.push((step.id.clone(), c.description.clone(), c.measured));
                                    if !c.passed {
                                        problems.push(format!("{id}/{}: {} measured {:?}", step.id, c.description, c.measured));
                                    }
                                }
                                if r.outcome != Outcome::Passed {
                                    problems.push(format!("{id}/{}: {:?}", step.id, r.outcome));
                                }
                            }
                            None => problems.push(format!("{id}/{}: no report", step.id)),
                        }
                    }
                    StepBody::Reflection { .. } => {
                        app.apply_lesson_event(LessonEvent::SetText("by how often it fires".into()));
                        app.apply_lesson_event(LessonEvent::SubmitReflection);
                    }
                }
                app.lesson_tick();
                if !app.lesson.as_ref().unwrap().steps[i].done {
                    // narratives count when the learner moves on; graded steps must be done here
                    if !matches!(step.body, StepBody::Narrative { .. }) {
                        problems.push(format!("{id}/{}: step not done", step.id));
                    }
                    app.debug_mark_done_until(i + 1);
                }
                app.lesson_next();
            }
            assert!(app.lesson.as_ref().unwrap().completed, "{id}: not completed");
            for (s, d, m) in &measured {
                eprintln!("practice pin {id}: {{\"step\": \"{s}\", \"condition\": \"{d}\", \"value\": {}, \"tol\": 0.001}}", m.map_or("null".into(), |v| format!("{v:.6}")));
            }
            let want = pins(&src).unwrap();
            if want.is_empty() {
                problems.push(format!("{id}: practice.json has no pins (values above)"));
            }
            for p in &want {
                match measured.iter().find(|(s, d, _)| *s == p.step && *d == p.condition) {
                    Some((_, _, Some(v))) if (v - p.value).abs() <= p.tol => {}
                    Some((_, _, v)) => problems.push(format!("{id}: pin {} / {}: measured {v:?}, pinned {} +/- {}", p.step, p.condition, p.value, p.tol)),
                    None => problems.push(format!("{id}: pin {} / {} matches no condition", p.step, p.condition)),
                }
            }
            app.leave_lesson();
            app.lessons.truncate(app.tutorial.n_builtin);
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    /// In the app: on the practice engine t01_01 is playable (not read-only) and its reader says it is the practice
    /// version; the experiment runs.
    #[test]
    fn first_content_lesson_is_playable_without_julia() {
        let mut h = crate::headless::Headless::with_ref();
        h.frames(5);
        crate::tutorial::debug_open_tutorial(&mut h.app);
        h.frames(2);
        assert_eq!(crate::tutorial::lesson_availability(&h.app, "t01_01_computing_element"), Availability::Available);
        for id in ["t01_02_synapse_dale", "t01_03_speed_limits", "t02_04_rc_battery", "t02_09_units_limits", "t02_12_poisson_trains", "t03_10_hebb_ltp"] {
            assert_eq!(crate::tutorial::lesson_availability(&h.app, id), Availability::Available, "{id}");
        }
        crate::tutorial::debug_open_lesson(&mut h.app, "t01_01_computing_element");
        h.app.show_dock_tab(crate::sidedock::DockTab::Reference);
        h.frames(4);
        assert!(crate::tutorial::experiments_allowed(&h.app));
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.starts_with("Practice version.")), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("could not start Julia") || t.contains("Swap in one of those")), "{texts:?}");
        assert!(h.app.problems.iter().all(|p| p.code != "P009"), "{:?}", h.app.problems);
        // backlog 3: the lesson card of a practice version says what differs
        h.app.leave_lesson();
        crate::tutorial::debug_open_lesson(&mut h.app, "t02_12_poisson_trains");
        h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        h.frames(4);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.starts_with("Practice version. What differs: ")), "{texts:?}");
    }
}
