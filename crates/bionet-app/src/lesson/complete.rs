//! "Complete the circuit" (owner request, fix5): on a step that asks the student to build, one action places what is
//! still missing to the lesson's spec, so the student can run it at once. Build slots: the step's ghost parts and
//! links. Free build: the parts and links of the lesson's solution network (the Open project: the example circuit of
//! the behaviour picked in Plan it). The student's own parts stay: a part of a solution part's kind stands for it
//! (and takes its size and settings), a link between the same two parts takes the solution link's settings; anything
//! else of theirs is left as it is. A solution link this engine cannot run into its neuron is drawn as the canvas would
//! draw it here (same kind, the engine's synapse). One undo step. In a challenge or the project the work records that the app
//! completed it (`StepState.answer_shown` on a build step, `HandIn.completed_by_app`).
use super::plan::proj_map_of;
use crate::app::BioNetApp;
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::model::{NetworkModel, Projection};
use crate::snap::{choose_synapse, Pairing, PortRef};
use bionet_core::ports::{PortDir, PortType};
use bionet_lesson::Step;
use bionet_proto::NetworkSpec;
use std::collections::BTreeMap;

pub const LABEL: &str = "Complete the circuit";
const DONE: &str = "The app completed the circuit. Press Run to see it work. Undo takes it back.";
const NOTHING: &str = "Your circuit already has every part this step needs. Press Run to test it.";
/// Space between a column of added parts and the parts already on the bench (world units).
const GAP: f32 = 160.0;

/// `step` asks the student to build: build slots, or a free build.
pub fn builds(step: &Step) -> bool {
    !step.build.is_empty() || step.free_build.is_some()
}

impl BioNetApp {
    /// The current step asks the student to build and the app can complete it: build slots, or a free build with a
    /// circuit to complete to.
    pub fn step_builds(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| {
            let s = &r.lesson.steps[r.current];
            !s.build.is_empty() || (s.free_build.is_some() && self.completion().is_some())
        })
    }

    /// A challenge or the project whose circuit the app completed: the work, the hand-in and the end card say so.
    pub fn completed_by_app(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| crate::handin::hands_in(&r.lesson.id) && r.lesson.steps.iter().zip(&r.steps).any(|(s, st)| st.answer_shown && builds(s)))
    }

    /// Mark the build steps of saved work that the app completed (the record survives leaving and reopening).
    pub(crate) fn mark_completed_by_app(&mut self) {
        if let Some(run) = self.lesson.as_mut() {
            for (s, st) in run.lesson.steps.iter().zip(run.steps.iter_mut()) {
                st.answer_shown |= builds(s);
            }
        }
    }

    /// The circuit a free build completes to, with positions for its own parts: the picked option's example circuit
    /// (the Open project), else the lesson's solution network.
    fn completion(&self) -> Option<(NetworkSpec, BTreeMap<String, [f64; 2]>)> {
        let run = self.lesson.as_ref()?;
        let step = &run.lesson.steps[run.current];
        step.free_build.as_ref()?;
        let picked = run.lesson.steps.iter().zip(&run.steps).find_map(|(s, st)| s.choose.as_ref().filter(|c| c.for_step == step.id)?.options.get(st.pick?));
        match picked.and_then(|o| Some((o.solution.clone()?, o.layout.clone()))) {
            Some(example) => Some(example),
            None => run.lesson.solution_network.clone().map(|s| (s, BTreeMap::new())),
        }
    }

    /// Place everything the current build step still misses, and the step's own answer values.
    pub fn complete_circuit(&mut self) {
        if !self.step_builds() {
            return;
        }
        if self.lesson_edit_locked() {
            self.toast("Wait until the run is finished.");
            return;
        }
        let before = self.model.clone();
        let cur = self.lesson.as_ref().map_or(0, |r| r.current);
        self.materialize_pending(cur);
        if let Some((sol, layout)) = self.completion() {
            self.merge_solution(&sol, &layout);
        }
        let vals = self.answer_values();
        self.apply_answer(&vals);
        if before.to_spec() == self.model.to_spec() {
            self.toast(NOTHING);
            return;
        }
        self.undo.record(LABEL, None, &before);
        if let Some(run) = self.lesson.as_mut() {
            run.steps[cur].answer_shown = true;
        }
        self.selection.clear();
        self.repin_lesson_probes();
        self.pending_fit = true;
        self.built_hash = None;
        self.toast(DONE);
    }

    /// Merge `sol` into the bench (see the module doc). New parts go where `layout` puts them, moved right of what
    /// is already there; parts without a position go in a column right of the bench.
    fn merge_solution(&mut self, sol: &NetworkSpec, layout: &BTreeMap<String, [f64; 2]>) {
        let Some(run) = self.lesson.as_ref() else { return };
        let Ok((tmp, tmp_map)) = NetworkModel::from_spec(sol, &self.catalog, layout) else { return };
        let tmp_proj = proj_map_of(&tmp, sol);
        let mut model = self.model.clone();
        let mut pid_of: BTreeMap<&str, PopId> = run.pop_map.iter().filter(|(_, id)| model.pops.contains_key(id)).map(|(k, v)| (k.as_str(), *v)).collect();
        let mut free: Vec<PopId> = run.student_pops.iter().copied().filter(|p| model.pops.contains_key(p)).collect();
        let bounds = model.bounds();
        let right = bounds.map_or(0.0, |b| b.right() + GAP);
        let left_of_layout = sol.pops.iter().filter_map(|p| tmp_map.get(&p.id).filter(|_| layout.contains_key(&p.id))).map(|id| tmp.pops[id].pos.x).fold(f32::INFINITY, f32::min);
        let dx = if bounds.is_some() && left_of_layout.is_finite() { right - left_of_layout } else { 0.0 };
        let mut column_y = bounds.map_or(0.0, |b| b.top());
        let (mut new_pops, mut new_projs) = (Vec::new(), Vec::new());
        for p in sol.pops.iter().filter(|p| !run.pop_map.contains_key(&p.id)) {
            let Some(t) = tmp_map.get(&p.id).map(|id| &tmp.pops[id]) else { continue };
            let id = match free.iter().position(|q| model.pops[q].component == p.component) {
                Some(k) => {
                    let id = free.remove(k);
                    let mine = model.pops.get_mut(&id).expect("a student part");
                    (mine.size, mine.params) = (t.size, t.params.clone());
                    id
                }
                None => {
                    let mut pop = t.clone();
                    pop.id = model.alloc.pop();
                    pop.name = run.lesson.label(&p.id).map_or_else(|| readable(&p.id), |l| l.text.clone());
                    pop.pos = if layout.contains_key(&p.id) {
                        t.pos + egui::vec2(dx, 0.0)
                    } else {
                        column_y += GAP;
                        egui::pos2(right, column_y - GAP)
                    };
                    let id = pop.id;
                    new_pops.push(id);
                    model.z_order.push(id);
                    model.pops.insert(id, pop);
                    id
                }
            };
            pid_of.insert(&p.id, id);
        }
        let pinned = |j| run.proj_map.values().any(|x| *x == j);
        let pairing = self.pairing();
        for q in sol.projs.iter().filter(|q| !run.proj_map.contains_key(&q.id)) {
            let (Some(tj), Some(&pre), Some(&post)) = (tmp_proj.get(&q.id), pid_of.get(q.pre.as_str()), pid_of.get(q.post.as_str())) else { continue };
            let t = &tmp.projs[tj];
            // a synapse this engine cannot run into the receiving neuron becomes the link the canvas draws here
            let native = pairing.pairs(&t.synapse, &model.pops[&post].component);
            let inhibit = crate::links::is_inhibitory(t, &tmp);
            match model.projs.values_mut().find(|j| j.pre == pre && j.post == post) {
                Some(j) if pinned(j.id) => {}
                Some(j) if native => {
                    (j.pre_port, j.post_port, j.synapse, j.conn) = (t.pre_port.clone(), t.post_port.clone(), t.synapse.clone(), t.conn.clone());
                    (j.weight, j.delay_ms, j.params) = (t.weight, t.delay_ms, t.params.clone());
                }
                Some(j) => {
                    let id = j.id;
                    crate::defaults::set_inhibit(&mut model, &self.catalog, id, inhibit);
                }
                None if native => {
                    let mut j = t.clone();
                    (j.id, j.pre, j.post) = (model.alloc.proj(), pre, post);
                    new_projs.push(j.id);
                    model.projs.insert(j.id, j);
                }
                None => {
                    if let Some(id) = engine_link(&mut model, &self.catalog, pairing, t, pre, post) {
                        crate::defaults::set_inhibit(&mut model, &self.catalog, id, inhibit);
                        new_projs.push(id);
                    }
                }
            }
        }
        self.model = model;
        if let Some(run) = self.lesson.as_mut() {
            run.student_pops.extend(new_pops);
            run.student_projs.extend(new_projs);
        }
    }
}

/// A link from `pre` to `post` as the canvas draws it on this engine, for a solution link `t` whose synapse cannot
/// drive `post` here (the Julia engine runs a current link into a Tiring neuron): the first input of `post` that a
/// fitting synapse reaches, with that synapse's defaults.
fn engine_link(model: &mut NetworkModel, catalog: &Catalog, pairing: Pairing, t: &Projection, pre: PopId, post: PopId) -> Option<ProjId> {
    let comp = model.pops.get(&post)?.component.clone();
    let (port, synapse) = catalog.ports(&comp, PortDir::In).into_iter().find_map(|p| Some((p.name.clone(), choose_synapse(catalog, pairing, &t.synapse, PortType::Spikes, p.ty, &comp).ok()?)))?;
    let from = PortRef { pop: pre, port: t.pre_port.clone(), dir: PortDir::Out };
    Some(model.add_link(catalog, &from, &PortRef { pop: post, port, dir: PortDir::In }, &synapse))
}

/// An id as a name a student can read: "mid_1" -> "Mid 1".
fn readable(id: &str) -> String {
    let s = id.replace('_', " ");
    let mut c = s.chars();
    c.next().map_or(s.clone(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
