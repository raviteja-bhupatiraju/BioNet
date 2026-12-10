//! Structure conditions (E4) and build goals (E1) graded on a network's `Topology`. Pure graph code, cheap enough
//! for the app to evaluate on every model change (live ticks in the guide).
use crate::build::{BuildSlot, PopMatch, Sign, Topology};
use crate::check::ConditionReport;
use crate::ext::XCondition;
use crate::format::{Lesson, Step};
use std::collections::BTreeMap;

/// Longest chains searched per `path_exists` before giving up (keeps pathological graphs cheap).
const MAX_EXPANSIONS: usize = 100_000;

/// Number of projections pre -> post of the sign.
fn count_projs(t: &Topology, pre: &PopMatch, post: &PopMatch, sign: Sign) -> usize {
    let ok = |id: &str, m: &PopMatch| t.pop(id).is_some_and(|p| m.matches(p));
    t.projs.iter().filter(|q| sign.accepts(q.inhibitory) && ok(&q.pre, pre) && ok(&q.post, post)).count()
}

/// Length (links) of the longest chain from a `from` pop to a `to` pop visiting no pop twice; 0 if none.
fn longest_path(t: &Topology, from: &PopMatch, to: &PopMatch) -> usize {
    let mut next: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for q in &t.projs {
        if t.pop(&q.pre).is_some() && t.pop(&q.post).is_some() {
            let v = next.entry(q.pre.as_str()).or_default();
            if !v.contains(&q.post.as_str()) {
                v.push(q.post.as_str());
            }
        }
    }
    let is_to = |id: &str| t.pop(id).is_some_and(|p| to.matches(p));
    let mut best = 0;
    let mut budget = MAX_EXPANSIONS;
    for start in t.matching(from) {
        let mut path = vec![start.id.as_str()];
        walk(&next, &is_to, &mut path, &mut best, &mut budget);
    }
    best
}

fn walk<'a>(next: &BTreeMap<&'a str, Vec<&'a str>>, is_to: &dyn Fn(&str) -> bool, path: &mut Vec<&'a str>, best: &mut usize, budget: &mut usize) {
    let here = *path.last().expect("non-empty path");
    for &n in next.get(here).map(Vec::as_slice).unwrap_or(&[]) {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        if path.contains(&n) {
            continue;
        }
        path.push(n);
        if is_to(n) {
            *best = (*best).max(path.len() - 1);
        }
        walk(next, is_to, path, best, budget);
        path.pop();
    }
}

/// The measured value of a structure condition (None for other conditions).
pub fn measure_structure(c: &XCondition, t: &Topology) -> Option<f64> {
    match c {
        XCondition::HasProj { pre, post, sign, .. } => Some(count_projs(t, pre, post, *sign) as f64),
        XCondition::PathExists { from, to, .. } => Some(longest_path(t, from, to) as f64),
        XCondition::CountPops { component, exclude, .. } => {
            Some(t.pops.iter().filter(|p| p.component == *component && !exclude.contains(&p.id)).count() as f64)
        }
        _ => None,
    }
}

/// Grade a structure condition on a topology.
pub fn structure_report(c: &XCondition, t: &Topology) -> ConditionReport {
    let measured = measure_structure(c, t);
    ConditionReport { description: c.describe(), measured, passed: c.effective_test().eval(measured), error: None }
}

/// True if the element of a build slot is in the topology.
pub fn slot_present(slot: &BuildSlot, t: &Topology) -> bool {
    match slot {
        BuildSlot::Pop(id) => t.pop(id).is_some(),
        BuildSlot::Proj(id) => t.has_proj(id),
    }
}

/// R7: a link slot the student drew with the other kind (Excite for a brake, or back). Some(true) when the lesson's
/// link inhibits, None when the kind is right or the link is not there.
pub fn slot_wrong_kind(lesson: &Lesson, slot: &BuildSlot, t: &Topology) -> Option<bool> {
    let BuildSlot::Proj(id) = slot else { return None };
    let drawn = t.projs.iter().find(|q| q.id == *id)?.inhibitory;
    let want = Topology::of(&lesson.network).projs.into_iter().find(|q| q.id == *id)?.inhibitory;
    (drawn != want).then_some(want)
}

/// The goal of a link drawn with the wrong kind, naming the link and the one click that fixes it.
pub fn fix_kind_goal(lesson: &Lesson, slot: &BuildSlot, inhibit: bool) -> String {
    let fix = if inhibit { "should be a brake: click it and pick Inhibit" } else { "should excite: click it and pick Excite" };
    format!("The {} {fix}.", slot_name(lesson, slot))
}

/// The student-facing name of a build slot: a pop's label, a projection as "link from A to B".
pub fn slot_name(lesson: &Lesson, slot: &BuildSlot) -> String {
    match slot {
        BuildSlot::Pop(id) => lesson.pop_name(id).to_string(),
        BuildSlot::Proj(id) => match lesson.network.projs.iter().find(|q| q.id == *id) {
            Some(q) => format!("link from {} to {}", lesson.pop_name(&q.pre), lesson.pop_name(&q.post)),
            None => id.clone(),
        },
    }
}

/// A label as it reads after a verb: "your neuron" for "Your neuron", proper names such as "Neuron B" or "Group 4"
/// as they are, other names with "the" ("the middle neuron", "the brakes").
pub fn with_article(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("Your ") {
        return format!("your {rest}");
    }
    let last = name.rsplit(' ').next().unwrap_or(name);
    let proper = name.contains(' ') && (last.chars().all(|c| c.is_ascii_digit()) || (last.len() == 1 && last.chars().all(|c| c.is_ascii_uppercase())));
    if proper {
        return name.to_string();
    }
    let mut c = name.chars();
    match c.next() {
        Some(f) if !c.as_str().chars().next().is_some_and(char::is_uppercase) => format!("the {}{}", f.to_lowercase(), c.as_str()),
        _ => format!("the {name}"),
    }
}

/// The goal of a build slot: "Add your neuron", "Add Neuron B", "Add the link from Sender to Listener".
pub fn add_goal(lesson: &Lesson, slot: &BuildSlot) -> String {
    match slot {
        BuildSlot::Pop(id) => format!("Add {}", with_article(lesson.pop_name(id))),
        BuildSlot::Proj(_) => format!("Add the {}", slot_name(lesson, slot)),
    }
}

/// "Add <name>" goals of a step's build slots, graded on the topology.
pub fn build_reports(lesson: &Lesson, step: &Step, t: &Topology) -> Vec<ConditionReport> {
    step.build
        .iter()
        .map(|b| {
            let wrong_kind = slot_wrong_kind(lesson, b, t);
            let ok = slot_present(b, t) && wrong_kind.is_none();
            let description = wrong_kind.map_or_else(|| add_goal(lesson, b), |inhibit| fix_kind_goal(lesson, b, inhibit));
            ConditionReport { description, measured: Some(ok as u8 as f64), passed: ok, error: None }
        })
        .collect()
}

/// The structure goals of a step (build slots, then structure conditions in `extra_conditions`), graded live on
/// the student's current network. The app shows them as a checklist that ticks while the student edits.
pub fn live_structure(lesson: &Lesson, step: &Step, t: &Topology) -> Vec<ConditionReport> {
    let mut v = build_reports(lesson, step, t);
    v.extend(step.extra_conditions.iter().filter(|c| c.is_structure()).map(|c| structure_report(c, t)));
    v
}

/// The message of a condition on lesson element `id` that the student has not created yet.
pub fn missing_message(lesson: &Lesson, id: &str) -> String {
    let slot = if lesson.network.pops.iter().any(|p| p.id == id) { BuildSlot::Pop(id.to_string()) } else { BuildSlot::Proj(id.to_string()) };
    format!("{} first", add_goal(lesson, &slot))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{ComponentMatch, TopoPop, TopoProj};
    use crate::format::Test;

    #[test]
    fn names_read_after_a_verb() {
        assert_eq!(with_article("Your neuron"), "your neuron");
        assert_eq!(with_article("Neuron B"), "Neuron B");
        assert_eq!(with_article("Group 4"), "Group 4");
        assert_eq!(with_article("Middle neuron"), "the middle neuron");
        assert_eq!(with_article("ON cue"), "the ON cue");
        assert_eq!(with_article("rain"), "the rain");
    }

    fn pop(id: &str, comp: &str) -> TopoPop {
        TopoPop { id: id.into(), component: comp.into(), size: 1 }
    }
    fn proj(pre: &str, post: &str, inh: bool) -> TopoProj {
        TopoProj { id: format!("{pre}_{post}"), pre: pre.into(), post: post.into(), synapse: "bionet.exp_cond".into(), inhibitory: inh }
    }
    fn any(c: &str) -> PopMatch {
        PopMatch::Component(ComponentMatch { component: c.into(), exclude: vec![] })
    }
    fn chain() -> Topology {
        Topology {
            pops: vec![pop("start", "bionet.lif"), pop("a", "bionet.lif"), pop("b", "bionet.lif"), pop("end", "bionet.lif"), pop("rain", "bionet.poisson")],
            projs: vec![proj("start", "a", false), proj("a", "b", false), proj("b", "end", false), proj("start", "end", false), proj("end", "a", true), proj("rain", "a", false)],
        }
    }

    #[test]
    fn has_proj_counts_by_sign_and_matcher() {
        let t = chain();
        let c = |pre: PopMatch, post: PopMatch, sign| XCondition::HasProj { pre, post, sign, say: None };
        let r = structure_report(&c(PopMatch::Id("end".into()), PopMatch::Id("a".into()), Sign::Inh), &t);
        assert!(r.passed && r.measured == Some(1.0));
        assert!(!structure_report(&c(PopMatch::Id("end".into()), PopMatch::Id("a".into()), Sign::Exc), &t).passed);
        let r = structure_report(&c(any("bionet.lif"), PopMatch::Id("a".into()), Sign::Any), &t);
        assert_eq!(r.measured, Some(2.0));
        assert!(!structure_report(&c(any("bionet.poisson"), PopMatch::Id("end".into()), Sign::Any), &t).passed);
    }

    #[test]
    fn path_exists_finds_the_longest_simple_chain() {
        let t = chain();
        let c = |min_len| XCondition::PathExists { from: PopMatch::Id("start".into()), to: PopMatch::Id("end".into()), min_len, say: None };
        let r = structure_report(&c(Some(3)), &t);
        assert_eq!(r.measured, Some(3.0));
        assert!(r.passed);
        assert!(!structure_report(&c(Some(4)), &t).passed);
        assert!(structure_report(&c(None), &t).passed);
        let back = XCondition::PathExists { from: PopMatch::Id("end".into()), to: PopMatch::Id("start".into()), min_len: None, say: None };
        assert_eq!(structure_report(&back, &t).measured, Some(0.0));
    }

    #[test]
    fn a_component_list_matches_any_of_them() {
        let mut t = chain();
        t.pops.push(pop("tired", "bionet.adaptive_lif"));
        t.projs.push(proj("tired", "end", false));
        let m: PopMatch = serde_json::from_str(r#"{"component": ["bionet.lif", "bionet.adaptive_lif"]}"#).unwrap();
        let c = XCondition::PathExists { from: m.clone(), to: PopMatch::Id("end".into()), min_len: None, say: None };
        assert!(structure_report(&c, &t).passed);
        assert!(m.matches(&pop("x", "bionet.adaptive_lif")) && !m.matches(&pop("x", "bionet.poisson")));
        assert_eq!(m.describe(), "any bionet.lif or bionet.adaptive_lif");
    }

    #[test]
    fn count_pops_with_exclude() {
        let t = chain();
        let c = XCondition::CountPops { component: "bionet.lif".into(), exclude: vec!["start".into(), "end".into()], test: Test::Ge { value: 2.0 }, say: None };
        let r = structure_report(&c, &t);
        assert_eq!(r.measured, Some(2.0));
        assert!(r.passed);
    }

    #[test]
    fn topology_classifies_inhibition() {
        let net: bionet_proto::NetworkSpec = serde_json::from_str(
            r#"{"dt_ms":0.1,"seed":1,"pops":[{"id":"a","size":1,"component":"bionet.lif","params":[]},{"id":"b","size":1,"component":"bionet.lif","params":[["v_th",-50.0]]}],
            "projs":[{"id":"e","pre":"a","post":"b","synapse":"bionet.exp_cond","conn":"AllToAll","weight":1.0,"delay_ms":1.0,"params":[["e_rev",0.0]]},
                     {"id":"i","pre":"a","post":"b","synapse":"bionet.exp_cond","conn":"AllToAll","weight":1.0,"delay_ms":1.0,"params":[["e_rev",-80.0]]}]}"#,
        )
        .unwrap();
        let t = Topology::of(&net);
        assert_eq!(t.projs.iter().map(|q| q.inhibitory).collect::<Vec<_>>(), vec![false, true]);
    }
}
