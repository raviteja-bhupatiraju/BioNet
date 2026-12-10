//! The learning path (`tutorial/path/**`, redesign spec §5): every path lesson parses and
//! validates against the built-in components, plays through on bionet-ref as a correct learner
//! (with several seeds when it uses random input), keeps its pins, fits on one card (at most 250
//! card words, no equations) and passes the writing-level lint. `path.json` and the lesson folders
//! agree.
use crate::common::*;
use crate::lessons::{grade_problems, pin_problems};
use bionet_lesson::*;
use bionet_tutorial_check::data::Meta;
use bionet_tutorial_check::repo;
use bionet_tutorial_check::run_ref::{self, RefExecutor};
use bionet_tutorial_check::text;
use std::path::{Path, PathBuf};

/// Card words per lesson (decisions D11).
const CARD_WORDS_MAX: usize = 250;
/// A checkpoint's watch line (DN13) takes the place of the fixed "Just watch" line, so it counts on its own: one short
/// line, not part of the card total.
const WATCH_WORDS_MAX: usize = 16;

struct PathLesson {
    /// Folder name, e.g. `p1_1_make_it_fire`.
    id: String,
    dir: PathBuf,
}

impl PathLesson {
    fn lesson(&self) -> Result<Lesson, String> {
        let text = repo::read(&self.dir.join("lesson.json"))?;
        Lesson::from_json(&text).map_err(|e| format!("{}: {e}", self.id))
    }
    fn meta(&self) -> Result<Meta, String> {
        repo::load(&self.dir.join("meta.json"))
    }
}

fn path_dir() -> PathBuf {
    repo::tutorial_dir(&root()).join("path")
}

fn collect(dir: &Path, out: &mut Vec<PathLesson>) {
    if dir.join("lesson.json").is_file() {
        let id = dir.file_name().unwrap().to_string_lossy().into_owned();
        out.push(PathLesson { id, dir: dir.to_path_buf() });
        return;
    }
    for d in repo::subdirs(dir) {
        collect(&dir.join(d), out);
    }
}

/// Every path lesson folder, filtered by `BIONET_TUTORIAL_ONLY` like the course lessons.
fn path_lessons() -> Vec<PathLesson> {
    let mut v = Vec::new();
    collect(&path_dir(), &mut v);
    if let Ok(only) = std::env::var("BIONET_TUTORIAL_ONLY") {
        if !only.trim().is_empty() {
            let keep: Vec<&str> = only.split(',').map(str::trim).collect();
            v.retain(|l| keep.contains(&l.id.as_str()));
        }
    }
    v
}

/// The text a learner reads on the card: step bodies without hints, per-option feedback, failure
/// texts, model answers, check lines (`say`) and the collapsed "Under the hood" box.
fn card_texts(l: &Lesson) -> Vec<String> {
    let mut t = Vec::new();
    for s in &l.steps {
        match &s.body {
            StepBody::Narrative { text } => t.push(text.clone()),
            StepBody::Prediction { prompt, answer, explanation, .. } => {
                t.extend([prompt.clone(), explanation.clone()]);
                if let Answer::Choice { options, .. } = answer {
                    t.extend(options.iter().cloned());
                }
            }
            StepBody::Manipulation { instruction, explanation, .. } => t.extend([instruction.clone(), explanation.clone()]),
            StepBody::Challenge { goal, explanation, .. } => t.extend([goal.clone(), explanation.clone()]),
            StepBody::Checkpoint { explanation, .. } => t.push(explanation.clone()),
            StepBody::Reflection { prompt, .. } => t.push(prompt.clone()),
        }
        if let Some(c) = &s.choose {
            t.push(c.prompt.clone());
            t.extend(c.options.iter().map(|o| o.label.clone()));
        }
    }
    t
}

/// Every learner-facing text, for the writing-level lint.
fn all_texts(l: &Lesson) -> Vec<String> {
    let mut t = vec![l.summary.clone()];
    for s in &l.steps {
        t.extend(s.under_the_hood.iter().cloned());
        t.extend(s.extra_conditions.iter().filter_map(|c| c.say()).map(str::to_string));
        t.extend(s.choose.iter().flat_map(|c| c.options.iter().flat_map(|o| o.checks.iter().filter_map(|x| x.say()))).map(str::to_string));
        let conds: &[Condition] = match &s.body {
            StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => conditions,
            _ => &[],
        };
        t.extend(conds.iter().filter_map(|c| c.say.clone()));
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
            StepBody::Checkpoint { on_fail, explanation, watch, .. } => t.extend(watch.iter().chain([on_fail, explanation]).cloned()),
            StepBody::Reflection { prompt, model_answer } => t.extend([prompt.clone(), model_answer.clone()]),
        }
    }
    t.extend(l.recap.iter().cloned());
    t.extend(l.remember.iter().cloned());
    t
}

fn play(l: &Lesson, seed: Option<u64>) -> Result<Report, String> {
    let res = run_ref::playthrough(l, seed, &mut RefExecutor)?;
    let ctx = CheckContext::load(l, &root())?;
    Ok(check_with(l, &res, &ctx))
}

fn seeds(l: &Lesson, meta: &Meta) -> Vec<Option<u64>> {
    if run_ref::uses_poisson(l) {
        (1..=meta.seeds()).map(Some).collect()
    } else {
        vec![None]
    }
}

#[test]
fn path_lessons_parse_and_validate() {
    let mut p = Problems::default();
    let lessons = path_lessons();
    p.check(!lessons.is_empty(), || "no lessons under tutorial/path".into());
    let builtins = bionet_ref::builtin::all();
    for a in &lessons {
        let id = &a.id;
        let l = match a.lesson() {
            Ok(l) => l,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        p.check(l.id == format!("bionet.path.{id}"), || format!("{id}: lesson id '{}' must be bionet.path.{id}", l.id));
        p.check(l.engine == Engine::Any, || format!("{id}: path lessons run on the built-in engine"));
        p.check(l.components.iter().all(|c| builtins.iter().any(|b| &b.id == c)), || format!("{id}: built-in components only"));
        let errs = validate_with_components(&l, &builtins);
        p.check(errs.is_empty(), || format!("{id}: {}", errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; ")));
        match a.meta() {
            Ok(m) => p.check(m.schema == 1 && m.lesson == l.id, || format!("{id}: meta.json schema 1 and lesson = '{}'", l.id)),
            Err(e) => p.push(e),
        }
        p.check(l.steps.iter().all(|s| s.equations.is_empty()), || format!("{id}: no equations on a path card"));
        for s in &l.steps {
            if let StepBody::Challenge { hints, .. } = &s.body {
                p.check(!hints.is_empty(), || format!("{id} {}: a challenge needs hints", s.id));
            }
            if let StepBody::Checkpoint { watch, .. } = &s.body {
                p.check(watch.is_some() || !s.build.is_empty(), || format!("{id} {}: a checkpoint with nothing to build needs a watch line (DN13)", s.id));
            }
        }
    }
    p.finish("path_lessons_parse_and_validate");
}

#[test]
fn path_cards_fit() {
    let mut p = Problems::default();
    for a in path_lessons() {
        let Ok(l) = a.lesson() else { continue };
        let card = card_texts(&l);
        let words: usize = card.iter().map(|t| text::words(t)).sum();
        p.check(words <= CARD_WORDS_MAX, || format!("{}: {words} card words (want <= {CARD_WORDS_MAX})", a.id));
        for s in &l.steps {
            if let StepBody::Checkpoint { watch: Some(w), .. } = &s.body {
                p.check(text::words(w) <= WATCH_WORDS_MAX, || format!("{} {}: a {}-word watch line (want <= {WATCH_WORDS_MAX})", a.id, s.id, text::words(w)));
            }
        }
        for t in &card {
            p.check(!t.contains('='), || format!("{}: an equation on the card (move it to Under the hood): {t}", a.id));
            let low = t.to_lowercase();
            for (c, _) in text::CODE_NAMES.iter().filter(|(c, _)| text::has_word(&low, c)) {
                p.push(format!("{}: code name {c} on the card: {t}", a.id));
            }
        }
        let texts = all_texts(&l);
        let lens: Vec<usize> = texts.iter().flat_map(|t| text::sentence_lengths(t)).collect();
        if let Some(e) = text::lint(&a.id, &lens, || text::longest_sentence(&texts)) {
            p.push(e);
        }
        for t in &texts {
            p.check(!text::says_as_you_guessed(t), || format!("{}: feedback presumes the guess: {t}", a.id));
            for r in text::lesson_id_refs(t) {
                p.push(format!("{}: lesson id {r} in learner text", a.id));
            }
        }
    }
    p.finish("path_cards_fit");
}

/// Reference playthroughs of the lessons whose folder lies under `tutorial/path/<group>`.
fn pass_on_ref(group: &str) {
    let mut p = Problems::default();
    for a in path_lessons().into_iter().filter(|a| a.dir.starts_with(path_dir().join(group))) {
        let (Ok(l), Ok(meta)) = (a.lesson(), a.meta()) else { continue };
        for seed in seeds(&l, &meta) {
            match play(&l, seed) {
                Ok(rep) => grade_problems(&a.id, seed, &rep, &mut p),
                Err(e) => p.push(format!("{} (seed {seed:?}): {e}", a.id)),
            }
        }
    }
    p.finish(&format!("path {group} passes on bionet-ref"));
}

#[test]
fn path_s1_pass_on_ref() {
    pass_on_ref("s1_spark");
}
#[test]
fn path_s2_pass_on_ref() {
    pass_on_ref("s2_connect");
}
#[test]
fn path_s3_pass_on_ref() {
    pass_on_ref("s3_circuits");
}
#[test]
fn path_s4_pass_on_ref() {
    pass_on_ref("s4_decide");
}
#[test]
fn path_s5_pass_on_ref() {
    pass_on_ref("s5_learn");
}
#[test]
fn path_project_passes_on_ref() {
    pass_on_ref("project_open");
}

/// The Open project checks the behaviour the student picks in Plan it. Its example circuit (a light-seeking
/// vehicle) passes with "Something else" and fails every behaviour on the menu, since it shows none of them:
/// a check that passed it would not tell a student's design apart. (Each behaviour passing a circuit built for it
/// and failing a plausible wrong one: `bionet-app` `lesson::project_checks`.)
#[test]
fn path_project_checks_the_picked_behaviour() {
    let mut p = Problems::default();
    let Some(a) = path_lessons().into_iter().find(|a| a.id == "project_open") else { return };
    let l = a.lesson().unwrap();
    let plan = l.steps.iter().position(|s| s.choose.is_some()).expect("Plan it offers the behaviours");
    let options = &l.steps[plan].choose.as_ref().unwrap().options;
    p.check(options.len() >= 6 && options.last().is_some_and(|o| o.label.starts_with("Something else")), || "a short list of behaviours, then Something else".into());
    for (k, o) in options.iter().enumerate() {
        let picked = l.with_choice(plan, Some(k));
        let rep = match play(&picked, Some(1)) {
            Ok(r) => r,
            Err(e) => {
                p.push(format!("{}: {e}", o.label));
                continue;
            }
        };
        let build = rep.steps.iter().find(|s| s.step_id == "build_it").expect("graded");
        let behaviour = o.checks.iter().any(|c| matches!(c, XCondition::Behaviour { .. }));
        p.check(o.checks.len() == 1, || format!("{}: one check per option", o.label));
        if behaviour {
            p.check(build.outcome != Outcome::Passed, || format!("{}: passes the light vehicle, which does not do it: {:?}", o.label, build.conditions));
        } else {
            p.check(build.outcome == Outcome::Passed, || format!("{}: the example circuit passes: {:?}", o.label, build.conditions));
        }
    }
    p.finish("path_project_checks_the_picked_behaviour");
}

#[test]
fn path_pinned_values() {
    let mut p = Problems::default();
    for a in path_lessons() {
        let (Ok(l), Ok(meta)) = (a.lesson(), a.meta()) else { continue };
        pin_problems(&a.id, &meta, &mut |seed| play(&l, seed), &mut p);
    }
    p.finish("path_pinned_values");
}

/// Negative control: a learner who leaves every control alone fails every challenge.
#[test]
fn path_challenges_need_the_learner() {
    let mut p = Problems::default();
    for a in path_lessons() {
        let Ok(mut l) = a.lesson() else { continue };
        l.solution_network = None;
        let challenges: Vec<String> = l.steps.iter().filter(|s| matches!(s.body, StepBody::Challenge { .. })).map(|s| s.id.clone()).collect();
        for s in l.steps.iter_mut() {
            if matches!(s.body, StepBody::Challenge { .. }) {
                // the playthrough needs some solution: keep the step's own setup values
                s.solution = s.setup.iter().filter(|x| s.controls.changeable.iter().any(|c| c.pop == x.pop && c.name == x.name)).cloned().collect();
                s.proj_solution = s.proj_setup.iter().filter(|x| s.controls.proj_changeable.iter().any(|c| c.proj == x.proj && c.name == x.name)).cloned().collect();
                if s.solution.is_empty() && s.proj_solution.is_empty() {
                    (s.solution, s.proj_solution) = untouched(&l.network, s);
                }
            }
        }
        let rep = match play(&l, None) {
            Ok(r) => r,
            Err(e) => {
                p.push(format!("{}: {e}", a.id));
                continue;
            }
        };
        for c in &challenges {
            let passed = rep.steps.iter().any(|s| &s.step_id == c && s.outcome == Outcome::Passed);
            p.check(!passed, || format!("{} {c}: passes without the learner doing anything", a.id));
        }
    }
    p.finish("path_challenges_need_the_learner");
}

/// The base-network value of the first changeable parameter of a step (pop first, else proj).
fn untouched(net: &bionet_proto::NetworkSpec, s: &Step) -> (Vec<ParamSet>, Vec<ProjParamSet>) {
    if let Some(c) = s.controls.changeable.first() {
        let v = net.pops.iter().find(|p| p.id == c.pop).and_then(|p| p.params.iter().find(|(n, _)| n == &c.name)).map_or(c.min, |(_, v)| *v);
        return (vec![ParamSet { pop: c.pop.clone(), name: c.name.clone(), value: v.clamp(c.min, c.max) }], vec![]);
    }
    let Some(c) = s.controls.proj_changeable.first() else { return (vec![], vec![]) };
    let v = net.projs.iter().find(|p| p.id == c.proj).and_then(|p| if c.name == WEIGHT { Some(p.weight) } else { p.params.iter().find(|(n, _)| n == &c.name).map(|(_, v)| *v) });
    (vec![], vec![ProjParamSet { proj: c.proj.clone(), name: c.name.clone(), value: v.unwrap_or(c.min).clamp(c.min, c.max) }])
}

#[derive(serde::Deserialize)]
struct PathManifest {
    schema: u32,
    stages: Vec<Stage>,
    project: Entry,
}

#[derive(serde::Deserialize)]
struct Stage {
    id: String,
    lessons: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    id: String,
    dir: String,
    kind: String,
}

#[test]
fn metronome_transfer_recordings_match_revealed_settings() {
    use bionet_tutorial_check::run_ref::Executor;
    let Some(entry) = path_lessons().into_iter().find(|a| a.id == "c1_metronome") else { return };
    let lesson = entry.lesson().unwrap();
    let build = &lesson.steps[0];
    let pair = lesson.steps.last().unwrap().transfer.as_ref().unwrap().voltage_pair.as_ref().unwrap();
    for (recording, push) in pair.iter().zip([240.0, 360.0]) {
        let mut settings = Lesson::learner_solution(build);
        settings.pops.iter_mut().find(|p| p.name == "i_e").unwrap().value = push;
        let plan = lesson.playthrough_plan(build, &settings, None).unwrap();
        let simulation = RefExecutor.run(&lesson, &plan).unwrap();
        let trace = &simulation.probes[0].samples;
        for &(ms, voltage) in &recording.samples {
            let i = (ms / plan.network.dt_ms).round() as usize - 1;
            let (time, measured) = trace[i];
            assert!((time - ms).abs() < 1e-6 && (measured - voltage).abs() < 0.001,
                "{} at {ms} ms: plotted {voltage}, measured {measured}", recording.label);
        }
    }
}

#[test]
fn path_manifest_matches_folders() {
    let file = repo::tutorial_dir(&root()).join("path.json");
    let mut p = Problems::default();
    let m: PathManifest = repo::load(&file).unwrap_or_else(|e| panic!("{e}"));
    p.check(m.schema == 1, || "path.json schema must be 1".into());
    let mut listed = Vec::new();
    for e in m.stages.iter().flat_map(|s| s.lessons.iter().map(move |e| (s.id.as_str(), e))).chain(std::iter::once(("", &m.project))) {
        let (stage, e) = e;
        p.check(["lesson", "challenge", "project"].contains(&e.kind.as_str()), || format!("path.json {}: kind '{}'", e.id, e.kind));
        p.check(stage.is_empty() || e.dir.starts_with(&format!("path/{stage}/")), || format!("path.json {}: dir {} is not under its stage", e.id, e.dir));
        p.check(e.dir.ends_with(&format!("/{}", e.id)), || format!("path.json {}: dir {} must end in the id", e.id, e.dir));
        let lesson = repo::tutorial_dir(&root()).join(&e.dir).join("lesson.json");
        p.check(lesson.is_file(), || format!("path.json {}: {} missing", e.id, lesson.display()));
        listed.push(e.id.clone());
    }
    for a in path_lessons() {
        p.check(listed.contains(&a.id), || format!("tutorial/path: {} is not in path.json", a.id));
    }
    p.finish("path_manifest_matches_folders");
}

/// Calibration aid (not a check): `PATH_PROBE=<lesson folder or lesson.json path>` prints every measured condition of
/// the reference playthrough; `PATH_SET="<step>|<pop or proj:id>.<name>[+...]|v1,v2,..."` re-plays
/// that step once per value (set on every listed target) and prints its measurements. Run with `--ignored --nocapture`.
#[test]
#[ignore]
fn path_probe() {
    let Ok(want) = std::env::var("PATH_PROBE") else { return };
    let l = if want.ends_with(".json") {
        Lesson::from_json(&repo::read(Path::new(&want)).unwrap_or_else(|e| panic!("{e}"))).unwrap_or_else(|e| panic!("{e}"))
    } else {
        path_lessons().into_iter().find(|a| a.id == want).expect("PATH_PROBE lesson").lesson().unwrap_or_else(|e| panic!("{e}"))
    };
    let seed = std::env::var("PATH_SEED").ok().and_then(|s| s.parse().ok());
    let show = |rep: &Report, only: Option<&str>| {
        for s in rep.steps.iter().filter(|s| only.is_none_or(|o| s.step_id == o)) {
            println!("step {} {:?}", s.step_id, s.outcome);
            for c in s.conditions.iter().chain(&s.observed) {
                println!("    {} -> {:?}{}", c.description, c.measured, if c.passed { "" } else { "  FAIL" });
            }
        }
    };
    match std::env::var("PATH_SET") {
        Err(_) => show(&play(&l, seed).unwrap_or_else(|e| panic!("{e}")), None),
        Ok(spec) => {
            let parts: Vec<&str> = spec.split('|').collect();
            let (step, targets, values) = (parts[0], parts[1], parts[2]);
            for v in values.split(',').map(|x| x.trim().parse::<f64>().expect("value")) {
                let mut l2 = l.clone();
                let s = l2.steps.iter_mut().find(|s| s.id == step).expect("step");
                for target in targets.split('+') {
                    let (owner, name) = target.rsplit_once('.').expect("target owner.name");
                    match owner.strip_prefix("proj:") {
                        Some(proj) => {
                            s.proj_solution.retain(|x| !(x.proj == proj && x.name == name));
                            s.proj_solution.push(ProjParamSet { proj: proj.into(), name: name.into(), value: v });
                            s.proj_setup.retain(|x| !(x.proj == proj && x.name == name));
                        }
                        None => {
                            s.solution.retain(|x| !(x.pop == owner && x.name == name));
                            s.solution.push(ParamSet { pop: owner.into(), name: name.into(), value: v });
                            s.setup.retain(|x| !(x.pop == owner && x.name == name));
                            if !s.controls.changeable.iter().any(|c| c.pop == owner && c.name == name) {
                                s.setup.push(ParamSet { pop: owner.into(), name: name.into(), value: v });
                            }
                        }
                    }
                }
                println!("== {targets} = {v}");
                match play(&l2, seed) {
                    Ok(rep) => show(&rep, Some(step)),
                    Err(e) => println!("   error: {e}"),
                }
            }
        }
    }
}
