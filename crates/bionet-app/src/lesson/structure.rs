//! The student's network as the lesson checker sees it (redesign E3/E4): lesson pops and projections under their
//! lesson ids, student-made ones under their engine ids (`p7`, `j3`), exactly the ids the engine runs during a
//! lesson. Structure goals are graded on it live, while the student edits.
use super::plan::IdMap;
use super::run::LessonRun;
use crate::model::NetworkModel;
use bionet_lesson::{ConditionReport, Topology};
use bionet_proto::{Command, NetworkSpec};

/// The model's network with the ids the engine sees during the lesson.
pub fn lesson_spec(model: &NetworkModel, ids: &IdMap) -> NetworkSpec {
    match ids.command(Command::Build(model.to_spec())) {
        Command::Build(spec) => spec,
        _ => unreachable!("IdMap keeps the command kind"),
    }
}

pub fn lesson_topology(model: &NetworkModel, ids: &IdMap) -> Topology {
    Topology::of(&lesson_spec(model, ids))
}

/// Live structure goals of the current step: one "Add the ..." per build slot, then the structure conditions.
pub fn live_goals(run: &LessonRun, model: &NetworkModel) -> Vec<ConditionReport> {
    let step = &run.lesson.steps[run.current];
    let t = lesson_topology(model, &run.ids);
    bionet_lesson::structure::live_structure(&run.lesson, step, &t)
}

/// True if the step has goals that tick while the student edits.
pub fn has_live_goals(step: &bionet_lesson::Step) -> bool {
    !step.build.is_empty() || step.extra_conditions.iter().any(|c| c.is_structure())
}
