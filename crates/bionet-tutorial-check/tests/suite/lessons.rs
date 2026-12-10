//! Authored lessons: parse/validate, playthrough on bionet-ref, pins, writing level, reader and
//! copyright lint, widgets.
use crate::common::*;
use bionet_lesson::*;
use bionet_tutorial_check::data::{self, Meta, Tier};
use bionet_tutorial_check::repo::{self, Authored, Components};
use bionet_tutorial_check::run_ref::{self, RefExecutor};
use bionet_tutorial_check::{reader, text, widgets};
use std::collections::{BTreeMap, BTreeSet};

fn in_ranges(p: u32, ranges: &[[u32; 2]]) -> bool {
    ranges.iter().any(|r| p >= r[0] && p <= r[1])
}

#[test]
fn lessons_parse_and_validate() {
    let mut p = Problems::default();
    let r = root();
    let m = manifest();
    let comps = Components::load(&r).unwrap_or_else(|e| panic!("{e}"));
    let figs = repo::figures(&r).unwrap_or_else(|e| panic!("{e}"));
    for a in authored() {
        let id = &a.id;
        let lesson = match a.lesson() {
            Ok(l) => l,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        let meta: Meta = match a.meta() {
            Ok(x) => x,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        let Some((unit, entry)) = m.lesson(id) else {
            p.push(format!("{id}: not in the manifest"));
            continue;
        };
        p.check(unit.dir == a.unit, || format!("{id}: lives in {} but the manifest puts it in {}", a.unit, unit.dir));
        p.check(lesson.id == format!("bionet.tutorial.{id}"), || format!("{id}: lesson id '{}' must be bionet.tutorial.{id}", lesson.id));
        p.check(lesson.schema == LESSON_SCHEMA_VERSION, || format!("{id}: schema"));
        p.check(meta.schema == 1 && meta.lesson == lesson.id, || format!("{id}: meta.json schema 1 and lesson = '{}'", lesson.id));
        p.check(meta.tier == entry.tier, || format!("{id}: meta tier {:?} != manifest {:?}", meta.tier, entry.tier));
        let a_needs: BTreeSet<&String> = meta.needs.iter().collect();
        let b_needs: BTreeSet<&String> = entry.needs.iter().collect();
        p.check(a_needs == b_needs, || format!("{id}: meta needs {:?} != manifest {:?}", meta.needs, entry.needs));
        // tier and engine
        let builtins: Vec<String> = bionet_ref::builtin::all().into_iter().map(|c| c.id).collect();
        match meta.tier {
            Tier::R0 => {
                p.check(lesson.engine == Engine::Any, || format!("{id}: tier R0 runs on bionet-ref: omit engine (any)"));
                p.check(lesson.components.iter().all(|c| builtins.contains(c)), || format!("{id}: tier R0 uses builtins only"));
            }
            Tier::R0j => {
                p.check(lesson.engine == Engine::Julia, || format!("{id}: tier R0j needs \"engine\": \"julia\""));
                for c in &lesson.components {
                    p.check(comps.has(c), || format!("{id}: tier R0j but component {c} is not in components/ ({})", comps.lib.explain_missing(c)));
                }
            }
            Tier::Needs => p.check(!meta.needs.is_empty(), || format!("{id}: tier needs without lanes")),
        }
        match comps.irs_for(&lesson) {
            Ok(irs) => {
                let errs = validate_with_components(&lesson, &irs);
                p.check(errs.is_empty(), || format!("{id}: {}", errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; ")));
            }
            Err(e) if meta.tier == Tier::Needs => eprintln!("{id}: not validated against components yet ({e})"),
            Err(e) => p.push(format!("{id}: {e}")),
        }
        // book ref
        match &lesson.book {
            None => p.push(format!("{id}: lesson.book with pages is required")),
            Some(b) => {
                p.check(!b.pages.is_empty(), || format!("{id}: book.pages required"));
                for pg in &b.pages {
                    p.check(in_ranges(*pg, &entry.pages) || in_ranges(*pg, &entry.also_pages), || format!("{id}: book page {pg} outside the manifest pages"));
                }
            }
        }
        // teaching shape
        let kinds: Vec<&str> = lesson.steps.iter().map(|s| s.body.kind()).collect();
        p.check(kinds.first() == Some(&"narrative"), || format!("{id}: first step must be a narrative"));
        p.check(kinds.last() == Some(&"reflection"), || format!("{id}: last step must be a reflection"));
        let first_pred = kinds.iter().position(|k| *k == "prediction");
        let first_graded = kinds.iter().position(|k| matches!(*k, "checkpoint" | "manipulation" | "challenge"));
        if let Some(g) = first_graded {
            p.check(first_pred.is_some_and(|f| f < g), || format!("{id}: a prediction must come before the first graded step"));
        }
        p.check(lesson.recap.len() >= 3, || format!("{id}: recap needs >= 3 items"));
        p.check(lesson.quiz.len() >= 2 && lesson.quiz.iter().all(|q| !q.why.trim().is_empty() && q.correct < q.options.len()), || format!("{id}: quiz needs >= 2 questions with why"));
        for s in &lesson.steps {
            p.check(!s.id.is_empty() && s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), || format!("{id}: step id '{}'", s.id));
            match &s.body {
                StepBody::Manipulation { expect_params, .. } => {
                    p.check(!s.solution.is_empty() || !s.proj_solution.is_empty() || expect_params.is_empty(), || format!("{id}: manipulation {} needs solution", s.id));
                    for e in expect_params {
                        let v = s.solution.iter().find(|x| x.pop == e.pop && x.name == e.name).map(|x| x.value);
                        p.check(v.is_some_and(|v| (v - e.value).abs() <= e.tol), || format!("{id}: solution of {} must match expect_params", s.id));
                    }
                }
                StepBody::Challenge { .. } => p.check(!s.solution.is_empty() || !s.proj_solution.is_empty(), || format!("{id}: challenge {} needs solution or proj_solution", s.id)),
                _ => {}
            }
        }
        // meta.json
        let step_ids: Vec<String> = lesson.steps.iter().map(|s| s.id.clone()).collect();
        let widget_ids: BTreeSet<String> = a.widget_files().into_iter().map(|(w, _)| w).collect();
        for req in &meta.requires {
            if let Err(e) = data::parse_requirement(req) {
                p.push(format!("{id}: {e}"));
            }
        }
        for (sid, sm) in &meta.steps {
            p.check(step_ids.contains(sid), || format!("{id}: meta.json step '{sid}' is not a step of lesson.json"));
            for l in &sm.plan {
                p.check(data::is_plan_label(l), || format!("{id}: step {sid}: plan label '{l}' (want S<k>)"));
            }
            for req in &sm.requires {
                if let Err(e) = data::parse_requirement(req) {
                    p.push(format!("{id}: step {sid}: {e}"));
                }
            }
            for w in &sm.widgets {
                p.check(widget_ids.contains(w), || format!("{id}: step {sid}: widget {w} has no widgets/{w}.json"));
            }
            for f in &sm.figures {
                match figs.figures.iter().find(|x| &x.figure == f) {
                    None => p.push(format!("{id}: step {sid}: figure {f} not in figures.json")),
                    Some(x) => p.check(x.targets.iter().any(|t| &t.lesson == id), || format!("{id}: step {sid}: figure {f} is not mapped to this lesson in coverage.json (send a core request)")),
                }
            }
        }
        let pos = m.position(id).unwrap_or(0);
        for pre in &meta.prerequisites {
            match m.position(pre) {
                None => p.push(format!("{id}: prerequisite {pre} not in the manifest")),
                Some(q) => p.check(q < pos, || format!("{id}: prerequisite {pre} comes later in the course")),
            }
        }
        for lab in &meta.labs {
            p.check(r.join("lessons").join(lab).join("lesson.json").is_file(), || format!("{id}: lab lessons/{lab} missing"));
        }
        for pin in &meta.pins {
            p.check(step_ids.contains(&pin.step), || format!("{id}: pin on unknown step '{}'", pin.step));
            p.check(pin.value.is_finite() && pin.tol.is_none_or(|t| t >= 0.0), || format!("{id}: pin {} {}: value/tol", pin.step, pin.condition));
        }
        p.check(meta.seed_count.is_none_or(|n| (5..=20).contains(&n)), || format!("{id}: seed_count must be 5..=20"));
    }
    p.finish("lessons_parse_and_validate");
}

/// (lesson without skipped steps, meta) for every authored lesson on the given engine.
pub fn engine_lessons(julia: bool) -> Vec<(Authored, Lesson, Meta, Vec<String>)> {
    let comps = Components::load(&root()).unwrap_or_else(|e| panic!("{e}"));
    let mut v = Vec::new();
    for a in authored() {
        let (Ok(l), Ok(meta)) = (a.lesson(), a.meta()) else { continue };
        if (l.engine == Engine::Julia) != julia {
            continue;
        }
        let (l2, skipped) = run_ref::without_skipped(&l, &meta, &|c| comps.has(c));
        v.push((a, l2, meta, skipped));
    }
    v
}

/// Play `lesson` as a correct learner with `seed` and grade it; returns the report.
fn play_ref(lesson: &Lesson, seed: Option<u64>) -> Result<Report, String> {
    let res = run_ref::playthrough(lesson, seed, &mut RefExecutor)?;
    let ctx = CheckContext::load(lesson, &root())?;
    Ok(check_with(lesson, &res, &ctx))
}

pub fn grade_problems(id: &str, seed: Option<u64>, rep: &Report, p: &mut Problems) {
    p.check(rep.passed, || format!("{id} (seed {seed:?}) failed:\n{}", run_ref::failures(rep)));
    for s in rep.steps.iter().filter(|s| s.kind == "prediction") {
        p.check(s.outcome == Outcome::Passed, || format!("{id}: prediction {} graded {:?}", s.step_id, s.outcome));
        for o in &s.observed {
            p.check(o.error.is_none(), || format!("{id}: observation of {} errored: {:?}", s.step_id, o.error));
        }
    }
}

#[test]
fn r0_lessons_pass_on_ref() {
    let mut p = Problems::default();
    for (a, l, meta, skipped) in engine_lessons(false) {
        if !skipped.is_empty() {
            eprintln!("{}: skipped steps (unmet requires): {skipped:?}", a.id);
        }
        let seeds: Vec<Option<u64>> = if run_ref::uses_poisson(&l) { (1..=meta.seeds()).map(Some).collect() } else { vec![None] };
        for seed in seeds {
            match play_ref(&l, seed) {
                Ok(rep) => grade_problems(&a.id, seed, &rep, &mut p),
                Err(e) => p.push(format!("{} (seed {seed:?}): {e}", a.id)),
            }
        }
    }
    p.finish("r0_lessons_pass_on_ref");
}

/// Pins of one lesson against reports by seed.
pub fn pin_problems(id: &str, meta: &Meta, report_for: &mut dyn FnMut(Option<u64>) -> Result<Report, String>, p: &mut Problems) {
    let mut cache: BTreeMap<Option<u64>, Result<Report, String>> = BTreeMap::new();
    for pin in &meta.pins {
        let rep = cache.entry(pin.seed).or_insert_with(|| report_for(pin.seed));
        match rep {
            Err(e) => p.push(format!("{id}: pins (seed {:?}): {e}", pin.seed)),
            Ok(rep) => match run_ref::measured(rep, &pin.step, &pin.condition) {
                Err(e) => p.push(format!("{id}: pin: {e}")),
                Ok(got) => {
                    let tol = pin.tol.unwrap_or(1e-4);
                    let got = got.unwrap_or(f64::NAN);
                    p.check((got - pin.value).abs() <= tol, || format!("{id} {} '{}': got {got}, pinned {} (tol {tol})", pin.step, pin.condition, pin.value));
                }
            },
        }
    }
}

/// Negative controls: the runner and grading are not vacuous. A silent network fails the
/// checkpoints; a wrong prediction is graded Failed; a protocol is applied at the right step.
#[test]
fn checker_rejects_wrong_runs() {
    let a = authored().into_iter().find(|a| a.id == "t00_01_welcome").expect("t00_01_welcome");
    let mut l = a.lesson().expect("lesson");
    for (name, v) in l.network.pops[1].params.iter_mut() {
        if name == "i_e" {
            *v = 100.0; // below the 187.5 pA rheobase
        }
    }
    let rep = play_ref(&l, None).expect("play");
    let first = rep.steps.iter().find(|s| s.step_id == "first_run").unwrap();
    assert_eq!(first.outcome, Outcome::Failed, "a silent network must fail first_run");
    // wrong answer
    let l = a.lesson().expect("lesson");
    let mut res = run_ref::playthrough(&l, None, &mut RefExecutor).expect("play");
    res.answers.insert("predict_firing".into(), LearnerAnswer::Choice(2));
    let rep = check(&l, &res);
    assert_eq!(rep.steps.iter().find(|s| s.step_id == "predict_firing").unwrap().outcome, Outcome::Failed);
    // protocol: switch the cells off at 100 ms; no cell spike after ~102 ms
    let mut l = a.lesson().expect("lesson");
    l.network.pops[0].params = vec![("rate".into(), 0.0)];
    let step = l.steps.iter_mut().find(|s| s.id == "first_run").unwrap();
    step.protocol = vec![ProtocolEvent { at_ms: 100.0, pop: Some("cells".into()), proj: None, name: "i_e".into(), value: 0.0 }];
    let plan = l.run_plan(l.step("first_run").unwrap(), &Overrides::default(), None).unwrap();
    assert_eq!(plan.segments[0].steps, 1000);
    let r = run_ref::Executor::run(&mut RefExecutor, &l, &plan).expect("run");
    let late = r.spikes.get("cells").map(|v| v.iter().filter(|(_, t)| *t > 125.0).count()).unwrap_or(0);
    let early = r.spikes.get("cells").map(|v| v.iter().filter(|(_, t)| *t < 100.0).count()).unwrap_or(0);
    assert!(early > 0 && late == 0, "protocol not applied (early {early}, late {late})");
    assert_eq!(r.applied.len(), 1);
}

#[test]
fn tutorial_pinned_values() {
    let mut p = Problems::default();
    for (a, l, meta, _) in engine_lessons(false) {
        pin_problems(&a.id, &meta, &mut |seed| play_ref(&l, seed), &mut p);
    }
    p.finish("tutorial_pinned_values");
}

/// Learner-facing texts of a lesson.json.
fn lesson_texts(l: &Lesson) -> Vec<String> {
    let mut t = vec![l.summary.clone()];
    for s in &l.steps {
        match &s.body {
            StepBody::Narrative { text } => t.push(text.clone()),
            StepBody::Prediction { prompt, explanation, option_why, .. } => {
                t.extend([prompt.clone(), explanation.clone()]);
                t.extend(option_why.iter().filter(|w| !w.trim().is_empty()).cloned());
            }
            StepBody::Manipulation { instruction, explanation, .. } => t.extend([instruction.clone(), explanation.clone()]),
            StepBody::Challenge { goal, hints, explanation, .. } => {
                t.extend([goal.clone(), explanation.clone()]);
                t.extend(hints.iter().cloned());
            }
            StepBody::Checkpoint { on_fail, explanation, .. } => t.extend([on_fail.clone(), explanation.clone()]),
            StepBody::Reflection { prompt, model_answer } => t.extend([prompt.clone(), model_answer.clone()]),
        }
    }
    t.extend(l.recap.iter().cloned());
    for q in &l.quiz {
        t.extend([q.question.clone(), q.why.clone()]);
        t.extend(q.option_why.iter().filter(|w| !w.trim().is_empty()).cloned());
    }
    t
}

#[test]
fn writing_level() {
    let mut p = Problems::default();
    let r = root();
    for a in authored() {
        let mut lens = Vec::new();
        let mut texts = Vec::new();
        if let Ok(l) = a.lesson() {
            for t in lesson_texts(&l) {
                p.check(!t.contains('\t'), || format!("{}: tab in text", a.id));
                lens.extend(text::sentence_lengths(&t));
                texts.push(t);
            }
        }
        if let Ok(src) = a.reader_src() {
            let rd = reader::parse(&src);
            for para in rd.prose() {
                lens.extend(text::paragraph_sentence_lengths(&para.text));
                texts.push(para.text.replace('\n', " "));
            }
        }
        for (_, path) in a.widget_files() {
            if let Ok(w) = repo::read(&path).and_then(|s| widgets::parse(&s)) {
                for t in w.texts() {
                    lens.extend(text::sentence_lengths(&t));
                    texts.push(t);
                }
            }
        }
        if let Some(e) = text::lint(&a.id, &lens, || text::longest_sentence(&texts)) {
            p.push(e);
        }
    }
    let t = repo::tutorial_dir(&r);
    for d in repo::subdirs(&t) {
        if let Ok(u) = repo::load::<data::UnitFile>(&t.join(&d).join("unit.json")) {
            let texts: Vec<String> = std::iter::once(u.summary.clone()).chain(u.recap.iter().cloned()).chain(u.goals.iter().cloned()).collect();
            let lens: Vec<usize> = texts.iter().flat_map(|x| text::sentence_lengths(x)).collect();
            if let Some(e) = text::lint(&format!("{d}/unit.json"), &lens, || text::longest_sentence(&texts)) {
                p.push(e);
            }
        }
    }
    if let Ok(g) = repo::glossary(&r) {
        let texts: Vec<String> = g.terms.iter().map(|x| x.short.clone()).collect();
        let lens: Vec<usize> = texts.iter().flat_map(|x| text::sentence_lengths(x)).collect();
        if let Some(e) = text::lint("glossary.json shorts", &lens, || text::longest_sentence(&texts)) {
            p.push(e);
        }
    }
    p.finish("writing_level");
}

/// Usability reviews C2, C11 and E 1c: feedback never presumes the guess, no raw lesson ids reach learners, and
/// instructions, goals and hints name a code name (v_th, i_e, ...) only together with its plain name.
#[test]
fn learner_text_rules() {
    let mut p = Problems::default();
    for a in authored() {
        let id = a.id.clone();
        if let Ok(l) = a.lesson() {
            for t in lesson_texts(&l) {
                for r in text::lesson_id_refs(&t) {
                    p.push(format!("{id}: lesson id {r} in learner text (write the course number, e.g. lesson 2.12)"));
                }
                p.check(!text::says_as_you_guessed(&t), || format!("{id}: feedback presumes the guess: {t}"));
            }
            for s in &l.steps {
                let mut coded: Vec<&String> = Vec::new();
                match &s.body {
                    StepBody::Prediction { explanation, .. } => p.check(!text::presumes_right(explanation), || format!("{id} {}: a prediction explanation must not start with Right/Correct/Yes/Exactly", s.id)),
                    StepBody::Manipulation { instruction, .. } => coded.push(instruction),
                    StepBody::Challenge { goal, hints, .. } => {
                        coded.push(goal);
                        coded.extend(hints.iter());
                    }
                    _ => {}
                }
                for t in coded {
                    for c in text::bare_code_names(t) {
                        p.push(format!("{id} {}: {c} without its plain name in: {t}", s.id));
                    }
                }
            }
        }
        if let Ok(src) = a.reader_src() {
            let rd = reader::parse(&src);
            for para in rd.prose() {
                for r in text::lesson_id_refs(&para.text) {
                    p.push(format!("{id}/reader.md line {}: lesson id {r}", para.line));
                }
            }
        }
        for (_, path) in a.widget_files() {
            if let Ok(w) = repo::read(&path).and_then(|s| widgets::parse(&s)) {
                for t in w.texts() {
                    for r in text::lesson_id_refs(&t) {
                        p.push(format!("{id} widget: lesson id {r}"));
                    }
                }
            }
        }
    }
    p.finish("learner_text_rules");
}


/// Backlog 3: per-option feedback. Every `option_why` line passes the writing rule on its own (mean at most 12.5
/// words, none over 30), never gives the right option away, never presumes the guess, and units 0 to 2 have a line for
/// every wrong option of every choice question (the rest: docs/usability/backlog-option-why.md).
#[test]
fn option_why_rules() {
    let mut p = Problems::default();
    let mut covered = 0usize;
    for a in authored() {
        let Ok(l) = a.lesson() else { continue };
        let early = ["t00_", "t01_", "t02_"].iter().any(|u| a.id.starts_with(u));
        for it in option_why::choice_items(&l) {
            if it.option_why.is_empty() {
                p.check(!early, || format!("{} {}: units 0 to 2 need option_why for every wrong option", a.id, it.place));
                continue;
            }
            covered += 1;
            for (k, w) in it.option_why.iter().enumerate() {
                if k == it.correct {
                    continue;
                }
                let lens = text::sentence_lengths(w);
                if let Some(e) = text::lint(&format!("{} {} option_why[{k}]", a.id, it.place), &lens, || w.clone()) {
                    p.push(e);
                }
                p.check(!option_why::reveals_answer(w, &it.options[it.correct]), || format!("{} {} option_why[{k}] gives the right option away: {w}", a.id, it.place));
                p.check(!text::presumes_right(w) && !text::says_as_you_guessed(w), || format!("{} {} option_why[{k}] presumes the guess: {w}", a.id, it.place));
                for r in text::lesson_id_refs(w) {
                    p.push(format!("{} {}: lesson id {r} in option_why", a.id, it.place));
                }
            }
        }
    }
    p.check(covered >= 62, || format!("units 0 to 2 have 62 choice questions with option_why; found {covered}"));
    p.finish("option_why_rules");
}


#[test]
fn copyright_lint() {
    let mut p = Problems::default();
    let r = root();
    let m = manifest();
    let figs = repo::figures(&r).unwrap_or_else(|e| panic!("{e}"));
    let g = repo::glossary(&r).unwrap_or_else(|e| panic!("{e}"));
    let names = g.names();
    for a in authored() {
        let id = &a.id;
        let src = match a.reader_src() {
            Ok(s) => s,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        let rd = reader::parse(&src);
        for e in &rd.errors {
            p.push(format!("{id}/reader.md: {e}"));
        }
        let steps: Vec<String> = a.lesson().map(|l| l.steps.iter().map(|s| s.id.clone()).collect()).unwrap_or_default();
        let widget_ids: BTreeSet<String> = a.widget_files().into_iter().map(|(w, _)| w).collect();
        if let Ok(meta) = a.meta() {
            for (sid, sm) in &meta.steps {
                if let Some(anchor) = &sm.reader_anchor {
                    p.check(rd.anchors.contains(anchor), || format!("{id}: step {sid}: reader_anchor '{anchor}' not in reader.md"));
                }
            }
        }
        for (ln, f) in &rd.figures {
            let base = f.trim_end_matches(|c: char| c.is_ascii_lowercase());
            p.check(figs.figures.iter().any(|x| x.figure == base), || format!("{id}/reader.md line {ln}: figure {f} not in figures.json"));
        }
        for (ln, w) in &rd.widgets {
            p.check(widget_ids.contains(w), || format!("{id}/reader.md line {ln}: widget {w} has no widgets/{w}.json"));
        }
        for (ln, s) in &rd.tries {
            p.check(steps.contains(s), || format!("{id}/reader.md line {ln}: try {s} is not a step"));
        }
        for (ln, term) in &rd.glossary_links {
            p.check(names.contains_key(&term.to_lowercase()), || format!("{id}/reader.md line {ln}: [[{term}]] not in glossary.json"));
        }
        if let Some((_, entry)) = m.lesson(id) {
            for b in rd.blocks.iter().filter(|b| b.name == "book") {
                if let Some((x, y)) = b.attrs.get("pages").and_then(|v| reader::parse_pages(v)) {
                    let ok = (x..=y).all(|pg| in_ranges(pg, &entry.pages) || in_ranges(pg, &entry.also_pages));
                    p.check(ok, || format!("{id}/reader.md line {}: :::book pages {x}-{y} outside the lesson's pages", b.line));
                }
            }
        }
        for b in rd.quotes().chain(rd.blocks.iter().filter(|b| b.name == "erratum")) {
            if let Some(pg) = b.attrs.get("page").and_then(|v| v.parse::<u32>().ok()) {
                p.check(pg >= 1 && pg <= m.book.pages, || format!("{id}/reader.md line {}: page {pg}", b.line));
            }
        }
    }
    p.finish("copyright_lint");
}

#[test]
fn widget_specs_valid() {
    let mut p = Problems::default();
    let r = root();
    let g = repo::glossary(&r).unwrap_or_else(|e| panic!("{e}"));
    let gnames: BTreeSet<String> = g.names().keys().cloned().collect();
    for a in authored() {
        let mut parsed = Vec::new();
        for (stem, path) in a.widget_files() {
            match repo::read(&path).and_then(|s| widgets::parse(&s)) {
                Ok(w) => parsed.push((stem, w)),
                Err(e) => p.push(format!("{}/widgets/{stem}.json: {e}", a.id)),
            }
        }
        let siblings: BTreeMap<String, &'static str> = parsed.iter().map(|(s, w)| (s.clone(), w.kind())).collect();
        let ctx = widgets::Ctx { repo: &r, lesson_dir: &a.dir, glossary: &gnames, siblings: &siblings };
        for (stem, w) in &parsed {
            for e in widgets::validate(w, stem, &ctx) {
                p.push(format!("{}/widgets/{stem}.json: {e}", a.id));
            }
        }
    }
    p.finish("widget_specs_valid");
}
