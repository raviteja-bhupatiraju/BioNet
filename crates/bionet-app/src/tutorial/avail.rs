//! Availability and engine gating (tutorial §10.8, T-D5, NEEDS LF3, plan U3/U4).
//!
//! The app's lesson runner (learn §12, docs/plans/l-runplan.md) runs every step from `Lesson::run_plan` and grades
//! with `check_with`, so it implements every lessonfmt feature (`APP_FEATURES = Feature::ALL`). Steps are still hidden
//! when their `meta.json` `requires` are unmet (T-D5) or when they use a feature outside `APP_FEATURES` (none today);
//! hidden steps get a "later update" note and never block completion. Lessons that record synapse weights or change a
//! projection during a run need the full engine (bionet-ref cannot), like `engine: julia` lessons.
use super::data::{short_id, LessonFiles, Meta};
use crate::catalog::Catalog;
use bionet_lesson::{Engine, Feature, Lesson, LessonLoadError, Step};
use std::collections::BTreeSet;

/// Features the app runner implements (all of them since L-runplan; display features are always fine).
pub const APP_FEATURES: [Feature; 10] = Feature::ALL;

/// The feature set of the runner before L-runplan (kept to report what became playable).
pub const PRE_RUNPLAN_FEATURES: [Feature; 4] = [Feature::EngineJulia, Feature::Instruments, Feature::Equations, Feature::Book];

/// What a step of `lesson` needs beyond the practice engine (bionet-ref): it records only the strengths (`w`) of its
/// own synapses and accepts no SetParam on a projection. Phrases complete "the practice engine cannot ...".
pub fn full_engine_needs_step(lesson: &Lesson, step: &Step) -> Vec<&'static str> {
    let mut v = Vec::new();
    let synapse = |proj: &str| lesson.network.projs.iter().find(|j| j.id == proj).map(|j| j.synapse.as_str());
    let practice_probe = |p: &bionet_lesson::ProjProbeSpec| p.state == "w" && synapse(&p.proj).is_some_and(|s| crate::snap::NATIVE_SYNAPSES.contains(&s));
    if !lesson.record.proj_probes.iter().all(practice_probe) {
        v.push("record synapse weights");
    }
    if step.protocol.iter().any(|e| e.proj.is_some()) {
        v.push("change a synapse setting during a run");
    }
    v
}

/// `full_engine_needs_step` over every step of the lesson (deduplicated).
pub fn full_engine_needs(lesson: &Lesson) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for s in &lesson.steps {
        for n in full_engine_needs_step(lesson, s) {
            if !v.contains(&n) {
                v.push(n);
            }
        }
    }
    v
}

/// The widget kinds the app draws.
pub const WIDGET_KINDS: [&str; 5] = ["explorer", "field2d", "stepper", "diagram", "sim_mini"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Availability {
    Available,
    NeedsJulia,
    #[default]
    ComingSoon,
}

impl Availability {
    pub fn badge(self) -> Option<&'static str> {
        match self {
            Availability::Available => None,
            Availability::NeedsJulia => Some("Reading mode"),
            Availability::ComingSoon => Some("Coming soon"),
        }
    }
}

/// What the gate knows about the running app.
pub struct GateEnv<'a> {
    pub catalog: &'a Catalog,
    /// Instrument kinds compiled in (`instruments::spec` kinds).
    pub instruments: &'a [&'a str],
    /// True when lessons with `engine: julia` can run (the engine is the Julia engine).
    pub julia: bool,
}

pub const INSTRUMENT_KINDS: [&str; 12] =
    ["trace", "raster", "phase", "space_time", "profile", "histogram", "rate", "difference", "sweep_curve", "bifurcation", "gating", "weights"];

/// Is a `requires` token met? Tokens: component:, instrument:, widget:, feature:, lane: (always unmet).
pub fn requirement_met(token: &str, env: &GateEnv) -> bool {
    let Some((k, v)) = token.split_once(':') else { return false };
    match k {
        "component" => env.catalog.get(v).is_some(),
        "instrument" => env.instruments.contains(&v),
        "widget" => WIDGET_KINDS.contains(&v),
        "feature" => APP_FEATURES.iter().any(|f| f.name() == v),
        _ => false,
    }
}

/// Semantic features a single step uses (lesson-level ones excluded).
pub fn step_features(step: &Step) -> Vec<Feature> {
    let mut v = Vec::new();
    if step.dt_ms.is_some() {
        v.push(Feature::StepDt);
    }
    if !(step.proj_setup.is_empty() && step.expect_proj.is_empty() && step.proj_solution.is_empty() && step.controls.proj_visible.is_empty() && step.controls.proj_changeable.is_empty()) {
        v.push(Feature::ProjParams);
    }
    if !step.protocol.is_empty() {
        v.push(Feature::Protocol);
    }
    if !step.extra_conditions.is_empty() || !step.extra_observe.is_empty() {
        v.push(Feature::ExtraConditions);
    }
    if step.sweep.is_some() {
        v.push(Feature::Sweep);
    }
    v
}

/// Semantic features a single step uses that a runner supporting `supported` lacks.
pub fn step_unsupported_with(step: &Step, supported: &[Feature]) -> Vec<&'static str> {
    step_features(step).into_iter().filter(|f| !supported.contains(f)).map(|f| f.name()).collect()
}

/// Semantic features a single step uses that the app runner lacks (none since L-runplan).
pub fn step_unsupported(step: &Step) -> Vec<&'static str> {
    step_unsupported_with(step, &APP_FEATURES)
}

/// Why a step was hidden.
#[derive(Clone, Debug, PartialEq)]
pub struct HiddenStep {
    pub id: String,
    pub title: String,
    pub reason: String,
}

/// Result of gating one tutorial lesson.
#[derive(Clone, Debug)]
pub struct Gated {
    /// The filtered lesson the runner plays (None = nothing playable).
    pub lesson: Option<Lesson>,
    pub hidden: Vec<HiddenStep>,
    /// Number of steps in the authored lesson.
    pub total_steps: usize,
    pub julia: bool,
    /// Load or validation error of the authored file.
    pub error: Option<String>,
    /// Unmet lesson-level requirement tokens.
    pub unmet: Vec<String>,
    /// The playable lesson is the practice version (`practice.json`) of a full-engine lesson (P1-3).
    pub practice: bool,
    /// The practice file's `note` (what differs from the full lesson), for the lesson card and the reader (backlog 3).
    pub practice_note: Option<String>,
}

impl Gated {
    pub fn availability(&self, julia_engine: bool) -> Availability {
        match &self.lesson {
            None => Availability::ComingSoon,
            Some(_) if self.julia && !julia_engine => Availability::NeedsJulia,
            Some(_) => Availability::Available,
        }
    }
}

fn load(src: &str, catalog: &Catalog) -> Result<Lesson, String> {
    let l = match Lesson::from_json(src) {
        Err(LessonLoadError::Json(e)) => return Err(format!("The lesson file could not be read ({e}).")),
        Err(LessonLoadError::Invalid(errs)) => return Err(errs.first().map(|e| e.to_string()).unwrap_or_else(|| "invalid lesson".into())),
        Ok(l) => l,
    };
    match bionet_lesson::validate_with_components(&l, catalog.all()).first() {
        Some(e) => Err(e.to_string()),
        None => Ok(l),
    }
}

/// Filter an authored tutorial lesson to what the app can run (plan U3).
pub fn gate(files: &LessonFiles, env: &GateEnv) -> Gated {
    gate_with(files, env, &APP_FEATURES)
}

/// `gate` for a runner that supports `supported` (testable core; `PRE_RUNPLAN_FEATURES` reproduces the old filter).
pub fn gate_with(files: &LessonFiles, env: &GateEnv, supported: &[Feature]) -> Gated {
    let meta = files.meta.clone().unwrap_or_default();
    let mut g = Gated { lesson: None, hidden: Vec::new(), total_steps: 0, julia: false, error: None, unmet: Vec::new(), practice: false, practice_note: None };
    let Some(src) = &files.lesson_json else {
        g.error = Some("lesson.json is missing".into());
        return g;
    };
    g.unmet = meta.requires.iter().filter(|t| !requirement_met(t, env)).cloned().collect();
    let mut lesson = match load(src, env.catalog) {
        Ok(l) => l,
        Err(e) => {
            g.error = Some(e);
            return g;
        }
    };
    g.total_steps = lesson.steps.len();
    g.julia = lesson.engine == Engine::Julia;
    let mut keep = Vec::new();
    for s in lesson.steps.drain(..) {
        let unmet: Vec<&String> = meta.steps.get(&s.id).map(|m| m.requires.iter().filter(|t| !requirement_met(t, env)).collect()).unwrap_or_default();
        let unsupported = step_unsupported_with(&s, supported);
        if !unmet.is_empty() {
            g.hidden.push(HiddenStep { id: s.id.clone(), title: s.title.clone(), reason: format!("needs {}", unmet.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")) });
        } else if !unsupported.is_empty() {
            g.hidden.push(HiddenStep { id: s.id.clone(), title: s.title.clone(), reason: format!("uses {}", unsupported.join(", ")) });
        } else {
            keep.push(s);
        }
    }
    lesson.steps = keep;
    g.julia = g.julia || !full_engine_needs(&lesson).is_empty();
    if !g.unmet.is_empty() || lesson.steps.is_empty() || !lesson.unsupported(supported).is_empty() {
        if lesson.steps.is_empty() && g.error.is_none() {
            g.error = Some("no part of this lesson runs in this version yet".into());
        }
        return g;
    }
    g.lesson = Some(lesson);
    g
}

/// Toast when an experiment of a read-only lesson is started (plain words, P1-3).
pub const READ_ONLY_TOAST: &str = "The full engine is not running, so this experiment cannot start. You can keep reading and use the widgets.";

/// Reader callout of a read-only lesson (one friendly note instead of red errors, P1-3).
pub const READ_ONLY_CALLOUT: &str = "Reading mode. This lesson's experiments need BioNet's full engine, and it is not running on this computer. You can still read every page, look at the figures and move the widget sliders. To run the experiments, reinstall BioNet with the standard installer, which includes the full engine. Help > Student guide explains how.";

/// Reader callout of a practice version (P1-3).
pub const PRACTICE_CALLOUT: &str = "Practice version. BioNet's full engine is not running, so this lesson uses a simpler model neuron (leaky integrate-and-fire) on the built-in engine. The idea is the same; only the full model draws the complete spike shape shown in the figures.";

/// Lead of the reader callout of a practice version that has a `note` (backlog 3).
pub const PRACTICE_NOTE_LEAD: &str = "Practice version. BioNet's full engine is not running, so this lesson runs a simpler copy on the built-in engine.";

/// Prefix of the practice note on the lesson card (backlog 3).
pub const PRACTICE_CARD_PREFIX: &str = "Practice version. ";

/// The `note` of a `practice.json`: one line on what the practice version does differently (backlog 3).
pub fn practice_note_of(practice: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(practice).ok()?;
    v.get("note")?.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

/// Reader callout of a practice version: the lead and the file's note, or `PRACTICE_CALLOUT` without a note.
pub fn practice_callout(note: Option<&str>) -> String {
    match note {
        Some(n) => format!("{PRACTICE_NOTE_LEAD} {n}"),
        None => PRACTICE_CALLOUT.to_string(),
    }
}

/// The lesson inside a `practice.json` (`{"lesson": <lesson>, "pins": [..]}`).
pub fn practice_lesson_src(practice: &str) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(practice).map_err(|e| format!("practice.json: {e}"))?;
    v.get("lesson").map(|l| l.to_string()).ok_or_else(|| "practice.json has no \"lesson\"".to_string())
}

/// Replace a full-engine lesson by its practice version when the full engine is not running (P1-3). `main` is the
/// gate result of the authored lesson. The practice version must have the same id, run on any engine, use only
/// components the catalog has and need nothing the practice engine lacks; otherwise `main` is returned unchanged.
pub fn with_practice(main: Gated, practice: Option<&str>, files: &LessonFiles, env: &GateEnv) -> Gated {
    let Some(src) = practice else { return main };
    if env.julia || !main.julia {
        return main;
    }
    let Ok(lsrc) = practice_lesson_src(src) else { return main };
    let pf = LessonFiles { lesson_json: Some(lsrc), ..files.clone() };
    let mut g = gate(&pf, env);
    let same_id = match (&g.lesson, &main.lesson) {
        (Some(p), Some(m)) => p.id == m.id,
        (Some(p), None) => files.lesson_json.as_deref().and_then(|s| Lesson::from_json(s).ok()).is_none_or(|m| m.id == p.id),
        _ => false,
    };
    match &g.lesson {
        Some(l) if same_id && !g.julia && l.engine == Engine::Any && full_engine_needs(l).is_empty() => {
            g.practice = true;
            g.practice_note = practice_note_of(src);
            g
        }
        _ => main,
    }
}

/// The prerequisites of a lesson (short ids) from its meta.
pub fn prerequisites(meta: Option<&Meta>) -> Vec<String> {
    meta.map(|m| m.prerequisites.iter().map(|p| short_id(p).to_string()).collect()).unwrap_or_default()
}

/// LF3 gate for builtin lessons (`lessons/*`): unsupported semantic features make the entry an error.
pub fn gate_builtin(entries: &mut [crate::lesson::LessonEntry]) {
    for e in entries.iter_mut() {
        if let Ok(l) = &e.lesson {
            let missing = l.unsupported(&APP_FEATURES);
            if !missing.is_empty() {
                let names: Vec<&str> = missing.iter().map(|f| f.name()).collect();
                e.lesson = Err(format!("This lesson needs a newer BioNet (it uses: {}). Update BioNet to run it; you can still read it.", names.join(", ")));
            }
        }
    }
}

/// True when a lesson may run on the engine called `engine_name` (Julia lessons, and lessons that need the full
/// engine for projection probes or projection protocols, never fall back to bionet-ref).
pub fn engine_allows(lesson: &Lesson, engine_name: Option<&str>) -> bool {
    let needs_full = lesson.engine == Engine::Julia || !full_engine_needs(lesson).is_empty();
    !needs_full || !matches!(engine_name, Some("bionet-ref") | Some("mock"))
}

/// Ids of the components a lesson network uses that the catalog lacks.
pub fn missing_components(lesson: &Lesson, catalog: &Catalog) -> BTreeSet<String> {
    lesson.components.iter().filter(|c| catalog.get(c).is_none()).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(cat: &Catalog, julia: bool) -> GateEnv<'_> {
        GateEnv { catalog: cat, instruments: &INSTRUMENT_KINDS, julia }
    }

    fn files(lesson: &str, meta: &str) -> LessonFiles {
        LessonFiles { lesson_json: Some(lesson.into()), meta: serde_json::from_str(meta).ok(), ..Default::default() }
    }

    fn welcome() -> LessonFiles {
        let d = super::super::data::TutorialData::from_files(&crate::embedded::TUTORIAL_FILES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect::<Vec<_>>());
        d.lessons["t00_01_welcome"].clone()
    }

    #[test]
    fn tokens() {
        let (cat, _) = crate::library::load_catalog();
        let e = env(&cat, true);
        assert!(requirement_met("component:bionet.lif", &e));
        assert!(!requirement_met("component:book.nope", &e));
        assert!(requirement_met("instrument:phase", &e) && !requirement_met("instrument:tree_view", &e));
        assert!(requirement_met("widget:stepper", &e) && !requirement_met("widget:chart", &e));
        assert!(requirement_met("feature:engine_julia", &e) && requirement_met("feature:sweep", &e) && requirement_met("feature:proj_probes", &e));
        assert!(!requirement_met("feature:teleport", &e));
        assert!(!requirement_met("lane:L-stoch", &e));
        assert!(!requirement_met("garbage", &e));
    }

    #[test]
    fn unmet_step_requirement_hides_step_with_fake_catalog() {
        let (full, _) = crate::library::load_catalog();
        let f = welcome();
        let l = Lesson::from_json(f.lesson_json.as_ref().unwrap()).unwrap();
        let step = l.steps[1].id.clone();
        let mut f2 = f.clone();
        let meta = f2.meta.get_or_insert_with(Default::default);
        meta.steps.entry(step.clone()).or_default().requires.push("component:book.fhn".into());
        let g = gate(&f2, &env(&full, false));
        assert!(g.hidden.iter().all(|h| h.id != step), "book.fhn exists in the full catalog");
        // fake catalog: only the builtins
        let fake = Catalog::new(full.all().iter().filter(|c| c.id.starts_with("bionet.")).cloned().collect());
        let g = gate(&f2, &env(&fake, false));
        assert!(g.hidden.iter().any(|h| h.id == step && h.reason.contains("book.fhn")), "{:?}", g.hidden);
        assert_eq!(g.lesson.as_ref().unwrap().steps.len(), g.total_steps - g.hidden.len());
        assert_eq!(g.availability(false), Availability::Available);
    }

    #[test]
    fn lane_requirement_and_empty_lesson_are_coming_soon() {
        let (cat, _) = crate::library::load_catalog();
        let mut f = welcome();
        f.meta.get_or_insert_with(Default::default).requires.push("lane:L-later".into());
        let g = gate(&f, &env(&cat, true));
        assert_eq!(g.availability(true), Availability::ComingSoon);
        let mut f = welcome();
        let l = Lesson::from_json(f.lesson_json.as_ref().unwrap()).unwrap();
        let meta = f.meta.get_or_insert_with(Default::default);
        for s in &l.steps {
            meta.steps.entry(s.id.clone()).or_default().requires.push("lane:L-later".into());
        }
        let g = gate(&f, &env(&cat, true));
        assert!(g.lesson.is_none());
        assert_eq!(g.availability(true), Availability::ComingSoon);
        let g = gate(&LessonFiles::default(), &env(&cat, true));
        assert_eq!(g.availability(true), Availability::ComingSoon);
    }

    #[test]
    fn julia_lesson_needs_julia_on_ref() {
        let (cat, _) = crate::library::load_catalog();
        let src = welcome().lesson_json.unwrap().replacen("\"schema\": 1,", "\"schema\": 1, \"engine\": \"julia\",", 1);
        let f = files(&src, "{\"schema\":1,\"lesson\":\"x\",\"tier\":\"R0j\"}");
        let g = gate(&f, &env(&cat, false));
        assert!(g.error.is_none(), "{:?}", g.error);
        assert!(g.julia);
        assert_eq!(g.availability(false), Availability::NeedsJulia);
        assert_eq!(g.availability(true), Availability::Available);
        let l = g.lesson.unwrap();
        assert!(!engine_allows(&l, Some("bionet-ref")) && engine_allows(&l, Some("julia")));
    }

    #[test]
    fn unsupported_features_are_hidden_and_builtins_gated() {
        let (cat, _) = crate::library::load_catalog();
        let mut lessons = crate::lesson::load_lessons(&cat);
        gate_builtin(&mut lessons);
        for e in &lessons {
            if let Ok(l) = &e.lesson {
                assert!(l.unsupported(&APP_FEATURES).is_empty(), "{}", e.dir);
            }
        }
        // the original lessons 00..06 stay playable
        assert!(lessons.iter().take(7).all(|e| e.lesson.is_ok()), "{:?}", lessons.iter().take(7).map(|e| e.lesson.as_ref().err()).collect::<Vec<_>>());
        // every embedded tutorial lesson: the filtered copy uses only supported features
        let d = super::super::data::TutorialData::load();
        for (id, f) in &d.lessons {
            let g = gate(f, &env(&cat, true));
            if let Some(l) = &g.lesson {
                assert!(l.unsupported(&APP_FEATURES).is_empty(), "{id}");
                assert!(l.steps.iter().all(|s| step_unsupported(s).is_empty()), "{id}");
            }
        }
    }

    /// Steps the pre-L-runplan gate hid for runner reasons that the current gate shows, per unit (printed for the
    /// lane report), and the practice-engine rule for projection probes.
    #[test]
    fn runplan_makes_hidden_steps_visible() {
        let (cat, _) = crate::library::load_catalog();
        let d = super::super::data::TutorialData::load();
        let mut per_unit: std::collections::BTreeMap<String, (usize, usize, usize)> = Default::default();
        for (id, f) in &d.lessons {
            let unit = f.unit_dir.split('/').next().unwrap_or("").to_string();
            let old = gate_with(f, &env(&cat, true), &PRE_RUNPLAN_FEATURES);
            let new = gate(f, &env(&cat, true));
            let kept = |g: &Gated| g.lesson.as_ref().map_or(0, |l| l.steps.len());
            let e = per_unit.entry(unit).or_default();
            e.0 += kept(&new).saturating_sub(kept(&old));
            e.1 += usize::from(old.lesson.is_none() && new.lesson.is_some());
            e.2 += new.hidden.len();
            assert!(new.hidden.iter().all(|h| !h.reason.starts_with("uses ")), "{id}: {:?}", new.hidden);
            assert!(kept(&new) >= kept(&old), "{id}");
        }
        let total: usize = per_unit.values().map(|v| v.0).sum();
        for (u, (steps, lessons, still)) in &per_unit {
            eprintln!("runplan: {u}: {steps} steps now visible, {lessons} lessons now available, {still} still hidden by meta requires");
        }
        eprintln!("runplan: total {total} steps now visible");
        assert!(total > 0);
        // probes of other synapses or states need the full engine: NeedsJulia on the practice engine, never run there
        let f = &d.lessons["t03_11_plasticity_types"];
        let g = gate(f, &env(&cat, false));
        assert!(g.lesson.is_some(), "{:?}", g.error);
        assert_eq!(g.availability(false), Availability::NeedsJulia);
        let l = g.lesson.unwrap();
        assert_eq!(full_engine_needs(&l), vec!["record synapse weights"]);
        assert!(!engine_allows(&l, Some("bionet-ref")) && engine_allows(&l, Some("julia")));
        // the built-in engine records a Learn link's strength itself
        let mut l = gate(&d.lessons["t03_10_hebb_ltp"], &env(&cat, false)).lesson.unwrap();
        assert!(full_engine_needs(&l).is_empty());
        l.record.proj_probes[0].state = "x_pre".into();
        assert_eq!(full_engine_needs(&l), vec!["record synapse weights"]);
        // projection knobs alone run on the practice engine
        let g = gate(&d.lessons["t01_02_synapse_dale"], &env(&cat, false));
        assert_eq!(g.availability(false), Availability::Available);
    }

    #[test]
    fn practice_note_is_read() {
        assert_eq!(practice_note_of(r#"{"note": " What differs: x. ", "lesson": {}}"#).as_deref(), Some("What differs: x."));
        assert_eq!(practice_note_of(r#"{"lesson": {}}"#), None);
        assert!(practice_callout(Some("What differs: x.")).starts_with("Practice version. BioNet's full engine is not running"));
        assert_eq!(practice_callout(None), PRACTICE_CALLOUT);
    }
}
